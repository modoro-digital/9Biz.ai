"""Executable design examples for 9BIZ.AI. Run with Python 3.10+.

Only isolated SQLite fixtures and synthetic data. This does not exercise a channel,
Cloudflare, PostgreSQL, IAM, the LLM or the application's future Rust code.
Two tenants share the fixture to test key scoping. In the proposed deployment,
each tenant's guard and writes must be in the same physical database.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Barrier
import unittest

DDL = """
CREATE TABLE guard (
    ws TEXT PRIMARY KEY, epoch INTEGER, writable INTEGER,
    policy INTEGER, paused INTEGER
);
CREATE TABLE conversation (
    ws TEXT, id TEXT, owner TEXT, rev INTEGER, last_seq INTEGER,
    PRIMARY KEY(ws, id)
);
CREATE TABLE inbox (
    ws TEXT, provider TEXT, channel_account TEXT, provider_event TEXT,
    PRIMARY KEY(ws, provider, channel_account, provider_event)
);
CREATE TABLE outbox (
    ws TEXT, kind TEXT, source TEXT, origin TEXT, item TEXT,
    PRIMARY KEY(ws, kind, source, origin, item)
);
CREATE TABLE grant_review (ws TEXT, reviewer TEXT, PRIMARY KEY(ws, reviewer));
CREATE TABLE proposal (
    ws TEXT, id TEXT, thread TEXT, rev INTEGER, policy INTEGER, payload TEXT,
    expires INTEGER, status TEXT, reviewer TEXT, PRIMARY KEY(ws, id)
);
CREATE UNIQUE INDEX one_unresolved_send_per_thread ON proposal(ws, thread)
    WHERE status IN ('sending', 'unknown');
CREATE TRIGGER received AFTER INSERT ON inbox BEGIN
    INSERT INTO outbox VALUES (
        NEW.ws, 'received', NEW.provider, NEW.channel_account, NEW.provider_event
    );
END;
CREATE TRIGGER approved AFTER UPDATE OF status ON proposal
WHEN OLD.status='pending' AND NEW.status='approved' BEGIN
    INSERT INTO outbox VALUES (NEW.ws, 'send', 'care', NEW.thread, NEW.id);
END;
"""

# A failed conditional UPDATE normally affects zero rows. The AFTER UPDATE
# trigger only produces an outbox entry if the matching row actually changed.
GUARD = """
    EXISTS (SELECT 1 FROM guard g WHERE g.ws=p.ws AND g.epoch=:epoch
        AND g.writable=1 AND g.paused=0 AND g.policy=p.policy)
    AND EXISTS (SELECT 1 FROM conversation c WHERE c.ws=p.ws AND c.id=p.thread
        AND c.rev=p.rev AND c.owner='bot')
    AND EXISTS (SELECT 1 FROM grant_review r
        WHERE r.ws=p.ws AND r.reviewer=:reviewer)
    AND p.ws=:ws AND p.id=:item AND p.payload=:payload AND p.expires>:now
"""
DECIDE = """
    UPDATE proposal AS p SET status='approved', reviewer=:reviewer
    WHERE p.status='pending' AND
""" + GUARD
CLAIM = """
    UPDATE proposal AS p SET status='sending'
    WHERE p.status='approved' AND p.reviewer=:reviewer
    AND NOT EXISTS (
        SELECT 1 FROM proposal old WHERE old.ws=p.ws AND old.thread=p.thread
            AND old.status IN ('sending','unknown')
    ) AND
""" + GUARD

# Abruptly exit the test child without a clean SQLite shutdown.
# It uses the temporary fixture and never contacts a real provider.
INTERRUPT_WORKER = """
import json, os, sqlite3, sys
path, boundary, decide, claim, params = json.load(sys.stdin)
db = sqlite3.connect(path, isolation_level=None)
db.execute('BEGIN IMMEDIATE')
if db.execute(decide, params).rowcount != 1:
    raise RuntimeError('fixture did not accept the decision')
if boundary == 'after_claim':
    db.execute('COMMIT')
    if db.execute(claim, params).rowcount != 1:
        raise RuntimeError('fixture did not commit the claim')
os._exit(17)
"""


class DesignChecks(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:", isolation_level=None)
        self.addCleanup(self.db.close)
        self.db.executescript(DDL)
        for ws in ("A", "B"):
            self.run_sql("INSERT INTO guard VALUES (?,3,1,7,0)", ws)
            self.run_sql("INSERT INTO conversation VALUES (?,'C','bot',4,0)", ws)
            self.run_sql("INSERT INTO grant_review VALUES (?,?)", ws, ws + "-lead")
            # The payload represents immutable, canonical action parameters.
            self.run_sql(
                "INSERT INTO proposal VALUES (?,'P','C',4,7,'C/discount/12',100,'pending',NULL)",
                ws,
            )
        self.run_sql("INSERT INTO grant_review VALUES ('A','A-second')")

    def run_sql(self, sql, *args):
        return self.db.execute(sql, args)

    def count(self, kind):
        return self.run_sql("SELECT count(*) FROM outbox WHERE kind=?", kind).fetchone()[0]

    def params(self, **overrides):
        base = dict(ws="A", item="P", reviewer="A-lead", epoch=3, now=80,
                    payload="C/discount/12")
        return base | overrides

    def change(self, sql=DECIDE, **overrides):
        return self.db.execute(sql, self.params(**overrides)).rowcount

    def restart_at(self, boundary):
        self.assertIn(boundary, ("before_commit", "after_claim"))
        directory = TemporaryDirectory(prefix="9biz-restart-")
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / "synthetic.db"
        with closing(sqlite3.connect(path)) as target:
            self.db.backup(target)
        child = subprocess.run(
            [sys.executable, "-I", "-B", "-c", INTERRUPT_WORKER],
            input=json.dumps([str(path), boundary, DECIDE, CLAIM, self.params()]),
            capture_output=True, text=True, timeout=15, check=False,
        )
        self.assertEqual(child.returncode, 17, child.stderr)
        self.db = sqlite3.connect(path, isolation_level=None)
        self.addCleanup(self.db.close)
        self.assertEqual(self.run_sql("PRAGMA integrity_check").fetchone()[0], "ok")

    def test_webhook_deduplicates_within_account_and_workspace(self):
        for ws, provider, account in [
            ("A", "x", "oa1"), ("A", "x", "oa1"), ("A", "x", "oa2"),
            ("B", "x", "oa1"), ("A", "y", "oa1")
        ]:
            self.run_sql("INSERT INTO inbox VALUES (?,?,?,'evt1') ON CONFLICT DO NOTHING",
                         ws, provider, account)
        self.assertEqual(self.count("received"), 4)

    def test_cross_workspace_approval_is_rejected(self):
        self.assertEqual(self.change(ws="B"), 0)
        self.assertEqual(self.count("send"), 0)

    def test_only_first_decision_creates_a_send(self):
        self.assertEqual(self.change(), 1)
        self.assertEqual(self.change(reviewer="A-second"), 0)
        self.assertEqual(self.count("send"), 1)

    def test_two_reviewers_racing_on_independent_connections(self):
        ready = Barrier(2, timeout=10)
        with TemporaryDirectory(prefix="9biz-review-") as directory:
            path = Path(directory) / "synthetic.db"
            with closing(sqlite3.connect(path)) as target:
                self.db.backup(target)

            def race(user):
                with closing(sqlite3.connect(path, isolation_level=None, timeout=10)) as db:
                    ready.wait()
                    return db.execute(DECIDE, self.params(reviewer=user)).rowcount

            with ThreadPoolExecutor(max_workers=2) as pool:
                self.assertEqual(sorted(pool.map(race, ["A-lead", "A-second"])), [0, 1])
            with closing(sqlite3.connect(path)) as target:
                self.assertEqual(target.execute("SELECT count(*) FROM outbox").fetchone()[0], 1)

    def test_changed_amount_or_expiry_blocks_a_decision(self):
        self.assertEqual(self.change(payload="C/discount/20"), 0)
        self.assertEqual(self.change(now=100), 0)
        self.assertEqual(self.count("send"), 0)

    def test_no_outbox_after_rollback(self):
        self.run_sql("BEGIN")
        self.assertEqual(self.change(), 1)
        self.run_sql("ROLLBACK")
        self.assertEqual(self.count("send"), 0)
        self.assertEqual(self.change(), 1)

    def test_handoff_invalidates_queued_reply_even_after_handback(self):
        self.assertEqual(self.change(), 1)
        for owner in ("human", "bot"):
            self.run_sql("UPDATE conversation SET owner=?, rev=rev+1 WHERE ws='A'", owner)
            self.assertEqual(self.change(CLAIM), 0)

    def test_revoke_reviewer_before_send(self):
        self.assertEqual(self.change(), 1)
        self.run_sql("DELETE FROM grant_review WHERE reviewer='A-lead'")
        self.assertEqual(self.change(CLAIM), 0)

    def test_new_policy_blocks_old_decision(self):
        self.assertEqual(self.change(), 1)
        self.run_sql("UPDATE guard SET policy=8 WHERE ws='A'")
        self.assertEqual(self.change(CLAIM), 0)

    def test_pause_blocks_outbound_claim(self):
        self.assertEqual(self.change(), 1)
        self.run_sql("UPDATE guard SET paused=1 WHERE ws='A'")
        self.assertEqual(self.change(CLAIM), 0)

    def test_frozen_workspace_and_old_route_cannot_send(self):
        self.assertEqual(self.change(), 1)
        self.run_sql("UPDATE guard SET writable=0 WHERE ws='A'")
        self.assertEqual(self.change(CLAIM), 0)
        # Simulate the target's guard after verified copy. Not a migration.
        self.run_sql("UPDATE guard SET epoch=4, writable=1 WHERE ws='A'")
        self.assertEqual(self.change(CLAIM), 0)
        self.assertEqual(self.change(CLAIM, epoch=4), 1)

    def test_unknown_provider_outcome_is_not_retried_blindly(self):
        self.assertEqual(self.change(), 1)
        self.assertEqual(self.change(CLAIM), 1)
        self.assertEqual(self.change(CLAIM), 0)
        self.run_sql("UPDATE proposal SET status='unknown' WHERE ws='A' AND id='P'")
        self.assertEqual(self.change(CLAIM), 0)

    def test_restart_before_commit_no_ghost_message(self):
        self.restart_at("before_commit")
        self.assertEqual(self.count("send"), 0)
        self.assertEqual(self.change(), 1)
        self.assertEqual(self.count("send"), 1)

    def test_restart_after_claim_reconciles_instead_of_resending(self):
        self.restart_at("after_claim")
        self.assertEqual(self.count("send"), 1)
        self.assertEqual(self.change(), 0)
        self.assertEqual(self.change(CLAIM), 0)
        status = self.run_sql("SELECT status FROM proposal WHERE ws='A' AND id='P'")
        self.assertEqual(status.fetchone()[0], "sending")
        # A synthetic positive receipt, matched to this workspace and action.
        receipt = """UPDATE proposal SET status='accepted'
                     WHERE ws='A' AND id='P' AND status IN ('sending','unknown')"""
        self.assertEqual(self.run_sql(receipt).rowcount, 1)
        self.assertEqual(self.run_sql(receipt).rowcount, 0)
        self.assertEqual(self.change(CLAIM), 0)
        self.assertEqual(self.count("send"), 1)

    def test_one_unresolved_send_blocks_later_reply_in_same_thread_only(self):
        self.run_sql(
            "INSERT INTO proposal VALUES ('A','Q','C',4,7,'C/discount/12',100,'pending',NULL)"
        )
        self.assertEqual(self.change(), 1)
        self.assertEqual(self.change(item="Q"), 1)
        self.assertEqual(self.change(CLAIM), 1)
        self.assertEqual(self.change(CLAIM, item="Q"), 0)
        self.run_sql("UPDATE proposal SET status='unknown' WHERE ws='A' AND id='P'")
        self.assertEqual(self.change(CLAIM, item="Q"), 0)
        self.assertEqual(self.change(ws="B", reviewer="B-lead"), 1)
        self.assertEqual(self.change(CLAIM, ws="B", reviewer="B-lead"), 1)
        self.run_sql("UPDATE proposal SET status='accepted' WHERE ws='A' AND id='P'")
        self.assertEqual(self.change(CLAIM, item="Q"), 1)

    def test_gap_waits_for_previous_event(self):
        def advance(seq):
            return self.run_sql(
                "UPDATE conversation SET last_seq=? WHERE ws='A' AND id='C' AND last_seq=?",
                seq, seq - 1,
            ).rowcount

        self.assertEqual([advance(i) for i in (2, 1, 2, 1)], [0, 1, 1, 0])


if __name__ == "__main__":
    unittest.main(verbosity=2)
