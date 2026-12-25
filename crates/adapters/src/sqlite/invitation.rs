//! M01. A single eligibility predicate is used for preview, reservation and acceptance.
use super::*;
use crate::security::hash;
struct Eligible {
    id: String,
    sample: Option<String>,
    preview: Preview,
}

fn eligible(db: &Connection, digest: &str, now: i64) -> Result<Option<Eligible>> {
    let row=db.query_row("SELECT i.id,i.role,i.sample_lead_id,i.expires_at,w.name FROM invitation i
        JOIN member m ON m.id=i.created_by CROSS JOIN workspace w
        WHERE i.digest=?1 AND i.state='pending' AND i.expires_at>?2
        AND m.state='active' AND m.auth_epoch=i.issuer_epoch
        AND ((m.role='owner' AND i.issuer_grant_until IS NULL)
          OR (m.role='manager' AND i.role IN ('sales','care') AND i.issuer_grant_until>?2 AND EXISTS(
              SELECT 1 FROM permission_grant g JOIN member o ON o.id=g.granted_by
              WHERE g.member_id=m.id AND g.action='invite.manage' AND g.scope_id=w.id
              AND g.expires_at>?2 AND o.role='owner' AND o.state='active')))",
        params![digest,now],|r| Ok((r.get(0)?,r.get::<_,String>(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional().db()?;
    let Some((id, role, sample, expires_at, workspace_name)) = row else {
        return Ok(None);
    };
    Ok(Some(Eligible {
        id,
        sample,
        preview: Preview {
            workspace_name,
            role: Role::from_storage(&role)?,
            expires_at,
        },
    }))
}

pub(super) fn preview(db: &Connection, digest: &str, now: i64) -> Result<Preview> {
    Ok(eligible(db, digest, now)?
        .ok_or(Fault::InviteUnavailable)?
        .preview)
}

fn authorize(db: &Connection, actor: &Actor, role: Role, now: i64) -> Result<Option<i64>> {
    let until = if actor.role == Role::Manager {
        let ws: String = db
            .query_row("SELECT id FROM workspace", [], |r| r.get(0))
            .db()?;
        identity::grant(db, &actor.id, "invite.manage", &ws, now)?
    } else {
        None
    };
    if !actor.role.may_manage(role, until.is_some()) {
        return Err(Fault::Forbidden);
    }
    Ok(until)
}

pub(super) fn issue(
    db: &Connection,
    a: &Auth<'_>,
    actor: &Actor,
    input: Issue<'_>,
) -> Result<IssueReceipt> {
    let grant_until = authorize(db, actor, input.role, a.now)?;
    let fingerprint = hash(&format!(
        "{}:{}",
        input.role.as_str(),
        input.lead.unwrap_or("")
    ));
    let previous = db
        .query_row(
            "SELECT k.payload_digest,i.id,i.expires_at FROM command_key k
        JOIN invitation i ON i.id=k.result_id
        WHERE k.actor_id=?1 AND k.operation='invite' AND k.request_id=?2",
            params![actor.id, input.key],
            |r| Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .db()?;
    if let Some((saved, id, expires_at)) = previous {
        if saved != fingerprint {
            return Err(Fault::Conflict);
        }
        return Ok(IssueReceipt {
            id,
            expires_at,
            fresh: false,
        });
    }
    if let Some(lead) = input.lead {
        if !input.role.frontline() {
            return Err(Fault::ValidationFailed);
        }
        let assignable = db
            .query_row(
                "SELECT sample=1 AND assigned_to IS NULL FROM lead WHERE id=?1",
                [lead],
                |r| r.get::<_, bool>(0),
            )
            .optional()
            .db()?
            .ok_or(Fault::NotFound)?;
        if !assignable {
            return Err(Fault::LeadConflict);
        }
        let held = db
            .query_row(
                "SELECT digest FROM invitation WHERE sample_lead_id=?1 AND state='pending'",
                [lead],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .db()?;
        if let Some(token) = held {
            if eligible(db, &token, a.now)?.is_some() {
                return Err(Fault::LeadConflict);
            }
            db.execute(
                "UPDATE invitation SET state='revoked' WHERE digest=?1 AND state='pending'",
                [token],
            )
            .db()?;
        }
    }
    let id = random_id()?;
    let expires_at = a.now + 86400;
    db.execute(
        "INSERT INTO invitation(id,digest,role,created_by,issuer_epoch,issuer_grant_until,
        sample_lead_id,created_at,expires_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            id,
            input.token_digest,
            input.role.as_str(),
            actor.id,
            actor.auth_epoch,
            grant_until,
            input.lead,
            a.now,
            expires_at
        ],
    )
    .db()?;
    db.execute(
        "INSERT INTO command_key VALUES (?1,'invite',?2,?3,?4,?5)",
        params![actor.id, input.key, fingerprint, id, a.now],
    )
    .db()?;
    audit(db, &actor.id, "invite.created", &id, a.request_id, a.now)?;
    Ok(IssueReceipt {
        id,
        expires_at,
        fresh: true,
    })
}

pub(super) fn accept(db: &Connection, input: NewMember<'_>) -> Result<Option<Accepted>> {
    let invitation =
        eligible(db, input.token_digest, input.now)?.ok_or(Fault::InviteUnavailable)?;
    let existing: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM member WHERE email_key=?1)",
            [input.email],
            |r| r.get(0),
        )
        .db()?;
    if existing {
        return Err(Fault::LoginRequired);
    }
    if let Some(lead) = &invitation.sample {
        let free:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM lead WHERE id=?1 AND sample=1 AND assigned_to IS NULL)",
            [lead],|r| r.get(0)).db()?;
        if !free {
            db.execute(
                "UPDATE invitation SET state='revoked' WHERE id=?1",
                [&invitation.id],
            )
            .db()?;
            audit(
                db,
                "system",
                "invite.lead_conflict",
                &invitation.id,
                input.request_id,
                input.now,
            )?;
            return Ok(None);
        }
    }
    let role = invitation.preview.role;
    let id = random_id()?;
    db.execute(
        "INSERT INTO member(id,email_key,password_phc,role,created_at) VALUES(?1,?2,?3,?4,?5)",
        params![
            id,
            input.email,
            input.password_phc,
            role.as_str(),
            input.now
        ],
    )
    .db()?;
    let used=db.execute("UPDATE invitation SET state='used',used_by=?1,used_at=?2 WHERE id=?3 AND state='pending'",
        params![id,input.now,invitation.id]).db()?;
    if used != 1 {
        return Err(Fault::InviteUnavailable);
    }
    changed(db, "member.created", &id, 1, input.now)?;
    if let Some(lead) = invitation.sample {
        let version = db
            .query_row(
                "UPDATE lead SET assigned_to=?1, version=version+1
            WHERE id=?2 AND assigned_to IS NULL AND sample=1 RETURNING version",
                params![id, lead],
                |r| r.get(0),
            )
            .optional()
            .db()?
            .ok_or(Fault::LeadConflict)?;
        changed(db, "lead.changed", &lead, version, input.now)?;
    }
    audit(
        db,
        &id,
        "invite.accepted",
        &invitation.id,
        input.request_id,
        input.now,
    )?;
    Ok(Some(Accepted {
        id,
        role,
        email_verified: false,
    }))
}

pub(super) fn revoke(db: &Connection, a: &Auth<'_>, actor: &Actor, id: &str) -> Result<()> {
    if !matches!(actor.role, Role::Owner | Role::Manager) {
        return Err(Fault::Forbidden);
    }
    let (role, status): (String, String) = db
        .query_row("SELECT role,state FROM invitation WHERE id=?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .db()?
        .ok_or(Fault::NotFound)?;
    authorize(db, actor, Role::from_storage(&role)?, a.now)?;
    if status == "used" {
        return Err(Fault::Conflict);
    }
    if status == "pending" {
        db.execute("UPDATE invitation SET state='revoked' WHERE id=?1", [id])
            .db()?;
        audit(db, &actor.id, "invite.revoked", id, a.request_id, a.now)?;
    }
    Ok(())
}
