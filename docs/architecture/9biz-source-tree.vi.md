# Mô hình source tree 9BIZ.AI

> **Cập nhật 25/12/2026 — RD v1.1:** định hướng chính thức là **webapp-first, cài bằng một lệnh, setup trên web**; `apps/desktop` chỉ còn tùy chọn/legacy, không thuộc đường cài đặt mặc định. Xem cặp tài liệu RD: [9BIZ-RD.vi.md](../rd/9BIZ-RD.vi.md) và [9BIZ-RD.vi.pptx](../rd/9BIZ-RD.vi.pptx). Cây dưới đây mô tả mã nguồn hiện có; cây đích và các thư mục mới (`scripts/install`, `packaging`, queue tables, `sidecars/zalo`, `plugins/` worker) nằm trong RD §4.
>
> **Đính chính kênh Zalo (25/12/2026):** 9BIZ **không dùng Zalo OA**; kênh Zalo là **Zalo cá nhân** qua `zca-js` unofficial + **QR login**, chạy bằng sidecar Node đóng gói kèm qua IPC nội bộ (không webhook/OA token). Các mẫu `zalo-oa-v1`/`ZaloOaChannel` bên dưới đã được đổi tên thành `zalo-personal-v1`/`ZaloPersonalChannel`; thiết kế chi tiết ở [RD §5.6](../rd/9BIZ-RD.vi.md).

**Cây thư mục thực tế · mục đích từng tầng · cấu trúc mẫu để mở rộng**

Tệp này trả lời ba câu hỏi: mã nguồn đang tổ chức thế nào, mỗi thư mục dùng để làm gì, và khi thêm module/agent/plugin/kênh/MCP thì đặt file ở đâu. Mô tả hành vi chi tiết nằm ở [9biz-source-architecture.vi.md](9biz-source-architecture.vi.md).

---

## 1. Cây thư mục hiện có

Ký hiệu: `#` là mục đích ngắn; các thư mục `dist/`, `target/`, `node_modules/`, `.local/` là sản phẩm sinh ra, không đưa vào Git.

```text
9BizAi/
├─ Cargo.toml                         # Workspace Rust: 4 crate lõi + 3 app; forbid unsafe
├─ Cargo.lock                         # Khóa phiên bản Rust (--locked)
├─ rust-toolchain.toml                # stable, rustfmt + clippy, MSRV khai báo 1.90
├─ package.json                       # Script web/typecheck/test/build; React + Vite
├─ package-lock.json                  # Khóa phiên bản Node
├─ tsconfig.json                      # Typecheck chung web + desktop UI + test
├─ .editorconfig / .gitignore         # Quy ước soạn thảo / bỏ qua build, DB, secret
├─ README.md                          # Mô tả sản phẩm gốc và lộ trình
│
├─ crates/                            # LÕI DÙNG CHUNG (thư viện Rust)
│  ├─ domain/                         # LUẬT NGHIỆP VỤ THUẦN — không SQL/HTTP/IO
│  │  ├─ Cargo.toml                   # Chỉ serde + thiserror
│  │  └─ src/
│  │     ├─ lib.rs                    # Khai báo module, enum Fault (mã lỗi ổn định), valid_id
│  │     ├─ identity.rs               # M01: Role, Actor, Session, normalize_email, password policy
│  │     ├─ crm.rs                    # M02: Visibility, Lead, LeadPage, Change, Changes, Ingest
│  │     ├─ agent.rs                  # M03: SessionKey, AgentSpec, Binding, resolve route, Intent, Agent
│  │     ├─ care.rs                   # M04: Case, Owner, Reason, handoff/claim/decide/hand_back
│  │     ├─ tools.rs                  # M05: PluginSpec, authorize, Revisions, Draft, Delivery, Receipt
│  │     ├─ team.rs                   # M06: Room nội bộ, chặn người ngoài phòng
│  │     └─ knowledge.rs              # M07: Rule, History, publish/restore/quote chính sách giá
│  │
│  ├─ ports/                          # HỢP ĐỒNG BIÊN — chỉ phụ thuộc domain
│  │  ├─ Cargo.toml
│  │  └─ src/
│  │     ├─ lib.rs                    # Clock, Secrets, EventSink
│  │     ├─ store.rs                  # trait Store: phiên, lời mời, khóa, lead, changes, ingest
│  │     └─ integrations.rs           # trait Channel, Model, Tool (Tool trả future boxed)
│  │
│  ├─ usecases/                       # CA SỬ DỤNG — điều phối domain + ports, không hạ tầng
│  │  ├─ Cargo.toml                   # dev-dependency tokio để test async
│  │  └─ src/
│  │     ├─ lib.rs                    # Khai báo workspace + inbox
│  │     ├─ workspace.rs              # M01+M02: Login, Request, issue/revoke/lock, lead, changes, ingest
│  │     └─ inbox.rs                  # M03–M05: Inbox, InboxSetup, Outcome, Decision, Delivery flow
│  │
│  └─ adapters/                       # HIỆN THỰC HÓA HẠ TẦNG — không phụ thuộc usecases (trừ dev)
│     ├─ Cargo.toml                   # rusqlite, argon2, hmac, sha2, rmcp, tokio…
│     └─ src/
│        ├─ lib.rs                    # Khai báo module + timestamp(seconds) RFC 3339
│        ├─ security.rs               # Argon2id, LocalSecrets, HMAC, SHA-256, random_id, SystemClock
│        ├─ channels.rs               # FakeChannel: receive/online/send/reconcile + outbox
│        ├─ models.rs                 # FakeModel: câu tiếng Việt → Intent (Quote/Discount/AskHuman)
│        ├─ plugins.rs                # PluginRegistry nạp manifest include_str!, authorize
│        ├─ mcp.rs                    # CatalogMcp (rmcp stdio), CatalogTool, tool catalog_price
│        └─ sqlite/
│           ├─ mod.rs                 # WorkspaceDb, mở DB cố định, transaction, with_user, audit
│           ├─ identity.rs            # session/login/logout, grant, member lock + epoch
│           ├─ invitation.rs          # eligible(), issue/accept/revoke/preview trong giao dịch
│           ├─ crm.rs                 # vị từ VISIBLE, list/lead/changes, cursor HMAC, ingest
│           └─ demo.rs                # Fixture 2 workspace A/B (cùng L1 khác nội dung), create/open
│
├─ apps/                              # ỨNG DỤNG CHẠY ĐƯỢC
│  ├─ server/                         # 9bizd: HTTP + WSS + CLI
│  │  ├─ Cargo.toml
│  │  ├─ src/
│  │  │  ├─ main.rs                   # CLI: demo | serve | agent-demo | mcp-catalog
│  │  │  ├─ lib.rs                    # build_state(): route host → Workspace + sink
│  │  │  ├─ state.rs                  # AppState, HostState, Ctx extractor, Origin/cookie, RateLimiter
│  │  │  ├─ error.rs                  # Fault → HTTP status + {code, requestId}, no-store
│  │  │  ├─ http.rs                   # 12 route /v1, WSS /v1/events, middleware, tĩnh web
│  │  │  └─ agent_demo.rs             # Kịch bản ngày 7 in kết quả, không gọi mạng
│  │  └─ tests/
│  │     └─ api.rs                    # Tích hợp router/SQLite/Argon2 + WebSocket thật
│  │
│  ├─ web/                            # Giao diện nhân viên/Owner (React 19 + Vite)
│  │  ├─ index.html
│  │  └─ src/
│  │     ├─ main.tsx                  # Mount React, import styles
│  │     ├─ App.tsx                   # Khôi phục phiên, route /join, chọn màn hình
│  │     ├─ JoinScreen.tsx            # Xem trước lời mời + tạo tài khoản
│  │     ├─ LoginScreen.tsx           # Đăng nhập
│  │     ├─ Dashboard.tsx             # Lead, lời mời, khóa, kết nối WSS, catch-up
│  │     ├─ client.ts                 # Kiểu dữ liệu, Api fetch, parse lỗi, applyChangePage
│  │     └─ styles.css                # Giao diện responsive 320px+
│  │
│  ├─ desktop/                        # Vỏ máy tính + UI hướng dẫn
│  │  ├─ Cargo.toml                   # Có feature tauri tùy chọn (chưa dùng thực tế)
│  │  ├─ src/main.rs                  # Mở URL console http(s), --check
│  │  └─ ui/                          # Trang tĩnh Vite hướng dẫn mở máy chủ
│  │     ├─ index.html
│  │     └─ src/{main.tsx,App.tsx,styles.css}
│  │
│  └─ tunnel/                         # Kiểm cấu hình tunnel (chưa chạy cloudflared)
│     ├─ Cargo.toml
│     └─ src/main.rs                  # Chỉ nhận hostname DNS thường + loopback + tokenFile
│
├─ agents/                            # MANIFEST AGENT (dữ liệu, không phải mã)
│  ├─ sales.agent.json                # Sales: quote, follow-up; cần channel.send
│  └─ care.agent.json                 # CSKH: answer, handover; cần channel.send
│
├─ plugins/                           # MANIFEST PLUGIN (nạp cố định khi biên dịch)
│  ├─ fake-model.json                 # kind=model, capability model.infer
│  ├─ fake-channel.json               # kind=channel, capability channel.receive/send
│  └─ catalog-mcp.json                # kind=mcp, capability catalog.read
│
├─ migrations/                        # DDL SQLite — khớp byte với docs/sad/contracts/*.sql
│  ├─ control/0001_initial.sql        # host_bootstrap, registry, hostname
│  └─ workspace/0001_initial.sql      # workspace, member, session, lead, invitation, change_log…
│
├─ scripts/
│  └─ check-structure.mjs             # Guardrail: file bắt buộc, migration, crate boundary, manifest
│
├─ tests/
│  └─ web/client.test.ts              # Test Node + tsx cho client logic và header
│
└─ docs/
   ├─ architecture/                   # Tài liệu kiến trúc + sơ đồ + model SQL
   │  ├─ README.md                    # Mục lục tài liệu
   │  ├─ 9biz-source-tree.vi.md       # Tệp này
   │  ├─ 9biz-source-architecture.vi.md
   │  ├─ 9biz-architecture.vi.md
   │  ├─ check_invariants.py
   │  └─ 9biz-architecture.drawio
   └─ sad/                            # Đặc tả SAD Local, hợp đồng OpenAPI/SQL/schema, sprint
```

## 2. Mục đích từng nhóm thư mục

| Đường dẫn | Mục đích | Được phép | Không được / nguyên tắc |
|---|---|---|---|
| `crates/domain` | Giữ luật nghiệp vụ M01–M07 và mã lỗi ổn định; đổi hạ tầng không đổi luật | `serde`, `thiserror`, hàm thuần, test unit | SQL, HTTP, đọc file, gọi mạng, phụ thuộc adapter/usecase |
| `crates/ports` | Định nghĩa ranh giới I/O mà usecase cần | `domain`, trait, kiểu dữ liệu vào/ra | Hiện thực cụ thể, tham chiếu rusqlite/axum |
| `crates/usecases` | Điều phối một ca sử dụng: kiểm quyền, gọi port, trả kết quả có kiểu | `domain`, `ports`; dev: tokio để test async | SQL, HTTP, đọc file, gọi adapter trực tiếp |
| `crates/adapters` | Hiện thực `Store`, `Channel`, `Model`, `Tool`, `Secrets`, `Clock`; MCP; đăng ký plugin | Thư viện hạ tầng, `rusqlite`, `argon2`, `rmcp`, `tokio` | Phụ thuộc `usecases` trong `[dependencies]`; loader động; log bí mật |
| `apps/server` | Biên HTTP/WSS/CLI, host routing, cookie/CSRF/Origin, map JSON, phục vụ web | `axum`, `tower-http`, cả 4 crate lõi | Nhận `workspace_id`/đường dẫn DB từ request; mở endpoint giả ra Internet |
| `apps/web` | Giao diện người dùng; không giữ bí mật trong localStorage; dữ liệu luôn đọc lại qua API | React, Vite, gọi `/v1/*` cùng origin | Gọi DB trực tiếp, tin cờ quyền từ client, cache dữ liệu sau khi quyền đổi |
| `apps/desktop` | Vỏ máy tính mở console; UI giới thiệu | Mở URL http(s) hợp lệ | Tự tạo workspace, chứa token, giả lập service đã xong |
| `apps/tunnel` | Kiểm hợp đồng cấu hình tunnel (hostname, loopback, tokenFile) | Đọc/validate JSON cấu hình | In token, nhận hostname có wildcard/hoa, tự chạy tiến trình lạ |
| `agents/` | Manifest cấu hình agent có phiên bản | JSON đúng `AgentSpec`, không trường thừa | Mã thực thi, prompt chứa quyền, khóa bí mật |
| `plugins/` | Manifest plugin và capability | JSON đúng `PluginSpec` | Lệnh shell, URL tùy ý, trường bí mật, đường dẫn tệp cục bộ |
| `migrations/` | DDL khởi tạo DB cấp máy và từng workspace | SQL khớp từng byte với hợp đồng SAD | Sửa trực tiếp `0001` đã duyệt; trộn DB giữa các workspace |
| `scripts/` | Kiểm tra kiến trúc tự động trong CI | Node thuần, không phụ thuộc mạng | Bỏ qua lỗi để CI xanh giả |
| `tests/` | Test giao diện/logic client ngoài `src` | Node test + tsx | Gọi mạng thật, phụ thuộc thời gian thực |
| `docs/architecture` | Tài liệu kiến trúc, mô hình, sơ đồ, lịch sử quyết định | Markdown, draw.io, script Python độc lập | Trộn với tài liệu SAD gốc khi chưa cần |

## 3. Quy ước đặt tên

| Loại | Quy ước | Ví dụ |
|---|---|---|
| File Rust module | `snake_case.rs`, một module nghiệp vụ một file trong `domain` | `knowledge.rs`, `inbox.rs` |
| Crate | `ninebiz-<vai-trò>`, thư mục `crates/<vai-trò>` | `ninebiz-adapters` |
| App/binary | thư mục `apps/<tên>`, binary `9biz-<tên>` hoặc `9bizd` | `apps/server` → `9bizd` |
| Agent manifest | `<id>.agent.json`, `id` trùng `AgentSpec.id` | `sales.agent.json` |
| Plugin manifest | `<id>.json`, `id` trùng `PluginSpec.id` | `fake-channel.json` |
| Migration | `<version 4 chữ số>_<mô tả>.sql` trong đúng DB | `0001_initial.sql` |
| Kiểu Rust | `PascalCase`; hàm/biến `snake_case`; hằng `SCREAMING_SNAKE_CASE` | `PluginSpec`, `CAP_SEND` |
| Lỗi công khai | `Fault::*` sinh mã `UPPER_SNAKE_CASE`, không lộ chi tiết nội bộ | `VERSION_CONFLICT`, `CURSOR_RESET` |
| File web | Component `PascalCase.tsx`; logic thuần `camelCase.ts` | `Dashboard.tsx`, `client.ts` |
| Test | Rust: trong `#[cfg(test)] mod tests` hoặc `tests/*.rs`; web: `tests/web/*.test.ts` | `api.rs`, `client.test.ts` |

## 4. Cấu trúc mẫu khi mở rộng

Các cây dưới đây là **mẫu đề xuất**; phần chưa tồn tại được ghi rõ là "(mới)".

### 4.1 Thêm một module nghiệp vụ mới (ví dụ M08)

```text
crates/domain/src/
  billing.rs            (mới) kiểu dữ liệu + luật thuần + #[cfg(test)] mod tests
  lib.rs                thêm `pub mod billing;`

crates/ports/src/
  store.rs              (nếu cần lưu) thêm method vào trait Store
  billing.rs            (mới, nếu có port riêng) trait PaymentGateway

crates/usecases/src/
  billing.rs            (mới) use case: kiểm quyền → gọi domain → gọi port
  lib.rs                thêm `pub mod billing;`

crates/adapters/src/
  billing.rs            (mới) hiện thực port bằng hạ tầng cụ thể
  sqlite/billing.rs     (mới) SQL + transaction, chỉ dùng tham số

migrations/workspace/
  0002_billing.sql      (mới) DDL; không sửa 0001; cập nhật kiểm tra schema_version

apps/server/src/http.rs thêm route + DTO; nếu là mutation: Origin + CSRF + no-store
apps/server/tests/api.rs thêm ca tích hợp (thành công + sai quyền + sai workspace)
scripts/check-structure.mjs thêm file bắt buộc/kiểm luật mới (nếu cần)
```

Nguyên tắc: **domain không biết SQL/HTTP**; usecase không gọi adapter; adapter không gọi ngược usecase; route không chứa luật nghiệp vụ.

Mẫu `domain/billing.rs`:

```rust
//! M08. Luật thuần, không I/O.
use crate::{Fault, Result, valid_id};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoice { pub id: String, pub amount_vnd: u64, pub version: u64 }

impl Invoice {
    pub fn new(id: &str, amount_vnd: u64) -> Result<Self> {
        if !valid_id(id) || amount_vnd == 0 { return Err(Fault::ValidationFailed); }
        Ok(Self { id: id.into(), amount_vnd, version: 1 })
    }
}
```

Mẫu phương thức trait + SQLite (tham số hóa, không nối chuỗi SQL):

```rust
// ports/src/store.rs
fn invoice(&self, auth: &Auth<'_>, id: &str) -> Result<Invoice>;

// adapters/src/sqlite/billing.rs
pub(super) fn invoice(db: &Connection, actor: &Actor, id: &str, now: i64) -> Result<Invoice> {
    db.query_row(
        "SELECT i.id, i.amount_vnd, i.version FROM invoice i
         WHERE i.id = ?1 AND (/* điều kiện quyền dùng tham số */ ?2 = i.owner_id)",
        rusqlite::params![id, actor.id],
        |row| Ok(Invoice { id: row.get(0)?, amount_vnd: row.get(1)?, version: row.get(2)? }),
    ).optional().db()?.ok_or(Fault::NotFound)
}
```

### 4.2 Thêm agent mới

Thư mục đích: `agents/<id>.agent.json`.

```json
{
  "id": "marketing",
  "revision": 1,
  "title": "Marketing",
  "role": "marketing",
  "skills": ["content-plan", "publish"],
  "knowledge": ["brand:v1"],
  "model": "fake-model-v1",
  "tools": ["catalog.read"],
  "requiresApproval": ["channel.send.public_post"]
}
```

Các bước nối vào demo/hiện thực (khi có loader, thay bằng đọc manifest):

1. Thêm file JSON đúng khóa trong `AgentSpec` (`agents/`).
2. Tạo `Agent { spec, enabled: true, grants: BTreeSet, budget_units, policy_revision }` trong nơi cấu hình workspace/demo.
3. Thêm `Binding` định tuyến trong `routes` (`workspace, channel, connection, exact?, agent, revision`).
4. Chỉ cấp capability thật sự cần; quyền hiệu lực là giao của `enabled`, `spec.tools`, `grants`, `plugin.capabilities`.
5. Thêm test: trong hạn mức gửi được, thiếu quyền bị chặn, vượt hạn mức chờ duyệt, đổi revision làm draft cũ chết.

### 4.3 Thêm plugin mới

Thư mục đích: `plugins/<id>.json` + đăng ký trong `crates/adapters/src/plugins.rs`.

```json
{
  "id": "zalo-personal-v1",
  "kind": "channel",
  "revision": 1,
  "capabilities": ["channel.receive", "channel.send"]
}
```

1. Thêm file manifest (chỉ 4 khóa: `id`, `kind`, `revision`, `capabilities`; không trường thừa/bí mật).
2. Thêm `include_str!("../../../plugins/<id>.json")` vào mảng `BUILTIN` của `plugins.rs` nếu là plugin biên dịch sẵn.
3. Hiện thực adapter cùng capability (ví dụ `Channel` cho `zalo-personal-v1`, gọi sidecar zca-js qua IPC).
4. Cập nhật agent manifest/demo cấp capability tương ứng.
5. Thêm test `PluginRegistry::authorize` cho ca đủ quyền, thiếu grant, agent tắt, capability lạ.

### 4.4 Thêm kênh mới

Hiện tại chỉ có `crates/adapters/src/channels.rs` (`FakeChannel`). Khi có từ 2 kênh thật, tách thành thư mục:

```text
crates/adapters/src/channels/
  mod.rs              # pub mod fake; pub mod zalo_personal; (mới)
  fake.rs             # FakeChannel hiện tại chuyển vào
  zalo_personal.rs    # (mới) ZaloPersonalChannel — IPC sidecar zca-js (QR login/listener/send; không webhook)
sidecars/
  zalo/               # (mới) Node + zca-js đóng gói SEA/bundle; bridge QR login, listener, send
```

Khung adapter (mẫu, phần xác minh/IPC để trống có chủ đích):

```rust
use ninebiz_domain::{Result, Fault, agent::Inbound, tools::{Draft, Receipt}};
use ninebiz_ports::integrations::Channel;

pub struct ZaloPersonalChannel { connection: String /* + secret_ref: cookie/imei/userAgent trong SecretStore, không inline */ }

impl Channel for ZaloPersonalChannel {
    fn receive(&self, raw: &[u8]) -> Result<Inbound> {
        // 1. Event đã chuẩn hóa đến từ sidecar zca-js qua IPC local (không phải webhook HTTP).
        // 2. Suy ra workspace + connection từ binding phía máy chủ, không tin payload.
        // 3. Chuẩn hóa thành Inbound (msgId, uidFrom/idTo, lane direct|group); mã sự kiện dùng khử trùng ở Store::ingest.
        let _ = (raw, &self.connection);
        Err(Fault::Unavailable)
    }
    fn online(&self, target: &ninebiz_domain::agent::SessionKey) -> bool {
        target.connection == self.connection
    }
    fn send(&mut self, draft: &Draft) -> Result<Receipt> {
        // Gửi lệnh send qua IPC tới sidecar zca-js (text ≤ 2000 ký tự); cùng action_id khi retry; phân biệt Accepted/Failed/Unknown.
        let _ = draft;
        Err(Fault::Unavailable)
    }
    fn reconcile(&self, action_id: &str) -> Result<Receipt> {
        // Đối soát theo msgId trả về từ zca-js; chưa rõ thì giữ Unknown và chặn lane.
        let _ = action_id;
        Ok(Receipt::Unknown)
    }
}
```

Quy tắc kênh: không log payload/credentials; không cho tin nội bộ M06 đi ra khách; kênh có webhook chỉ trả 2xx sau khi lưu bền vững; **Zalo cá nhân** dùng sidecar zca-js listener → IPC → core ghi `inbound_message` + `work_job` rồi mới ack nội bộ sidecar; one web listener/tài khoản; không mở endpoint ingest giả trên Internet khi chưa xác minh.

### 4.5 Thêm MCP tool mới

Thêm method vào **đúng** `impl CatalogMcp` đang có `#[tool_router]` (không tạo impl thứ hai cùng router); nếu sau này nhiều nhóm tool, tách `mcp/mod.rs` (server) + `mcp/catalog.rs`. Mẫu thêm tool đọc dữ liệu:

```rust
#[derive(Debug, Deserialize, rmcp::schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StockRequest {
    /// Mã SKU trong catalog.
    pub sku: String,
}

#[derive(Debug, Serialize, rmcp::schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StockResult { pub sku: String, pub available: bool }

// Trong impl CatalogMcp:
#[tool(name = "catalog_stock", description = "Read catalog availability. Read-only.")]
pub async fn catalog_stock(
    &self,
    Parameters(request): Parameters<StockRequest>,
) -> std::result::Result<rmcp::Json<StockResult>, String> {
    if request.sku.is_empty() || request.sku.len() > 64 { return Err("invalid sku".into()); }
    Ok(rmcp::Json(StockResult { sku: request.sku, available: false }))
}
```

Quy tắc MCP: tool chỉ đọc/đề xuất, không tự đổi giá/chiết khấu/người nhận/gửi; stdout chỉ dành cho JSON-RPC; capability tương ứng nằm trong manifest plugin; model không cấp quyền.

### 4.6 Thêm migration mới

```text
migrations/workspace/
  0001_initial.sql      # giữ nguyên, khớp byte với docs/sad/contracts/workspace.sql
  0002_work_item.sql    # (mới) DDL tuần tự, có thể chạy lại kiểm tra sau khi áp dụng
```

1. Không sửa `0001_initial.sql`; nếu đổi hợp đồng SAD phải cập nhật cả `docs/sad/contracts/*.sql` và `check-structure`.
2. Viết DDL mới có ràng buộc `CHECK/UNIQUE/FK`; bật `PRAGMA foreign_keys=ON` mỗi kết nối (đã có trong `sqlite/mod.rs`).
3. Cập nhật kiểm tra `PRAGMA user_version` trong `adapters/src/sqlite/mod.rs` (hiện đang yêu cầu `=1`).
4. Thêm test nâng cấp DB và ca rollback/cạnh tranh nếu có ghi đồng thời.
5. Cập nhật tài liệu dữ liệu trong `9biz-source-architecture.vi.md`.

### 4.7 Thêm màn hình/tính năng web

Hiện web đang gọn trong `apps/web/src/*.tsx`. Khi mỗi màn hình lớn dần, tách theo tính năng:

```text
apps/web/src/
  main.tsx
  App.tsx                 # điều phối phiên + route
  client/
    http.ts               # Api, ApiError, parseError
    sync.ts               # applyChangePage, SyncCursor
  features/
    invites/
      InvitePanel.tsx
      inviteApi.ts        # (mới) gọi /v1/invites
    leads/
      LeadList.tsx
      LeadDetail.tsx
    members/
      LockPanel.tsx
  ui/                     # Button, Field, Badge dùng chung (mới)
  styles.css
```

Quy tắc: logic thuần (parse lỗi, gộp sự kiện, cursor, idempotency key) đặt ngoài component để test bằng Node/tsx; không lưu `csrf`/token vào `localStorage`; mọi thao tác đổi dữ liệu gửi `Origin` + `X-CSRF-Token`; sau `Change`/`sync.required` đọc lại `/v1/changes` rồi `/v1/leads` chứ không tin payload WSS.

### 4.8 Thêm test mới

| Muốn kiểm | Đặt ở đâu | Mẫu |
|---|---|---|
| Luật thuần (giá, quyền vai trò, route agent, chủ ca) | `crates/domain/src/<file>.rs` → `#[cfg(test)] mod tests` | tạo `Case`, gọi `handoff/claim/decide`, so `Fault` |
| Adapter (SQLite transaction, ký/HMAC, fake channel/model, plugin, MCP) | `crates/adapters/src/<file>.rs` tests hoặc `crates/adapters/tests/` | tạo DB tạm, hai kết nối, gọi `Store` |
| Use case async (inbox, duyệt, biên nhận) | `crates/usecases/src/<file>.rs` `#[tokio::test]` | dùng fake Channel/Model/Tool trong test |
| HTTP/WSS/tích hợp nhiều tầng | `apps/server/tests/*.rs` | `build_state` + `http::router` + `tower::ServiceExt::oneshot`; WSS dùng listener ephemeral |
| Logic client | `tests/web/*.test.ts` | `node --import tsx --test`, mock `fetch` bằng `setFetchForTests` |
| Kiến trúc/drift | `scripts/check-structure.mjs` | thêm vào `requiredFiles` hoặc luật mới |

### 4.9 Thêm tài liệu quyết định (ADR)

Khi có quyết định khó đảo ngược (ví dụ chọn PostgreSQL/D1, khóa tín hiệu WSS):

```text
docs/adr/                     # (mới, khi cần)
  0001-<ten-quyet-dinh>.vi.md # Bối cảnh → Phương án → Quyết định → Hệ quả
```

Trong tài liệu ghi mã bản chạy và bằng chứng kiểm thử; không ghi trạng thái “đã xong” khi chưa có kiểm chứng.

## 5. Luật phụ thuộc (không tạo vòng)

```text
        apps/server ──► usecases ──► ports ──► domain
             │                         ▲
             └──► adapters ────────────┘ (hiện thực trait)
apps/web ──► HTTP/WSS (không import Rust)
```

- `domain` không phụ thuộc crate nào trong workspace.
- `ports` chỉ → `domain`.
- `usecases` chỉ → `domain`, `ports`.
- `adapters` → `domain`, `ports` (không → `usecases`; dev-dependency chỉ để test).
- `apps/server` → cả bốn crate lõi.
- `scripts/check-structure.mjs` kiểm các luật trên, file bắt buộc, manifest schema và migration khớp hợp đồng SAD (`npm run check:structure`).

## 6. Tra nhanh: đặt file mới ở đâu?

| Cần làm gì | Đặt file ở đâu |
|---|---|
| Thêm một luật/kiểu nghiệp vụ thuần | `crates/domain/src/<module>.rs` |
| Thêm dữ liệu cần lưu/đọc từ hạ tầng | trait ở `crates/ports/src/`, hiện thực ở `crates/adapters/src/` |
| Thêm một ca sử dụng (kiểm quyền + gọi port) | `crates/usecases/src/<use-case>.rs` |
| Thêm endpoint hoặc WebSocket | `apps/server/src/http.rs` (+ DTO/route), test `apps/server/tests/` |
| Thêm bảng/cột DB | `migrations/<control|workspace>/000N_*.sql` + cập nhật mở DB/test |
| Thêm kênh khách hàng | `crates/adapters/src/channels.rs` hoặc `channels/<provider>.rs` |
| Thêm model nhận diện ý định | `crates/adapters/src/models.rs` |
| Thêm công cụ/MCP | `crates/adapters/src/mcp.rs` (+ manifest `plugins/`) |
| Thêm agent | `agents/<id>.agent.json` (+ cấu hình route/grant) |
| Thêm plugin/capability | `plugins/<id>.json` + `PluginRegistry::BUILTIN` + adapter |
| Thêm màn hình web | `apps/web/src/<Screen>.tsx`; lớn thì `features/<tên>/` |
| Thêm test client | `tests/web/<tên>.test.ts` |
| Thêm kiểm kiến trúc | `scripts/check-structure.mjs` |
| Thêm tài liệu/sơ đồ | `docs/architecture/` (cập nhật `README.md`) |

## 7. Liên kết

- [Mô tả mã nguồn đầy đủ](9biz-source-architecture.vi.md)
- [Cơ chế tích hợp: hooks, plugin, webhook, integration, MCP](9biz-integration.vi.md)
- [Phân tích thiết kế ban đầu](9biz-architecture.vi.md)
- [Mục lục tài liệu](README.md)
- [Hợp đồng SAD](../sad/contracts/README.md)
