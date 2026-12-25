//! Explicit local fixtures. No general-purpose bootstrap or remote provisioning.
use super::*;
use ninebiz_domain::identity::validate_new_password;
use ninebiz_ports::Secrets;
use std::fs;

pub const DEMO_OWNER: &str = "owner@example.invalid";
const DEMO: [(&str, &str, &str); 2] = [
    ("A", "localhost", "An Phú"),
    ("B", "127.0.0.1", "Bình Minh"),
];

/// Build the complete fixture beside the destination, then publish it atomically.
/// Never reset an existing directory. An interrupted stage can be inspected by its owner.
pub fn create_demo(root: &Path, password: &str, secrets: &dyn Secrets, now: i64) -> Result<()> {
    validate_new_password(password)?;
    if root.exists() || root.file_name().is_none() {
        return Err(Fault::Conflict);
    }
    let stage = root.with_file_name(format!(".9biz-stage-{}", random_id()?));
    let io = |_: std::io::Error| Fault::Unavailable;
    if let Some(parent) = stage.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    fs::create_dir(&stage).map_err(io)?;
    {
        let control = Connection::open(stage.join("control.sqlite")).db()?;
        control.execute_batch(CONTROL_SQL).db()?;
        control
            .execute(
                "INSERT INTO host_bootstrap VALUES(1,'DEMO-ONLY','owned','A')",
                [],
            )
            .db()?;
        for (id, host, name) in DEMO {
            let dir = stage.join("workspaces").join(id);
            for child in ["objects", "index"] {
                fs::create_dir_all(dir.join(child)).map_err(io)?;
            }
            let mut db = Connection::open(dir.join("main.sqlite")).db()?;
            db.execute_batch(WORKSPACE_SQL).db()?;
            let password_phc = secrets.password_hash(password)?;
            let tx = db.transaction().db()?;
            tx.execute(
                "INSERT INTO workspace(id,name) VALUES (?1,?2)",
                params![id, name],
            )
            .db()?;
            tx.execute(
                "INSERT INTO member(id,email_key,password_phc,role,created_at)
                VALUES('O',?1,?2,'owner',?3)",
                params![DEMO_OWNER, password_phc, now],
            )
            .db()?;
            for (lead, title, contact) in [
                ("L1", "GH-01 Demo", "demo"),
                ("L2", "Đơn hàng mẫu", "sample"),
            ] {
                tx.execute(
                    "INSERT INTO lead(id,name,contact_ref,sample,created_at)
                    VALUES (?1,?2,?3,1,?4)",
                    params![
                        lead,
                        format!("{title} {id}"),
                        format!("{contact}@example.invalid"),
                        now
                    ],
                )
                .db()?;
                changed(&tx, "lead.created", lead, 1, now)?;
            }
            tx.commit().db()?;
            control
                .execute(
                    "INSERT INTO registry VALUES(?1,'DEMO-ONLY',?1,'fixture','demo','ready',1,?2)",
                    params![id, now],
                )
                .db()?;
            control
                .execute(
                    "INSERT INTO hostname VALUES(?1,?2,?3,1)",
                    params![host, id, now],
                )
                .db()?;
        }
    }
    fs::rename(stage, root).map_err(io)?;
    Ok(())
}

/// Only the two fixed loopback bindings are accepted. An unrecognized DB is never migrated.
pub fn open_demo(root: &Path) -> Result<Vec<(String, WorkspaceDb)>> {
    let control = open_existing(&root.join("control.sqlite"))?;
    let mut routes = vec![];
    for (id, host, _) in DEMO {
        let ok: bool = control
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM hostname h
            JOIN registry r ON r.workspace_id=h.workspace_id JOIN host_bootstrap b ON b.singleton=1
            WHERE r.workspace_id=?1 AND h.host=?2 AND r.state='ready' AND h.enabled=1
            AND r.schema_version=1 AND r.data_root_id='demo' AND b.designated_sid='DEMO-ONLY')",
                params![id, host],
                |r| r.get(0),
            )
            .db()?;
        if !ok {
            return Err(Fault::Unavailable);
        }
        let path = root.join("workspaces").join(id).join("main.sqlite");
        let db = WorkspaceDb {
            path,
            id: id.into(),
            cursor_key: random_id()?,
        };
        db.connect()?;
        routes.push((host.into(), db));
    }
    Ok(routes)
}
