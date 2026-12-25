-- 9BIZ Local • M01 • Mô hình control.sqlite riêng trên máy chủ
-- Chỉ dịch vụ quản trị được mở DB này. Không dùng SID do client khai báo.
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
  -- Dấu xác thực có khóa do dịch vụ tạo trên đầu vào đã chuẩn hóa.
  -- Khóa nằm trong kho hệ điều hành, không nằm ở DB này.
  input_tag TEXT NOT NULL,
  data_root_id TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('provisioning','ready','quarantine')),
  schema_version INTEGER NOT NULL CHECK(schema_version>0),
  created_at INTEGER NOT NULL,
  -- Sau ready chỉ cho phép đọc lại kết quả khởi tạo gốc theo SID + request + tag.
  -- Thao tác đặc quyền mới cần xác thực Owner và quyền hệ điều hành.
  UNIQUE(actor_sid,request_id)
) STRICT;
-- Tên miền đã xác minh, dạng ASCII chuẩn hóa chữ thường, không cổng hay wildcard.
-- Nạp route chỉ khi registry.state='ready' và workspace.id trong main.sqlite khớp.
CREATE TABLE hostname(
  host TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
  workspace_id TEXT NOT NULL UNIQUE REFERENCES registry(workspace_id),
  verified_at INTEGER NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0 CHECK(enabled IN (0,1))
) STRICT;
PRAGMA user_version=1;
COMMIT;
