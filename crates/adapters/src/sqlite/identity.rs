//! M01 session epochs and delegated member administration.
use super::*;

pub(super) fn candidate(db: &Connection, email: &str) -> Result<Option<Candidate>> {
    let row = db
        .query_row(
            "SELECT id, role, auth_epoch, scope_epoch, password_phc FROM member
        WHERE state='active' AND email_key=?1",
            [email],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get::<_, String>(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                ))
            },
        )
        .optional()
        .db()?;
    let Some((id, role, auth_epoch, scope_epoch, phc)) = row else {
        return Ok(None);
    };
    Ok(Some(Candidate {
        actor: Actor {
            id,
            role: Role::from_storage(&role)?,
            auth_epoch,
            scope_epoch,
        },
        phc,
    }))
}

pub(super) fn session(db: &Connection, a: &Auth<'_>) -> Result<Session> {
    let row = db
        .query_row(
            "SELECT m.id,m.role,m.auth_epoch,m.scope_epoch,w.id,s.expires_at
        FROM login_session s JOIN member m ON m.id=s.member_id CROSS JOIN workspace w
        WHERE s.digest=?1 AND s.revoked_at IS NULL AND s.expires_at>?2 AND s.last_seen>?2-1800
        AND m.state='active' AND s.member_epoch=m.auth_epoch AND s.workspace_epoch=w.access_epoch",
            params![a.digest, a.now],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get::<_, String>(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )
        .optional()
        .db()?
        .ok_or(Fault::SessionInvalid)?;
    let (id, role, auth_epoch, scope_epoch, workspace_id, expires_at) = row;
    Ok(Session {
        workspace_id,
        expires_at,
        actor: Actor {
            id,
            role: Role::from_storage(&role)?,
            auth_epoch,
            scope_epoch,
        },
    })
}

pub(super) fn login(db: &Connection, a: &Auth<'_>, expected: &Actor) -> Result<Session> {
    let n=db.execute("INSERT INTO login_session(digest,member_id,member_epoch,workspace_epoch,created_at,last_seen,expires_at)
        SELECT ?1,m.id,m.auth_epoch,w.access_epoch,?2,?2,?2+43200 FROM member m CROSS JOIN workspace w
        WHERE m.id=?3 AND m.role=?4 AND m.state='active' AND m.auth_epoch=?5",
        params![a.digest,a.now,expected.id,expected.role.as_str(),expected.auth_epoch]).db()?;
    if n != 1 {
        return Err(Fault::SessionInvalid);
    }
    audit(
        db,
        &expected.id,
        "session.created",
        &expected.id,
        a.request_id,
        a.now,
    )?;
    session(db, a)
}

pub(super) fn logout(db: &Connection, a: &Auth<'_>, actor: &Actor) -> Result<()> {
    db.execute(
        "UPDATE login_session SET revoked_at=?1 WHERE digest=?2",
        params![a.now, a.digest],
    )
    .db()?;
    audit(
        db,
        &actor.id,
        "session.revoked",
        &actor.id,
        a.request_id,
        a.now,
    )
}

pub(super) fn grant(
    db: &Connection,
    member: &str,
    action: &str,
    scope: &str,
    now: i64,
) -> Result<Option<i64>> {
    db.query_row(
        "SELECT g.expires_at FROM permission_grant g JOIN member o ON o.id=g.granted_by
        WHERE g.member_id=?1 AND g.action=?2 AND g.scope_id=?3 AND g.expires_at>?4
        AND o.role='owner' AND o.state='active'",
        params![member, action, scope, now],
        |r| r.get(0),
    )
    .optional()
    .db()
}

pub(super) fn member(
    db: &Connection,
    a: &Auth<'_>,
    actor: &Actor,
    id: &str,
    lock: bool,
) -> Result<MemberState> {
    if !matches!(actor.role, Role::Owner | Role::Manager) {
        return Err(Fault::Forbidden);
    }
    if id == actor.id {
        return Err(Fault::Forbidden);
    }
    let delegated =
        actor.role == Role::Manager && grant(db, &actor.id, "member.lock", id, a.now)?.is_some();
    if actor.role == Role::Manager && !delegated {
        return Err(Fault::NotFound);
    }
    let (role, mut state, mut epoch): (String, String, i64) = db
        .query_row(
            "SELECT role,state,auth_epoch FROM member WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .db()?
        .ok_or(Fault::NotFound)?;
    if !actor.role.may_manage(Role::from_storage(&role)?, delegated) {
        return Err(Fault::Forbidden);
    }
    if lock && state == "active" {
        db.execute(
            "UPDATE member SET state='locked',auth_epoch=auth_epoch+1 WHERE id=?1",
            [id],
        )
        .db()?;
        db.execute(
            "UPDATE login_session SET revoked_at=?1 WHERE member_id=?2 AND revoked_at IS NULL",
            params![a.now, id],
        )
        .db()?;
        db.execute(
            "UPDATE invitation SET state='revoked' WHERE state='pending' AND created_by=?1",
            [id],
        )
        .db()?;
        db.execute("DELETE FROM permission_grant WHERE member_id=?1", [id])
            .db()?;
        epoch += 1;
        state = "locked".into();
        changed(db, "access.changed", id, epoch, a.now)?;
        audit(db, &actor.id, "member.locked", id, a.request_id, a.now)?;
    }
    Ok(MemberState {
        member_id: id.to_owned(),
        state,
        epoch,
    })
}
