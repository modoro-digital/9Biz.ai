//! Fixed workspace handles, short transactions and no DB paths in HTTP input.
mod crm;
mod demo;
mod identity;
mod invitation;

use crate::security::random_id;
pub use demo::{DEMO_OWNER, create_demo, open_demo};
use ninebiz_domain::{
    Fault, Result,
    crm::{Changes, Ingest, Lead, LeadPage},
    identity::{Accepted, Actor, MemberState, Preview, Role, Session},
};
use ninebiz_ports::store::{Auth, Candidate, Issue, IssueReceipt, NewMember, Store};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const CONTROL_SQL: &str = include_str!("../../../../migrations/control/0001_initial.sql");
const WORKSPACE_SQL: &str = include_str!("../../../../migrations/workspace/0001_initial.sql");

/// Do not put raw SQLite errors (including paths and request parameters) on the wire.
trait SqlResult<T> {
    fn db(self) -> Result<T>;
}
impl<T> SqlResult<T> for rusqlite::Result<T> {
    fn db(self) -> Result<T> {
        self.map_err(|_| Fault::Unavailable)
    }
}

fn configure(db: &Connection) -> Result<()> {
    db.busy_timeout(Duration::from_secs(5)).db()?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF;")
        .db()
}

fn open_existing(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .db()?;
    configure(&db)?;
    let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).db()?;
    if version != 1 {
        return Err(Fault::Unavailable);
    }
    Ok(db)
}

#[derive(Clone)]
pub struct WorkspaceDb {
    path: PathBuf,
    id: String,
    /// Intentionally ephemeral. A restart forces the UI to fetch a new snapshot.
    cursor_key: String,
}

impl WorkspaceDb {
    fn connect(&self) -> Result<Connection> {
        let db = open_existing(&self.path)?;
        let stored: String = db
            .query_row("SELECT id FROM workspace WHERE singleton=1", [], |r| {
                r.get(0)
            })
            .db()?;
        if stored != self.id {
            return Err(Fault::Unavailable);
        }
        Ok(db)
    }

    fn transaction<T>(
        &self,
        write: bool,
        f: impl FnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut db = self.connect()?;
        let behavior = if write {
            TransactionBehavior::Immediate
        } else {
            TransactionBehavior::Deferred
        };
        let tx = db.transaction_with_behavior(behavior).db()?;
        let result = f(&tx)?;
        tx.commit().db()?;
        Ok(result)
    }

    fn with_user<T>(
        &self,
        auth: &Auth<'_>,
        write: bool,
        touch: bool,
        f: impl FnOnce(&Transaction<'_>, &Actor) -> Result<T>,
    ) -> Result<T> {
        // Keep the snapshot read-only. Touch outside the read transaction, never on a socket timer.
        if touch {
            self.connect()?
                .execute(
                    "UPDATE login_session SET last_seen=?1
                WHERE digest=?2 AND revoked_at IS NULL AND expires_at>?1
                AND last_seen>?1-1800 AND last_seen<=?1-60",
                    params![auth.now, auth.digest],
                )
                .db()?;
        }
        self.transaction(write, |tx| {
            let s = identity::session(tx, auth)?;
            f(tx, &s.actor)
        })
    }
}

fn audit(
    db: &Connection,
    actor: &str,
    event: &str,
    resource: &str,
    request: &str,
    now: i64,
) -> Result<()> {
    db.execute(
        "INSERT INTO audit(actor_id,event_type,resource_id,request_id,outcome,created_at)
      VALUES (?1,?2,?3,?4,'ok',?5)",
        params![actor, event, resource, request, now],
    )
    .db()?;
    Ok(())
}

fn changed(db: &Connection, kind: &str, resource: &str, revision: i64, now: i64) -> Result<()> {
    db.execute(
        "INSERT INTO change_log(event_id,event_type,resource_id,version,created_at)
        VALUES (?1,?2,?3,?4,?5)",
        params![random_id()?, kind, resource, revision, now],
    )
    .db()?;
    Ok(())
}

impl Store for WorkspaceDb {
    fn workspace_id(&self) -> &str {
        &self.id
    }
    fn candidate(&self, email: &str) -> Result<Option<Candidate>> {
        identity::candidate(&self.connect()?, email)
    }
    fn login(&self, a: &Auth<'_>, expected: &Actor) -> Result<Session> {
        self.transaction(true, |tx| identity::login(tx, a, expected))
    }
    fn current(&self, a: &Auth<'_>) -> Result<Session> {
        self.with_user(a, false, true, |tx, _| identity::session(tx, a))
    }
    fn logout(&self, a: &Auth<'_>) -> Result<()> {
        self.with_user(a, true, false, |tx, actor| identity::logout(tx, a, actor))
    }
    fn issue(&self, a: &Auth<'_>, input: Issue<'_>) -> Result<IssueReceipt> {
        self.with_user(a, true, true, |tx, actor| {
            invitation::issue(tx, a, actor, input)
        })
    }
    fn preview(&self, digest: &str, now: i64) -> Result<Preview> {
        invitation::preview(&self.connect()?, digest, now)
    }
    fn accept(&self, input: NewMember<'_>) -> Result<Accepted> {
        // A changed sample invalidates its code even though acceptance returns a conflict.
        self.transaction(true, |tx| invitation::accept(tx, input))?
            .ok_or(Fault::LeadConflict)
    }
    fn revoke(&self, a: &Auth<'_>, id: &str) -> Result<()> {
        self.with_user(a, true, true, |tx, actor| {
            invitation::revoke(tx, a, actor, id)
        })
    }
    fn member(&self, a: &Auth<'_>, id: &str, lock: bool) -> Result<MemberState> {
        self.with_user(a, lock, true, |tx, actor| {
            identity::member(tx, a, actor, id, lock)
        })
    }
    fn lead(&self, a: &Auth<'_>, id: &str) -> Result<Lead> {
        self.with_user(a, false, true, |tx, actor| crm::lead(tx, actor, id, a.now))
    }
    fn leads(&self, a: &Auth<'_>, after: Option<&str>) -> Result<LeadPage> {
        self.with_user(a, false, true, |tx, actor| {
            crm::list(self, tx, actor, a, after)
        })
    }
    fn changes(&self, a: &Auth<'_>, cursor: &str, heartbeat: bool) -> Result<Changes> {
        self.with_user(a, false, !heartbeat, |tx, actor| {
            crm::changes(self, tx, actor, a, cursor)
        })
    }
    fn ingest(&self, input: Ingest<'_>, now: i64) -> Result<String> {
        self.transaction(true, |tx| crm::ingest(tx, input, now))
    }
}
