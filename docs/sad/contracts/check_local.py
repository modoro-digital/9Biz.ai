"""Executable examples for the 9BIZ Local SAD. Python 3.10+, SQLite 3.37+.

Synthetic fixtures only. No network, login server, credentials, customer data or
installation. Digests, clocks and password encodings here are TEST SYMBOLS.
Never import these fixtures or their authentication shortcuts into the product.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager
from datetime import datetime
import json
from pathlib import Path
import sqlite3
from tempfile import TemporaryDirectory
from threading import Barrier
import unittest

HERE = Path(__file__).resolve().parent
DDL = (HERE / "workspace.sql").read_text(encoding="utf-8")


def connect(path):
    c = sqlite3.connect(path, isolation_level=None, timeout=5)
    c.row_factory = sqlite3.Row
    c.execute("PRAGMA foreign_keys=ON")
    return c


@contextmanager
def tx(c):
    c.execute("BEGIN IMMEDIATE")
    try:
        yield
        c.execute("COMMIT")
    except BaseException:
        if c.in_transaction:
            c.execute("ROLLBACK")
        raise


def initialize(path, ws):
    with closing(connect(path)) as c:
        c.executescript(DDL)
        with tx(c):
            c.execute("INSERT INTO workspace(id,name) VALUES(?,?)", (ws,ws))
            c.execute("""INSERT INTO member(id,email_key,password_phc,role,created_at)
                VALUES('O','owner@example.invalid','fixture','owner',1)""")
            c.execute("""INSERT INTO lead(id,name,created_at,sample)
                VALUES('L1',?,1,1),('L2','Other Demo',1,1)""", ("GH-01 Demo "+ws,))
            c.execute("""INSERT INTO invitation(id,digest,role,created_by,issuer_epoch,
                sample_lead_id,created_at,expires_at)
                VALUES('I1',?,'sales','O',1,'L1',2,20)""", ("digest-"+ws,))


def inspect(c, digest):
    """Internal diagnostics only. Public preview uses eligible_invite."""
    return c.execute("SELECT role,state FROM invitation WHERE digest=?",(digest,)).fetchone()


def eligible_invite(c, digest, now):
    return c.execute("""SELECT i.* FROM invitation i JOIN member m ON m.id=i.created_by
        CROSS JOIN workspace w
        WHERE i.digest=? AND i.state='pending' AND i.expires_at>?
        AND m.state='active' AND m.auth_epoch=i.issuer_epoch
        AND ((m.role='owner' AND i.issuer_grant_until IS NULL) OR (m.role='manager'
          AND i.issuer_grant_until>? AND i.role IN ('sales','care')
          AND EXISTS (SELECT 1 FROM permission_grant g JOIN member o ON o.id=g.granted_by
            WHERE g.member_id=m.id AND g.action='invite.manage' AND g.scope_id=w.id
            AND g.expires_at>? AND o.role='owner' AND o.state='active')))""",
        (digest,now,now,now)).fetchone()


def preview(c, digest="digest-A", now=10):
    inv=eligible_invite(c,digest,now)
    return (200,inv["role"]) if inv else (410,None)


def accept(c, digest="digest-A", user="U1", now=10, fail=False):
    # The application must resolve the workspace by trusted routing BEFORE
    # this call, apply rate limits, validate the email and hash the password.
    with tx(c):
        inv = eligible_invite(c,digest,now)
        if not inv:
            return "INVITE_UNAVAILABLE"
        email = user.lower()+"@example.invalid"
        if c.execute("SELECT 1 FROM member WHERE email_key=?", (email,)).fetchone():
            return "LOGIN_REQUIRED"
        # No user has been written yet. With BEGIN IMMEDIATE the guard and
        # the conditional assignment see the same writer state.
        if inv["sample_lead_id"] and not c.execute("""SELECT 1 FROM lead
            WHERE id=? AND assigned_to IS NULL AND sample=1""",
            (inv["sample_lead_id"],)).fetchone():
            c.execute("UPDATE invitation SET state='revoked' WHERE id=?", (inv["id"],))
            c.execute("""INSERT INTO audit(actor_id,event_type,resource_id,request_id,outcome,created_at)
                VALUES(NULL,'invitation.revoked',?,'request-test','lead_conflict',?)""",
                (inv["id"],now))
            return "LEAD_CONFLICT"
        c.execute("""INSERT INTO member(id,email_key,password_phc,role,created_at)
            VALUES(?,?,'fixture',?,?)""", (user,email,inv["role"],now))
        if fail:
            raise RuntimeError("injected failure before commit")
        n = c.execute("""UPDATE invitation SET state='used',used_by=?,used_at=?
            WHERE id=? AND state='pending' AND expires_at>?""",
            (user,now,inv["id"],now)).rowcount
        if n != 1:
            raise RuntimeError("invite changed")
        if inv["sample_lead_id"]:
            n = c.execute("""UPDATE lead SET assigned_to=?,version=version+1
                WHERE id=? AND assigned_to IS NULL AND sample=1""",
                (user,inv["sample_lead_id"])).rowcount
            if n != 1:
                raise RuntimeError("sample assignment conflict")
            c.execute("""INSERT INTO change_log(event_id,event_type,resource_id,version,created_at)
                SELECT ?,'lead.changed',id,version,? FROM lead WHERE id=?""",
                ("assigned-"+inv["id"],now,inv["sample_lead_id"]))
        c.execute("""INSERT INTO audit(actor_id,event_type,resource_id,request_id,outcome,created_at)
            VALUES(?,'invitation.accepted',?,'request-test','ok',?)""", (user,inv["id"],now))
        c.execute("""INSERT INTO change_log(event_id,event_type,resource_id,version,created_at)
            VALUES(?,'member.created',?,1,?)""", ("created-"+user,user,now))
        return "CREATED"


def sign_in_fixture(c, name="S1", user="U1"):
    n = c.execute("""INSERT INTO login_session
        SELECT ?,m.id,m.auth_epoch,w.access_epoch,10,10,60,NULL
        FROM workspace w CROSS JOIN member m WHERE m.state='active' AND m.id=?""",
        (name,user)).rowcount
    return n == 1


def locate_lead(c, ws, who, lead, now=11):
    # The actual request boundary must also resolve trusted host, check
    # inactivity, revoke old sessions and apply per-user rate limits.
    row = c.execute("""SELECT m.role,m.id FROM login_session s
        JOIN member m ON s.member_id=m.id CROSS JOIN workspace w
        WHERE w.id=? AND s.digest=? AND s.revoked_at IS NULL AND s.expires_at>?
        AND m.state='active' AND m.auth_epoch=s.member_epoch
        AND w.access_epoch=s.workspace_epoch""", (ws,who,now)).fetchone()
    if not row:
        return 401,None
    result = c.execute("""SELECT id,name,version FROM lead l WHERE l.id=? AND
        (? IN ('owner','manager') OR (assigned_to=? AND ? IN ('care','sales'))
        OR (?='trainer' AND EXISTS(SELECT 1 FROM permission_grant g
            JOIN member o ON o.id=g.granted_by WHERE g.member_id=? AND g.action='lead.read'
            AND g.scope_id=l.id AND g.expires_at>? AND o.role='owner' AND o.state='active')))""",
        (lead,row["role"],row["id"],row["role"],row["role"],row["id"],now)).fetchone()
    return (200,dict(result)) if result else (404,None)


def read_lead(c, ws, who, lead, now=11):
    return locate_lead(c,ws,who,lead,now)[0]


def ingest(c, cn="C1", event="E1", content="sample-payload-v1"):
    with tx(c):
        row = c.execute("""SELECT payload_digest,lead_id FROM crm_inbox
            WHERE connection_id=? AND event_id=?""", (cn,event)).fetchone()
        if row:
            return row["lead_id"] if row["payload_digest"] == content else "CONFLICT"
        lid = "new-"+cn+"-"+event
        c.execute("INSERT INTO lead(id,name,sample,created_at) VALUES(?,'Demo',1,3)",(lid,))
        c.execute("INSERT INTO crm_inbox VALUES(?,?,?,?,?)", (cn,event,content,lid,3))
        c.execute("""INSERT INTO change_log(event_id,event_type,resource_id,version,created_at)
            VALUES(?,'lead.created',?,1,3)""", (lid,lid))
        return lid


def quote(n, date="2027-01-20T12:00:00+07:00", rule="jan", customer="B",
          agreed=True, handoff=False, bot="sales", price_current=True):
    # GH-01 only. Dates are evaluated at the business time boundary in +07:00.
    if handoff or not agreed or not price_current:
        return "HANDOFF"
    valid = (datetime.fromisoformat("2027-01-01T00:00:00+07:00") <= datetime.fromisoformat(date)
             < datetime.fromisoformat("2027-02-01T00:00:00+07:00"))
    applies = rule=="jan" or (rule=="A-only" and customer=="A")
    discount = 500 if applies and bot=="sales" and valid and n>=30 else 0
    return n*400000*(10000-discount)//10000


class Local(unittest.TestCase):
    def setUp(self):
        d=TemporaryDirectory(prefix="9biz-sad-")
        self.addCleanup(d.cleanup)
        self.path=Path(d.name)/"A.sqlite"
        self.alt=Path(d.name)/"B.sqlite"
        initialize(self.path,"A")
        initialize(self.alt,"B")
        self.c=connect(self.path)
        self.addCleanup(self.c.close)

    def checkrows(self, members, events):
        for name,expected in [("member",members),("audit",events),("change_log",events*2)]:
            self.assertEqual(self.c.execute("SELECT count(*) FROM "+name).fetchone()[0],expected)

    def race(self, fn):
        ready=Barrier(2, timeout=10)
        def act(i):
            with closing(connect(self.path)) as c:
                ready.wait()
                return fn(c,i)
        with ThreadPoolExecutor(max_workers=2) as pool:
            return sorted(pool.map(act, (1,2)))

    def test_preview_and_reuse(self):
        for _ in range(2):
            self.assertEqual(preview(self.c),(200,"sales"))
        self.assertEqual(accept(self.c),"CREATED")
        self.assertEqual(accept(self.c),"INVITE_UNAVAILABLE")
        self.checkrows(2,1)

    def test_two_accepts(self):
        self.assertEqual(self.race(lambda c,i:accept(c,user="U"+str(i))),
                         ["CREATED","INVITE_UNAVAILABLE"])
        self.checkrows(2,1)
        self.assertEqual(self.c.execute("""SELECT count(*) FROM invitation i JOIN lead l
            ON i.sample_lead_id=l.id WHERE l.assigned_to=i.used_by""").fetchone()[0],1)

    def test_expiry_revoke_wrong_route(self):
        self.assertEqual(accept(self.c,now=20),"INVITE_UNAVAILABLE")
        self.assertEqual(accept(self.c,"digest-B"),"INVITE_UNAVAILABLE")
        self.c.execute("UPDATE invitation SET state='revoked'")
        self.assertEqual(accept(self.c),"INVITE_UNAVAILABLE")
        self.checkrows(1,0)

    def test_issuer_lost_authority(self):
        self.c.execute("UPDATE member SET auth_epoch=auth_epoch+1")
        self.assertEqual(preview(self.c),(410,None))
        self.assertEqual(accept(self.c),"INVITE_UNAVAILABLE")
        self.checkrows(1,0)

    def test_email_existing(self):
        self.assertEqual(accept(self.c,user="OWNER"),"LOGIN_REQUIRED")
        self.assertEqual(inspect(self.c,"digest-A")["state"],"pending")
        self.assertEqual(self.c.execute("SELECT role FROM member WHERE id='O'").fetchone()[0],"owner")
        self.assertIsNone(self.c.execute("SELECT assigned_to FROM lead WHERE id='L1'").fetchone()[0])
        self.checkrows(1,0)

    def test_rollback(self):
        with self.assertRaises(RuntimeError):
            accept(self.c,fail=True)
        self.checkrows(1,0)
        self.assertEqual(accept(self.c),"CREATED")

    def test_assignment_guard(self):
        self.c.execute("UPDATE lead SET sample=0 WHERE id='L1'")
        self.assertEqual(accept(self.c),"LEAD_CONFLICT")
        self.assertEqual(inspect(self.c,"digest-A")["state"],"revoked")
        self.assertEqual(self.c.execute("SELECT count(*) FROM member").fetchone()[0],1)
        self.assertEqual(self.c.execute("SELECT count(*) FROM change_log").fetchone()[0],0)
        self.assertEqual(self.c.execute("SELECT outcome FROM audit").fetchone()[0],"lead_conflict")
        self.assertEqual(preview(self.c),(410,None))

    def test_cross_workspace_and_assignee(self):
        accept(self.c)
        sign_in_fixture(self.c)
        self.assertEqual(read_lead(self.c,"A","S1","L1"),200)
        self.assertEqual(read_lead(self.c,"A","S1","L2"),404)
        self.assertEqual(read_lead(self.c,"B","S1","L1"),401)
        with closing(connect(self.alt)) as b:
            self.assertEqual(read_lead(b,"B","S1","L1"),401)
            self.assertEqual(accept(b,"digest-A"),"INVITE_UNAVAILABLE")
            self.assertEqual(accept(b,"digest-B"),"CREATED")
            self.assertTrue(sign_in_fixture(b,name="S2"))
            self.assertEqual(read_lead(b,"B","S2","L1"),200)
            self.assertEqual(locate_lead(b,"B","S2","L1")[1]["name"],"GH-01 Demo B")
            self.assertEqual(locate_lead(self.c,"A","S1","L1")[1]["name"],"GH-01 Demo A")

    def test_lock_all_sessions(self):
        accept(self.c)
        for s in ("S1","S2"):
            sign_in_fixture(self.c,s)
            self.assertEqual(read_lead(self.c,"A",s,"L1"),200)
        with tx(self.c):
            self.c.execute("UPDATE member SET state='locked',auth_epoch=auth_epoch+1 WHERE id='U1'")
            self.c.execute("UPDATE login_session SET revoked_at=12 WHERE member_id='U1'")
        self.assertFalse(sign_in_fixture(self.c,"S3"))
        self.c.execute("UPDATE member SET state='active' WHERE id='U1'")
        for s in ("S1","S2"):
            self.assertEqual(read_lead(self.c,"A",s,"L1",now=13),401)

    def test_session_expiry_and_assignment_removed(self):
        accept(self.c)
        sign_in_fixture(self.c)
        self.assertEqual(read_lead(self.c,"A","S1","L1",now=60),401)
        self.c.execute("UPDATE lead SET assigned_to=NULL")
        self.assertEqual(read_lead(self.c,"A","S1","L1"),404)

    def test_no_owner_invite(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.c.execute("UPDATE invitation SET role='owner'")

    def test_duplicate_event_and_conflict(self):
        self.assertEqual(self.race(lambda c,i:ingest(c)),["new-C1-E1"]*2)
        self.assertEqual(ingest(self.c,content="different"),"CONFLICT")
        self.assertNotEqual(ingest(self.c,"C2"),"new-C1-E1")
        for table in ("change_log","crm_inbox"):
            self.assertEqual(self.c.execute("SELECT count(*) FROM "+table).fetchone()[0],2)
        self.assertEqual(self.c.execute("SELECT count(*) FROM lead").fetchone()[0],4)
        self.assertEqual(self.c.execute("""SELECT count(*) FROM crm_inbox
            WHERE connection_id='C1' AND event_id='E1' AND payload_digest='sample-payload-v1'""").fetchone()[0],1)
        self.assertEqual(self.c.execute("""SELECT count(*) FROM change_log
            WHERE resource_id='new-C1-E1' AND event_type='lead.created'""").fetchone()[0],1)

    def test_returning_customer_new_opportunity(self):
        for i in (1,2):
            self.c.execute("INSERT INTO opportunity VALUES(?,'L1','open',3)",(str(i),))
        self.assertEqual(self.c.execute("SELECT COUNT(*) FROM opportunity WHERE lead_id='L1'").fetchone()[0],2)

    def test_restored_workspace_epoch(self):
        accept(self.c)
        sign_in_fixture(self.c)
        with closing(connect(self.path.with_name("restore.sqlite"))) as dst:
            self.c.backup(dst)
            with tx(dst):
                dst.execute("UPDATE workspace SET access_epoch=access_epoch+1")
                dst.execute("UPDATE invitation SET state='revoked' WHERE state='pending'")
                dst.execute("UPDATE reset_code SET state='revoked' WHERE state='pending'")
            self.assertEqual(dst.execute("PRAGMA integrity_check").fetchone()[0],"ok")
            self.assertEqual(dst.execute("PRAGMA foreign_key_check").fetchall(),[])
            self.assertEqual(read_lead(dst,"A","S1","L1"),401)
            self.assertTrue(sign_in_fixture(dst,name="new"))
            self.assertEqual(read_lead(dst,"A","new","L1"),200)

    def test_gh01_29_and_30(self):
        self.assertEqual(quote(29),11600000)
        self.assertEqual(quote(30),11400000)
        self.assertEqual(quote(30,rule="rollback"),12000000)
        self.assertEqual(quote(30,bot="other"),12000000)

    def test_gh01_window(self):
        self.assertEqual(quote(30,"2026-12-31T16:59:59+00:00"),12000000)
        self.assertEqual(quote(30,"2026-12-31T17:00:00+00:00"),11400000)
        self.assertEqual(quote(30,"2027-02-01T00:00:00+07:00"),12000000)

    def test_private_price_and_handoff(self):
        self.assertEqual(quote(30,rule="A-only",customer="A"),11400000)
        self.assertEqual(quote(30,rule="A-only",customer="B"),12000000)
        self.assertEqual(quote(30,agreed=False),"HANDOFF")
        self.assertEqual(quote(30,price_current=False),"HANDOFF")
        self.assertEqual(quote(30,handoff=True),"HANDOFF")


if __name__=="__main__":
    print("Python fixtures, SQLite",sqlite3.sqlite_version)
    unittest.main(verbosity=2)
