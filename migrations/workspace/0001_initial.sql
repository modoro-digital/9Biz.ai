-- 9BIZ Local, SAD 1.0, reference model for M01/M02, one file per workspace.
-- Set foreign_keys and busy_timeout for EVERY connection. No real data belongs here.
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
BEGIN IMMEDIATE;
CREATE TABLE workspace (
  id TEXT PRIMARY KEY NOT NULL,
  singleton INTEGER NOT NULL DEFAULT 1 UNIQUE CHECK(singleton=1),
  name TEXT NOT NULL,
  access_epoch INTEGER NOT NULL DEFAULT 1 CHECK(access_epoch>0)
) STRICT;

CREATE TABLE member (
  id TEXT PRIMARY KEY NOT NULL,
  email_key TEXT NOT NULL UNIQUE,
  password_phc TEXT NOT NULL,
  verified_at INTEGER,
  role TEXT NOT NULL CHECK(role IN ('owner','manager','sales','care','trainer')),
  state TEXT NOT NULL DEFAULT 'active' CHECK(state IN ('active','locked')),
  auth_epoch INTEGER NOT NULL DEFAULT 1 CHECK(auth_epoch>0),
  -- Scope changes invalidate the cursor; active sessions may stay open.
  scope_epoch INTEGER NOT NULL DEFAULT 1 CHECK(scope_epoch>0),
  created_at INTEGER NOT NULL
) STRICT;
CREATE UNIQUE INDEX one_owner ON member(role) WHERE role='owner';

CREATE TABLE permission_grant (
  member_id TEXT NOT NULL REFERENCES member(id),
  action TEXT NOT NULL CHECK(action IN ('invite.manage','member.lock','agent.manage','knowledge.publish','lead.read')),
  scope_id TEXT NOT NULL,
  granted_by TEXT NOT NULL REFERENCES member(id),
  expires_at INTEGER NOT NULL,
  PRIMARY KEY(member_id,action,scope_id)
) STRICT;
CREATE TABLE login_session (
  digest TEXT PRIMARY KEY NOT NULL,
  member_id TEXT NOT NULL REFERENCES member(id),
  member_epoch INTEGER NOT NULL,
  workspace_epoch INTEGER NOT NULL,
  created_at INTEGER NOT NULL,
  last_seen INTEGER NOT NULL,
  expires_at INTEGER NOT NULL CHECK(expires_at>created_at),
  revoked_at INTEGER
) STRICT;
CREATE INDEX sessions_member ON login_session(member_id,revoked_at);
CREATE TABLE lead (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  contact_ref TEXT,
  assigned_to TEXT REFERENCES member(id),
  version INTEGER NOT NULL DEFAULT 1 CHECK(version>0),
  sample INTEGER NOT NULL DEFAULT 0 CHECK(sample IN (0,1)),
  created_at INTEGER NOT NULL
) STRICT;
CREATE INDEX lead_by_member ON lead(assigned_to,id);
CREATE TABLE invitation (
  id TEXT PRIMARY KEY NOT NULL,
  digest TEXT NOT NULL UNIQUE,
  role TEXT NOT NULL CHECK(role IN ('manager','sales','care','trainer')),
  created_by TEXT NOT NULL REFERENCES member(id),
  issuer_epoch INTEGER NOT NULL,
  -- Record the original authorization expiry when a manager issues the invitation.
  issuer_grant_until INTEGER,
  sample_lead_id TEXT REFERENCES lead(id),
  state TEXT NOT NULL DEFAULT 'pending' CHECK(state IN ('pending','used','revoked')),
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL CHECK(expires_at>created_at),
  used_by TEXT REFERENCES member(id),
  used_at INTEGER,
  CHECK((state='used' AND used_by IS NOT NULL AND used_at IS NOT NULL)
    OR (state<>'used' AND used_by IS NULL AND used_at IS NULL)),
  CHECK(issuer_grant_until IS NULL OR issuer_grant_until>created_at),
  CHECK(sample_lead_id IS NULL OR role IN ('sales','care'))
) STRICT;
-- Additional constraints enforced after permission, expiry and state checks in the transaction.
CREATE UNIQUE INDEX reserve_demo ON invitation(sample_lead_id)
  WHERE state='pending' AND sample_lead_id IS NOT NULL;
CREATE INDEX invitation_by_issuer ON invitation(created_by,state);
-- Single-use reset token, separate from invitations. No reset endpoint yet.
CREATE TABLE reset_code (
  digest TEXT PRIMARY KEY NOT NULL,
  member_id TEXT NOT NULL REFERENCES member(id),
  expires_at INTEGER NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('pending','used','revoked'))
) STRICT;
CREATE TABLE crm_inbox (
  connection_id TEXT NOT NULL,
  event_id TEXT NOT NULL,
  payload_digest TEXT NOT NULL,
  lead_id TEXT NOT NULL REFERENCES lead(id),
  received_at INTEGER NOT NULL,
  PRIMARY KEY(connection_id,event_id)
) STRICT;
CREATE TABLE opportunity (
  id TEXT PRIMARY KEY NOT NULL,
  lead_id TEXT NOT NULL REFERENCES lead(id),
  stage TEXT NOT NULL,
  created_at INTEGER NOT NULL
) STRICT;
CREATE INDEX opportunities_lead ON opportunity(lead_id,created_at);
CREATE TABLE audit (
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  actor_id TEXT,
  event_type TEXT NOT NULL,
  resource_id TEXT NOT NULL,
  request_id TEXT NOT NULL,
  outcome TEXT NOT NULL,
  created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE change_log (
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  event_id TEXT NOT NULL UNIQUE,
  event_type TEXT NOT NULL,
  resource_id TEXT NOT NULL,
  version INTEGER NOT NULL,
  created_at INTEGER NOT NULL
) STRICT;
-- One command key from one actor never creates a second record.
-- Store a result reference; never store the invite URL or clear-text secrets.
CREATE TABLE command_key (
  actor_id TEXT NOT NULL,
  operation TEXT NOT NULL,
  request_id TEXT NOT NULL,
  payload_digest TEXT NOT NULL,
  result_id TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY(actor_id,operation,request_id)
) STRICT;
PRAGMA user_version = 1;
COMMIT;
