"""SAD 1.0. Regression fixtures for the seven-role review.

No server, IPC/Windows identity assertion, network, password or real tokens.
Captured Windows identity / tag / time arguments are synthetic test symbols.
The control DB and group DB are physically separate in these tests.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from pathlib import Path
import sqlite3
from tempfile import TemporaryDirectory
from threading import Barrier
import unittest

import check_local as m
from check_day7 import Conversation

CONTROL = (m.HERE / "control.sql").read_text(encoding="utf-8")


def one(c, sql, args=()):
    return c.execute(sql, args).fetchone()[0]


def race(path, fn):
    start = Barrier(2, timeout=10)
    def call(i):
        with closing(m.connect(path)) as c:
            start.wait()
            return fn(c, i)
    with ThreadPoolExecutor(max_workers=2) as pool:
        return sorted(pool.map(call, (1, 2)))


def reserve(c, iid, now=5, expiry=20, lead="L1"):
    """One pending invitation per demo lead. Caller is the fixture Owner."""
    with m.tx(c):
        # Cleanup must share the predicate used at preview and accept. Never
        # let an expired grant keep a sample reserved until background cleanup.
        held=c.execute("""SELECT id,digest FROM invitation
            WHERE state='pending' AND sample_lead_id=?""",(lead,)).fetchone()
        if held and not m.eligible_invite(c,held["digest"],now):
            c.execute("UPDATE invitation SET state='revoked' WHERE id=? AND state='pending'",
                      (held["id"],))
        if not c.execute("""SELECT 1 FROM lead WHERE id=? AND sample=1
            AND assigned_to IS NULL""", (lead,)).fetchone():
            return 409
        if c.execute("""SELECT 1 FROM invitation WHERE state='pending'
            AND sample_lead_id=?""", (lead,)).fetchone():
            return 409
        c.execute("""INSERT INTO invitation(id,digest,role,created_by,issuer_epoch,
            sample_lead_id,created_at,expires_at) VALUES(?,?,'sales','O',1,?,?,?)""",
            (iid, "demo-"+iid, lead, now, expiry))
        return 201


def member(c, uid, role):
    c.execute("""INSERT INTO member(id,email_key,password_phc,role,created_at)
        VALUES(?,?,'fixture',?,1)""", (uid,uid+"@example.invalid",role))
    assert m.sign_in_fixture(c, "session-"+uid, uid)


def grant(c, uid, action, scope, expires=20):
    c.execute("INSERT INTO permission_grant VALUES(?,?,?,'O',?)",
              (uid, action, scope, expires))


def withdraw_grants(c,uid,now):
    # A grant renewed later must not revive a stale invitation or session.
    with m.tx(c):
        c.execute("DELETE FROM permission_grant WHERE member_id=?",(uid,))
        c.execute("UPDATE member SET auth_epoch=auth_epoch+1 WHERE id=?",(uid,))
        c.execute("UPDATE login_session SET revoked_at=? WHERE member_id=?",(now,uid))
        c.execute("UPDATE invitation SET state='revoked' WHERE created_by=? AND state='pending'",(uid,))


def lock(c, actor, target, now=11):
    """The fixture assumes an already authenticated caller."""
    with m.tx(c):
        if actor == target:
            return 403
        row = c.execute("""SELECT a.role actor,t.role target,EXISTS(
            SELECT 1 FROM permission_grant g JOIN member o ON g.granted_by=o.id
            WHERE g.member_id=a.id AND g.action='member.lock' AND g.scope_id=t.id
            AND o.state='active' AND o.role='owner' AND g.expires_at>?) ok
            FROM member a,member t WHERE a.id=? AND t.id=? AND a.state='active'""",
            (now,actor,target)).fetchone()
        if not row or row["target"] == "owner":
            return 403
        if row["actor"] != "owner" and not (
            row["actor"] == "manager" and row["target"] in {"sales","care"} and row["ok"]
        ):
            return 403
        c.execute("UPDATE member SET state='locked',auth_epoch=auth_epoch+1 WHERE id=?",(target,))
        c.execute("UPDATE login_session SET revoked_at=? WHERE member_id=?", (now,target))
        c.execute("UPDATE invitation SET state='revoked' WHERE created_by=? AND state='pending'",(target,))
        return 200


def cursor_for(c,uid,now=11):
    """Internal cursor binding, not wire format. Run inside the same snapshot as page 1."""
    row=c.execute("""SELECT w.id ws,m.id uid,m.scope_epoch,
        (SELECT min(expires_at) FROM permission_grant
         WHERE member_id=m.id AND action='lead.read' AND expires_at>?) as valid_until
        FROM workspace w CROSS JOIN member m WHERE m.id=?""",(now,uid)).fetchone()
    return dict(row)


def deliver(c, session, ws, cursor, queued, now=11):
    """Filter immediately before flush, session before cursor before each resource."""
    with m.tx(c):
        state = c.execute("""SELECT m.id uid,m.scope_epoch FROM member m JOIN login_session s
            ON m.id=s.member_id CROSS JOIN workspace w WHERE w.id=? AND s.digest=?
            AND m.state='active' AND m.auth_epoch=s.member_epoch AND s.revoked_at IS NULL
            AND s.expires_at>? AND w.access_epoch=s.workspace_epoch""",(ws,session,now)).fetchone()
        if not state:
            return 401, []
        if (cursor['ws']!=ws or cursor['uid']!=state['uid']
                or state['scope_epoch']!=cursor['scope_epoch']
                or (cursor['valid_until'] is not None and now>=cursor['valid_until'])):
            return 410, []
        return 200, [k for k in queued if m.read_lead(c,ws,session,k,now)==200]


def stage(c, sid, request, tag, proposed_id):
    """This fixture models only initial bootstrap and replay, using a fake keyed tag."""
    with m.tx(c):
        host = c.execute("SELECT * FROM host_bootstrap").fetchone()
        if sid != host["designated_sid"]:
            return 403,None
        old = c.execute("SELECT * FROM registry WHERE actor_sid=? AND request_id=?",
                        (sid,request)).fetchone()
        if old:
            # Read-only exception for replay of the original local bootstrap.
            # It never issues a session or permits additional privileged writes.
            if host["first_workspace_id"]!=old["workspace_id"]:
                return 403,None
            if tag != old["input_tag"]:
                return 409,None
            if old["state"] == "quarantine":
                return 503,None
            return (200 if old["state"]=="ready" else 202),old["workspace_id"]
        if host["state"] != "initial":
            return 403,None
        c.execute("INSERT INTO registry VALUES(?,?,?,?,'demo-root','provisioning',1,1)",
                  (proposed_id,sid,request,tag))
        c.execute("UPDATE host_bootstrap SET state='provisioning',first_workspace_id=?",
                  (proposed_id,))
        return 202,proposed_id


def finish(c, base, wid, inject_crash=False):
    """Single recovery worker. Test the explicit crash point after same-volume rename."""
    tmp, final = base/(wid+".staging"), base/wid
    if not final.exists():
        tmp.mkdir()
        m.initialize(tmp/"main.sqlite",wid)
        tmp.rename(final)
    if inject_crash:
        raise InterruptedError("after rename")
    with closing(m.connect(final/"main.sqlite")) as db:
        ok = (one(db,"SELECT id FROM workspace")==wid and
              one(db,"SELECT count(*) FROM member WHERE role='owner'")==1 and
              one(db,"PRAGMA user_version")==1 and one(db,"PRAGMA integrity_check")=="ok"
              and not db.execute("PRAGMA foreign_key_check").fetchall())
    with m.tx(c):
        c.execute("UPDATE registry SET state=? WHERE workspace_id=?",
                  ("ready" if ok else "quarantine",wid))
        if ok:
            c.execute("UPDATE host_bootstrap SET state='owned'")
    return 201 if ok else 503


class Review(unittest.TestCase):
    def setUp(self):
        d = TemporaryDirectory(prefix="9biz-review-")
        self.addCleanup(d.cleanup)
        self.root = Path(d.name)
        self.path = self.root/"A.sqlite"
        m.initialize(self.path,"A")
        self.c = m.connect(self.path)
        self.addCleanup(self.c.close)

    def control(self):
        db = m.connect(self.root/"control.sqlite")
        self.addCleanup(db.close)
        db.executescript(CONTROL)
        db.execute("INSERT INTO host_bootstrap VALUES(1,'designated','initial',NULL)")
        return db

    def test_bootstrap_concurrent_and_rename_recovery(self):
        db = self.control()
        self.assertEqual(stage(db,'installer','req','tag','Z'),(403,None))
        answers = race(self.root/'control.sqlite',
                       lambda c,i:stage(c,'designated','req','tag','W'+str(i)))
        self.assertEqual(answers[0],answers[1])
        self.assertEqual(stage(db,'designated','different','tag','Z'),(403,None))
        status,wid = answers[0]
        self.assertEqual(status,202)
        self.assertEqual(one(db,"SELECT count(*) FROM registry"),1)
        self.assertEqual(stage(db,'designated','req','other','Z'),(409,None))
        with self.assertRaises(InterruptedError):
            finish(db,self.root,wid,True)
        self.assertEqual(one(db,"SELECT state FROM registry"),"provisioning")
        self.assertEqual(stage(db,'designated','req','tag','Z'),(202,wid))
        self.assertEqual(finish(db,self.root,wid),201)
        # Lost response after ready. Reopen with no application session.
        with closing(m.connect(self.root/'control.sqlite')) as reopened:
            count=reopened.total_changes
            self.assertEqual(stage(reopened,'designated','req','tag','Z'),(200,wid))
            self.assertEqual(stage(reopened,'installer','req','tag','Z'),(403,None))
            self.assertEqual(stage(reopened,'designated','req','different','Z'),(409,None))
            self.assertEqual(stage(reopened,'designated','req2','tag','Z'),(403,None))
            self.assertEqual(reopened.total_changes,count)
        self.assertEqual([p.name for p in self.root.iterdir() if p.is_dir()],[wid])
        with closing(m.connect(self.root/wid/'main.sqlite')) as x:
            self.assertEqual(one(x,"SELECT count(*) FROM member WHERE role='owner'"),1)

    def test_bootstrap_quarantines_wrong_database(self):
        db = self.control()
        stage(db,'designated','req','tag','W1')
        (self.root/'W1').mkdir()
        m.initialize(self.root/'W1'/'main.sqlite','wrong')
        self.assertEqual(finish(db,self.root,'W1'),503)
        self.assertEqual(stage(db,'designated','req','tag','Z'),(503,None))
        self.assertEqual(one(db,"SELECT count(*) FROM registry WHERE state='ready'"),0)

    def test_route_uses_registered_host_and_db_id(self):
        db=self.control()
        stage(db,'designated','req','tag','A')
        finish(db,self.root,'A')
        db.execute("INSERT INTO hostname VALUES('a.example.invalid','A',5,1)")
        def route(host,forwarded):
            # Ignore arbitrary forwarding metadata. Fixture inputs already normalized.
            r=db.execute("""SELECT workspace_id FROM registry JOIN hostname USING(workspace_id)
                WHERE host=? AND enabled=1 AND state='ready'""",(host,)).fetchone()
            return r[0] if r and r[0]==one(self.c,"SELECT id FROM workspace") else None
        self.assertIsNone(route('bad.example.invalid','a.example.invalid'))
        self.assertEqual(route('a.example.invalid','bad.example.invalid'),'A')
        self.c.execute("UPDATE workspace SET id='B'")
        self.assertIsNone(route('a.example.invalid','a.example.invalid'))

    def test_two_issues_reserve_then_release(self):
        c=self.c
        c.execute("UPDATE invitation SET state='revoked'")
        self.assertEqual(race(self.path,lambda x,i:reserve(x,"IX"+str(i))),[201,409])
        with self.assertRaises(sqlite3.IntegrityError):
            c.execute("UPDATE invitation SET state='pending' WHERE id='I1'")
        self.assertEqual(reserve(c,'I3',20,40),201)
        self.assertEqual(m.accept(c,"demo-I3",now=21),"CREATED")
        self.assertEqual(reserve(c,'I4',22,40),409)

    def test_busy_and_lost_response(self):
        c=self.c
        with m.tx(c), closing(m.connect(self.path)) as other:
            other.execute("PRAGMA busy_timeout=1")
            try:
                m.accept(other)
            except sqlite3.OperationalError as err:
                self.assertIn("locked",str(err).lower())
                status=503
            else:
                self.fail("concurrent writer was accepted")
            self.assertEqual(status,503)
        self.assertEqual(one(c,"SELECT count(*) FROM member"),1)
        self.assertEqual(one(c,"SELECT count(*) FROM change_log"),0)
        self.assertEqual(one(c,"SELECT count(*) FROM audit"),0)
        self.assertEqual(m.preview(c),(200,"sales"))
        m.accept(c)  # Simulated response lost after successful commit.
        self.assertEqual(m.accept(c),"INVITE_UNAVAILABLE")
        self.assertEqual(one(c,"SELECT count(*) FROM member"),2)
        self.assertEqual(one(c,"SELECT count(*) FROM audit"),1)
        self.assertEqual(one(c,"SELECT count(*) FROM lead WHERE assigned_to='U1'"),1)
        events=[tuple(r) for r in c.execute("""SELECT event_type,resource_id,version
            FROM change_log ORDER BY event_type""")]
        self.assertEqual(events,[('lead.changed','L1',2),('member.created','U1',1)])

    def test_old_snapshot_invalidates_pending_links(self):
        c=self.c
        c.execute("INSERT INTO reset_code VALUES('test-reset','O',99,'pending')")
        self.assertEqual(m.preview(c),(200,"sales"))
        with closing(m.connect(self.root/"restored.sqlite")) as restored:
            c.backup(restored)
            with m.tx(restored):
                restored.execute("UPDATE workspace SET access_epoch=access_epoch+1")
                for table in ("invitation","reset_code"):
                    restored.execute("UPDATE "+table+" SET state='revoked' WHERE state='pending'")
            self.assertEqual(m.preview(restored),(410,None))
            self.assertEqual(m.accept(restored),"INVITE_UNAVAILABLE")
            self.assertEqual(one(restored,"SELECT state FROM reset_code"),"revoked")
            self.assertEqual(one(restored,"SELECT count(*) FROM member"),1)
        self.assertEqual(m.preview(c),(200,"sales"))  # original was not changed

    def test_five_roles_and_assignee(self):
        c=self.c
        m.accept(c)
        for name,role in [('M','manager'),('C','care'),('T','trainer')]:
            member(c,name,role)
        for uid in ('O','U1'):
            self.assertTrue(m.sign_in_fixture(c,'session-'+uid,uid))
        c.execute("UPDATE lead SET assigned_to='C' WHERE id='L2'")
        def visible(uid, now=11):
            return [x for x in ('L1','L2') if m.read_lead(c,'A','session-'+uid,x,now)==200]
        self.assertEqual(visible('O'),['L1','L2'])
        self.assertEqual(visible('M'),['L1','L2'])
        self.assertEqual(visible('U1'),['L1'])
        self.assertEqual(visible('C'),['L2'])
        self.assertEqual(visible('T'),[])
        grant(c,'T','lead.read','L2')
        self.assertEqual(visible('T'),['L2'])
        self.assertEqual(visible('T',20),[])

    def test_invitation_grant_scope_expiry_and_revoke(self):
        c=self.c
        member(c,'M','manager')
        c.execute("UPDATE invitation SET created_by='M',issuer_grant_until=15")
        grant(c,'M','invite.manage','B')
        self.assertEqual(m.preview(c),(410,None))
        grant(c,'M','invite.manage','A',15)
        self.assertEqual(m.preview(c),(200,"sales"))
        self.assertEqual(m.preview(c,now=15),(410,None))
        self.assertEqual(m.accept(c,now=15),"INVITE_UNAVAILABLE")
        # Reauthorizing without a revocation job must not revive the original
        # invite. Save and restore the fixture to also test the expired-only path.
        with closing(m.connect(self.root/"renewal.sqlite")) as renewed:
            c.backup(renewed)
            renewed.execute("UPDATE permission_grant SET expires_at=30 WHERE scope_id='A'")
            self.assertEqual(m.preview(renewed,now=16),(410,None))
            self.assertEqual(m.accept(renewed,now=16),"INVITE_UNAVAILABLE")
            self.assertEqual(one(renewed,"SELECT count(*) FROM change_log"),0)
            self.assertEqual(one(renewed,"SELECT count(*) FROM member"),2)
            self.assertEqual(reserve(renewed,'I-new',now=16,expiry=40),201)
            self.assertEqual(m.accept(renewed,'demo-I-new',now=17),"CREATED")
            self.assertEqual(one(renewed,"SELECT count(*) FROM member"),3)
        # At t=15, grant has expired while the invitation itself expires at 20.
        self.assertEqual(reserve(c,'I-new',now=15,expiry=40),201)
        self.assertEqual(m.inspect(c,"digest-A")["state"],"revoked")
        self.assertEqual(m.preview(c,"demo-I-new",16),(200,"sales"))
        withdraw_grants(c,'M',15)
        grant(c,'M','invite.manage','A',30)
        self.assertEqual(m.preview(c,now=16),(410,None))
        self.assertEqual(m.accept(c,now=16),"INVITE_UNAVAILABLE")
        self.assertEqual(m.read_lead(c,"A","session-M","L1",now=16),401)

    def test_granted_manager_permitted_roles(self):
        c=self.c
        member(c,'M','manager')
        grant(c,'M','invite.manage','A',15)
        c.execute("UPDATE invitation SET created_by='M',issuer_grant_until=15,role='manager',sample_lead_id=NULL")
        self.assertEqual(m.preview(c),(410,None))
        c.execute("UPDATE invitation SET role='care'")
        self.assertEqual(m.accept(c),"CREATED")
        c.execute("UPDATE member SET auth_epoch=auth_epoch+1 WHERE id='M'")
        self.assertEqual(m.read_lead(c,'A','session-M','L1'),401)

    def test_delegated_lock_and_two_devices(self):
        c=self.c
        m.accept(c)
        member(c,'M','manager')
        for s in ('S1','S2'):
            self.assertTrue(m.sign_in_fixture(c,s))
        prior=cursor_for(c,'U1')
        self.assertEqual(lock(c,'M','U1'),403)
        grant(c,'M','member.lock','U1',12)
        self.assertEqual(lock(c,'M','O'),403)
        self.assertEqual(lock(c,'M','M'),403)
        # Show revocation at expiry, then issue a new, separately authorized grant.
        self.assertEqual(lock(c,'M','U1',12),403)
        c.execute("DELETE FROM permission_grant WHERE action='member.lock'")
        grant(c,'M','member.lock','U1',30)
        self.assertEqual(lock(c,'M','U1',13),200)
        for s in ('S1','S2'):
            self.assertEqual(deliver(c,s,'A',prior,['L1'],14),(401,[]))
        c.execute("UPDATE member SET state='active' WHERE id='U1'")
        self.assertEqual(deliver(c,'S1','A',prior,['L1'],14),(401,[]))

    def test_queued_events_recheck_assignment_and_grant(self):
        c=self.c
        m.accept(c)
        prior=cursor_for(c,'U1')
        for s in ('S1','S2'):
            self.assertTrue(m.sign_in_fixture(c,s))
            self.assertEqual(deliver(c,s,'A',prior,['L1','L2']),(200,['L1']))
        with m.tx(c):
            c.execute("UPDATE lead SET assigned_to=NULL,version=version+1 WHERE id='L1'")
            c.execute("UPDATE member SET scope_epoch=scope_epoch+1 WHERE id='U1'")
        for s in ('S1','S2'):
            self.assertEqual(deliver(c,s,'A',prior,['L1']),(410,[]))
            self.assertEqual(deliver(c,s,'A',cursor_for(c,'U1'),['L1']),(200,[]))
        member(c,'T','trainer')
        grant(c,'T','lead.read','L2',15)
        self.assertTrue(m.sign_in_fixture(c,'device2','T'))
        token=cursor_for(c,'T',14)
        self.assertEqual(token['valid_until'],15)
        for session in ('session-T','device2'):
            status,cache=deliver(c,session,'A',token,['L1','L2'],14)
            self.assertEqual((status,cache),(200,['L2']))
            # The grant expires naturally. Neither session nor DB has changed.
            status,queued=deliver(c,session,'A',token,['L2'],15)
            self.assertEqual((status,queued),(410,[]))
            if status==410:
                cache.clear()
            self.assertEqual(cache,[])
            self.assertEqual(m.read_lead(c,'A',session,'L2',15),404)
            reset=cursor_for(c,'T',15)
            self.assertEqual(deliver(c,session,'A',reset,['L2'],15),(200,[]))
            self.assertEqual(deliver(c,session,'A',cursor_for(c,'U1'),['L2'],15),(410,[]))

    def test_snapshot_commit_between_page_and_cursor(self):
        # Shared-cache memory DB would not reproduce this situation. A private
        # on-disk WAL fixture allows a commit while another reader holds a snapshot.
        c=self.c
        self.assertEqual(one(c,"PRAGMA journal_mode=WAL"),"wal")
        c.execute("BEGIN")
        first=one(c,"SELECT version FROM lead WHERE id='L1'")
        with closing(m.connect(self.path)) as writer:
            self.assertEqual(m.accept(writer),"CREATED")
        cursor=one(c,"SELECT coalesce(max(seq),0) FROM change_log")
        c.execute("COMMIT")
        self.assertEqual((first,cursor),(1,0))
        rows=c.execute("SELECT * FROM change_log WHERE seq>? ORDER BY seq",(cursor,)).fetchall()
        self.assertEqual([r['event_type'] for r in rows],['lead.changed','member.created'])
        applied={}
        for row in [rows[0],*rows]:  # disconnected before checkpoint, first event replayed
            applied[row['resource_id']]=max(row['version'],applied.get(row['resource_id'],0))
        self.assertEqual(applied,{'L1':2,'U1':1})
        self.assertEqual(applied['L1'],one(c,"SELECT version FROM lead WHERE id='L1'"))

    def test_two_workers_claim_one_case(self):
        c=self.c
        c.executescript("""CREATE TABLE handoff(id TEXT PRIMARY KEY,status TEXT,owner TEXT,
            revision INTEGER); INSERT INTO handoff VALUES('H','waiting',NULL,2);""")
        def claim(db,i):
            with m.tx(db):
                return db.execute("""UPDATE handoff SET owner=?,status='held',revision=revision+1
                    WHERE id='H' AND status='waiting' AND revision=2""",("agent"+str(i),)).rowcount
        self.assertEqual(race(self.path,claim),[0,1])
        self.assertEqual(one(c,"SELECT revision FROM handoff"),3)
        self.assertIn(one(c,"SELECT owner FROM handoff"),{'agent1','agent2'})

    def test_gh01_sources_and_nonstacking(self):
        def quote(prices,rules,customer):
            if len(set(prices))!=1 or prices[0]!=400000:
                return 'HANDOFF'
            eligible=[r for r in rules if r=='jan' or (r=='A-only' and customer=='A')]
            if len(eligible)>1:
                return 'HANDOFF'
            return m.quote(30,rule=eligible[0] if eligible else 'none',customer=customer)
        self.assertEqual(quote([],['jan'],'A'),'HANDOFF')
        self.assertEqual(quote([400000,410000],['jan'],'B'),'HANDOFF')
        self.assertEqual(quote([400000],['jan','A-only'],'A'),'HANDOFF')
        self.assertEqual(quote([400000],['jan','A-only'],'B'),11400000)
        self.assertEqual(quote([400000],['A-only'],'B'),12000000)

    def test_rollback_one_workspace_and_one_receipt(self):
        a,b=(Conversation(ws,'fake','shop','peer','T','sales') for ws in ('A','B'))
        rules={'A':'jan','B':'jan'}
        first=a.propose()
        second=b.propose()
        self.assertEqual(m.quote(30,rule=rules['A']),11400000)
        rules['A']='rollback'
        a.epoch+=1
        self.assertFalse(a.send(first,'reply'))
        self.assertFalse(a.send(second,'reply'))
        self.assertEqual(m.quote(30,rule=rules['A']),12000000)
        self.assertEqual(m.quote(30,rule=rules['B']),11400000)
        self.assertEqual(b.propose(),second)
        self.assertTrue(a.send(a.propose(),'reply'))
        self.assertTrue(a.reconcile('reply','accepted'))
        self.assertFalse(a.send(a.propose(),'reply'))
        self.assertEqual(a.delivery,{'reply':'accepted'})
        self.assertEqual(b.delivery,{})


if __name__=="__main__":
    unittest.main(verbosity=2)

