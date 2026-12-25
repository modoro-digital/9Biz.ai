-- 9BIZ Local - M01 - Machine-local control.sqlite reference model
-- Only the admin service may open this DB. Never trust a SID declared by the client.
PRAGMA foreign_keys=ON;
PRAGMA busy_timeout=5000;
BEGIN IMMEDIATE;
CREATE TABLE host_bootstrap(
  singleton INTEGER PRIMARY KEY CHECK(singleton=1),
  designated_sid TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('initial','provisioning','owned')),
  first_workspace_id TEXT UNIQUE,
  CHECK ((state='initial' AND first_workspace_id IS NULL)
      OR (state<>'initial' AND first_workspace_id IS NOT NULL))
) STRICT;
CREATE TABLE registry(
  workspace_id TEXT PRIMARY KEY NOT NULL,
  actor_sid TEXT NOT NULL,
  request_id TEXT NOT NULL,
  -- Authentication tag keyed by the service over normalized input.
  -- The key lives in the OS keystore, not in this DB.
  input_tag TEXT NOT NULL,
  data_root_id TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('provisioning','ready','quarantine')),
  schema_version INTEGER NOT NULL CHECK(schema_version>0),
  created_at INTEGER NOT NULL,
  -- After ready, only the original provisioning result may be read by SID + request + tag.
  -- New privileged operations require Owner authentication and OS permission.
  UNIQUE(actor_sid,request_id)
) STRICT;
-- Verified domain name, normalized lowercase ASCII, no port or wildcard.
-- Load a route only when registry.state='ready' and workspace.id in main.sqlite match.
CREATE TABLE hostname(
  host TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
  workspace_id TEXT NOT NULL UNIQUE REFERENCES registry(workspace_id),
  verified_at INTEGER NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0 CHECK(enabled IN (0,1))
) STRICT;
PRAGMA user_version=1;
COMMIT;
