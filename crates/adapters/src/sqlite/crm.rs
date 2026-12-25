//! M02. Reuse one predicate for lists, details and change replay.
//! The SQL fragments below are constants. All resource identifiers are parameters.
use super::*;
use crate::security::{hash, sign, valid};
use ninebiz_domain::crm::{Change, Visibility};

const VISIBLE: &str = "(
    ?1='all' OR (?1='assigned' AND l.assigned_to=?2)
    OR (?1='grant' AND EXISTS(
      SELECT 1 FROM permission_grant g JOIN member o ON o.id=g.granted_by
      WHERE g.member_id=?2 AND g.action='lead.read' AND g.scope_id=l.id
        AND g.expires_at>?3 AND o.role='owner' AND o.state='active'
    )))";
const SELECT: &str = "SELECT l.id,l.name,l.contact_ref,l.version,l.sample FROM lead l";

fn visibility(actor: &Actor) -> &'static str {
    match Visibility::from(actor.role) {
        Visibility::Workspace => "all",
        Visibility::Assigned => "assigned",
        Visibility::Granted => "grant",
    }
}
fn decode(r: &rusqlite::Row<'_>) -> rusqlite::Result<Lead> {
    Ok(Lead {
        id: r.get(0)?,
        name: r.get(1)?,
        contact: r.get(2)?,
        version: r.get(3)?,
        sample: r.get(4)?,
    })
}

pub(super) fn lead(db: &Connection, actor: &Actor, id: &str, now: i64) -> Result<Lead> {
    let sql = format!("{SELECT} WHERE l.id=?4 AND {VISIBLE}");
    db.query_row(&sql, params![visibility(actor), actor.id, now, id], decode)
        .optional()
        .db()?
        .ok_or(Fault::NotFound)
}

/// The cursor binds a log position to a session, role, scope, and grant deadline.
struct Scope<'a> {
    store: &'a WorkspaceDb,
    context: String,
    until: Option<i64>,
}

impl<'a> Scope<'a> {
    fn read(
        store: &'a WorkspaceDb,
        db: &Connection,
        actor: &Actor,
        auth: &Auth<'_>,
    ) -> Result<Self> {
        let until: Option<i64> = if actor.role == Role::Trainer {
            db.query_row(
                "SELECT MIN(g.expires_at) FROM permission_grant g
                JOIN member o ON o.id=g.granted_by WHERE g.member_id=?1 AND g.action='lead.read'
                AND g.expires_at>?2 AND o.role='owner' AND o.state='active'",
                params![actor.id, auth.now],
                |r| r.get(0),
            )
            .db()?
        } else {
            None
        };
        let context = format!(
            "9biz.cursor.v1:{}:{}:{}:{}:{}:{}:{}",
            store.id,
            actor.id,
            actor.role.as_str(),
            actor.auth_epoch,
            actor.scope_epoch,
            auth.digest,
            until.unwrap_or(0)
        );
        Ok(Self {
            store,
            context,
            until,
        })
    }
    fn cursor(&self, seq: i64) -> String {
        let tag = sign(&self.store.cursor_key, &format!("{}:{seq}", self.context));
        format!("{seq}.{tag}")
    }
    fn position(&self, cursor: &str) -> Result<i64> {
        let (seq, tag) = cursor.split_once('.').ok_or(Fault::CursorReset)?;
        let n = seq.parse::<i64>().map_err(|_| Fault::CursorReset)?;
        if n < 0
            || !valid(
                &self.store.cursor_key,
                &format!("{}:{n}", self.context),
                tag,
            )
        {
            return Err(Fault::CursorReset);
        }
        Ok(n)
    }
}

pub(super) fn list(
    store: &WorkspaceDb,
    db: &Connection,
    actor: &Actor,
    a: &Auth<'_>,
    after: Option<&str>,
) -> Result<LeadPage> {
    let scope = Scope::read(store, db, actor, a)?;
    let mut query = db
        .prepare(&format!(
            "{SELECT} WHERE l.id>?4 AND {VISIBLE} ORDER BY l.id LIMIT 101"
        ))
        .db()?;
    let mut items = query
        .query_map(
            params![visibility(actor), actor.id, a.now, after.unwrap_or("")],
            decode,
        )
        .db()?
        .collect::<rusqlite::Result<Vec<_>>>()
        .db()?;
    let next_after_id = if items.len() > 100 {
        items.truncate(100);
        items.last().map(|r| r.id.clone())
    } else {
        None
    };
    // Same SQLite read transaction as the first page. Clients keep that first cursor.
    let seq: i64 = db
        .query_row("SELECT COALESCE(MAX(seq),0) FROM change_log", [], |r| {
            r.get(0)
        })
        .db()?;
    Ok(LeadPage {
        items,
        next_after_id,
        cursor: scope.cursor(seq),
        scope_valid_until: scope.until,
    })
}

pub(super) fn changes(
    store: &WorkspaceDb,
    db: &Connection,
    actor: &Actor,
    a: &Auth<'_>,
    cursor: &str,
) -> Result<Changes> {
    let scope = Scope::read(store, db, actor, a)?;
    let after = scope.position(cursor)?;
    let (min, max): (i64, i64) = db
        .query_row(
            "SELECT COALESCE(MIN(seq),0),COALESCE(MAX(seq),0) FROM change_log",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .db()?;
    if after > max || after < min - 1 {
        return Err(Fault::CursorReset);
    }
    let sql = format!(
        "SELECT c.seq,c.event_id,c.event_type,c.resource_id,c.version FROM change_log c
        LEFT JOIN lead l ON l.id=c.resource_id
        WHERE c.seq>?4 AND (
            (c.event_type IN ('lead.created','lead.changed') AND l.id IS NOT NULL AND {VISIBLE})
            OR (c.event_type IN ('access.changed','member.created') AND (?5=1 OR c.resource_id=?2)))
        ORDER BY c.seq LIMIT 101"
    );
    let mut query = db.prepare(&sql).db()?;
    let mut items = query
        .query_map(
            params![
                visibility(actor),
                actor.id,
                a.now,
                after,
                actor.role == Role::Owner
            ],
            |r| {
                Ok(Change {
                    v: 1,
                    event_id: r.get(1)?,
                    workspace_id: store.id.clone(),
                    kind: r.get(2)?,
                    resource_id: r.get(3)?,
                    revision: r.get(4)?,
                    cursor: scope.cursor(r.get(0)?),
                })
            },
        )
        .db()?
        .collect::<rusqlite::Result<Vec<_>>>()
        .db()?;
    let more = items.len() > 100;
    items.truncate(100);
    let cursor = if more {
        items[99].cursor.clone()
    } else {
        scope.cursor(max)
    };
    Ok(Changes {
        items,
        more,
        cursor,
        scope_valid_until: scope.until,
    })
}

pub(super) fn ingest(db: &Connection, input: Ingest<'_>, now: i64) -> Result<String> {
    let content =
        serde_json::to_string(&(input.name, input.contact)).map_err(|_| Fault::InvalidRequest)?;
    let digest = hash(&content);
    let saved = db
        .query_row(
            "SELECT lead_id,payload_digest FROM crm_inbox WHERE connection_id=?1 AND event_id=?2",
            params![input.connection_id, input.event_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()
        .db()?;
    if let Some((id, expected)) = saved {
        return (expected == digest).then_some(id).ok_or(Fault::Conflict);
    }
    let id = random_id()?;
    db.execute(
        "INSERT INTO lead(id,name,contact_ref,created_at) VALUES (?1,?2,?3,?4)",
        params![id, input.name, input.contact, now],
    )
    .db()?;
    db.execute(
        "INSERT INTO crm_inbox VALUES (?1,?2,?3,?4,?5)",
        params![input.connection_id, input.event_id, digest, id, now],
    )
    .db()?;
    changed(db, "lead.created", &id, 1, now)?;
    audit(
        db,
        input.connection_id,
        "lead.created",
        &id,
        input.event_id,
        now,
    )?;
    Ok(id)
}
