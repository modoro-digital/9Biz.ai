# Cấu trúc mã nguồn 9BIZ.AI (bản đang dựng)

**Cập nhật 25/12/2026 · phạm vi: lõi Sprint 0 + lát cắt ngày 7 chạy cục bộ**

Tài liệu này mô tả **đúng những gì đang có trong mã nguồn** sau khi dựng khung từ SAD Local và phân tích Orca. Thiết kế gốc và lý do chọn mô hình nằm ở [9biz-architecture.vi.md](9biz-architecture.vi.md); hợp đồng kiểm thử ở [`docs/sad/contracts/`](../sad/contracts/README.md).

> **Trạng thái:** bản chạy cục bộ, dữ liệu giả, chưa dùng cho production. Kênh, model, MCP và luồng duyệt ngày 7 là **adapter giả + mô hình trong bộ nhớ**. Các mục "chưa có" ở §12 là phần còn thiếu có chủ đích, không được mô tả như đã xong.
>
> **Đính chính kênh Zalo (25/12/2026):** 9BIZ **không dùng Zalo OA**; kênh Zalo là **Zalo cá nhân** qua `zca-js` unofficial + **QR login**, dùng sidecar Node đóng gói kèm nối IPC nội bộ (không webhook/OA token). Định hướng webapp-first, queue bền vững và kênh Zalo cá nhân nằm trong [9BIZ-RD.vi.md](../rd/9BIZ-RD.vi.md); tài liệu này chỉ mô tả mã nguồn hiện có (chưa có sidecar/QR/queue).

---

## 1. Cây thư mục thực tế

```text
Cargo.toml                         workspace Rust: 4 crate lõi + 3 app
rust-toolchain.toml                stable, rustfmt/clippy, MSRV khai báo 1.90
package.json / tsconfig.json       web React + Vite, test Node + tsx
migrations/
  control/0001_initial.sql         DB cấp máy: host_bootstrap, registry, hostname
  workspace/0001_initial.sql       DB mỗi doanh nghiệp: member, lead, change_log...
agents/
  sales.agent.json                 manifest agent Sales (cấu hình, không phải mã)
  care.agent.json                  manifest agent CSKH
plugins/
  fake-model.json                  plugin model: capability model.infer
  fake-channel.json                plugin kênh: channel.receive, channel.send
  catalog-mcp.json                 plugin MCP: catalog.read

crates/
  domain/src/                      LUẬT NGHIỆP VỤ, không I/O, không SQL
    lib.rs                         Fault (mã lỗi ổn định), valid_id
    identity.rs                    M01: Role, Actor, Session, email/mật khẩu
    crm.rs                         M02: Visibility, Lead, Change, cursor types
    agent.rs                       M03: SessionKey, AgentSpec, Binding, route, Intent, budget
    care.rs                        M04: Case, Owner, Reason, handoff/claim/decide
    tools.rs                       M05: PluginSpec, Revisions, Draft, Delivery, Receipt
    team.rs                        M06: Room nội bộ, chặn người ngoài
    knowledge.rs                   M07: Rule, History, publish/restore/quote
  ports/src/                       HỢP ĐỒNG BIÊN, chỉ phụ thuộc domain
    lib.rs                         Clock, Secrets, EventSink
    store.rs                       trait Store: phiên, lời mời, khóa, lead, changes, ingest
    integrations.rs                trait Channel, Model, Tool
  usecases/src/                    CA SỬ DỤNG, không SQL/HTTP
    workspace.rs                   M01+M02: đăng nhập, lời mời, khóa, đọc lead, đọc bù
    inbox.rs                       M03–M05: nhận tin → ý định → báo giá → duyệt → gửi → biên nhận
  adapters/src/                    HIỆN THỰC HÓA HẠ TẦNG
    security.rs                    Argon2id, HMAC, SHA-256, RNG, SystemClock
    sqlite/mod.rs                  mở DB cố định, transaction, with_user, audit/change
    sqlite/identity.rs             phiên, epoch, khóa thành viên, ủy quyền
    sqlite/invitation.rs           phát/xem/nhận/thu hồi lời mời trong giao dịch
    sqlite/crm.rs                  vị từ VISIBLE dùng chung, phân trang, cursor, ingest
    sqlite/demo.rs                 fixture 2 workspace A/B, cùng mã L1 khác nội dung
    channels.rs                    FakeChannel (nhận/online/gửi/đối soát, idempotent)
    models.rs                      FakeModel (câu tiếng Việt → Intent có kiểu)
    plugins.rs                     PluginRegistry nạp manifest biên dịch sẵn
    mcp.rs                         CatalogMcp (rmcp stdio), công cụ catalog_price
apps/
  server/src/                      HTTP + WSS + CLI 9bizd
    main.rs                        demo | serve | agent-demo | mcp-catalog
    lib.rs                         build_state nối route host → Workspace
    state.rs                       HostState, AppState, Ctx, RateLimiter, NotifySink
    error.rs                       Fault → HTTP status + mã ổn định, no-store
    http.rs                        12 thao tác /v1, WSS /v1/events, phục vụ web
    agent_demo.rs                  kịch bản ngày 7 in kết quả, không gọi mạng
  web/                             React 19 + Vite cho Owner/nhân viên
    index.html, src/main.tsx
    src/App.tsx                    khôi phục phiên, route /join, chọn màn hình
    src/JoinScreen.tsx             xem trước + nhận lời mời
    src/LoginScreen.tsx            đăng nhập
    src/Dashboard.tsx              lead, lời mời, khóa thành viên, WSS sync
    src/client.ts                  fetch có kiểu, parse lỗi, gộp sự kiện theo cursor
    src/styles.css                 giao diện responsive 320px+
  desktop/                         vỏ máy tính + UI hướng dẫn
    src/main.rs                    mở URL console, chỉ nhận URL http(s) hợp lệ
    ui/src/*                       trang tĩnh giới thiệu cách mở máy chủ
  tunnel/                          kiểm cấu hình tunnel
    src/main.rs                    chỉ kiểm hostname/loopback, chưa chạy cloudflared

scripts/check-structure.mjs        kiểm ranh giới phụ thuộc, file, manifest, migration
tests/web/client.test.ts           test logic client: lỗi, cursor, dedupe, header
docs/architecture/                 tài liệu kiến trúc + sơ đồ + mô hình SQL Python
```

## 2. Sơ đồ component và luật phụ thuộc

```mermaid
flowchart TB
  subgraph Clients["Giao diện"]
    WEB["apps/web · React"]
    DESK["apps/desktop · vỏ UI"]
    MCPCLIENT["MCP client (Orca, ...)"]
  end
  subgraph App["apps/server · 9bizd"]
    HTTP["http.rs · 12 route /v1 + WSS /v1/events"]
    STATE["state.rs · host → workspace, Origin, rate, broadcast"]
    INBOX["usecases/inbox.rs · M03–M05"]
    WS["usecases/workspace.rs · M01+M02"]
  end
  subgraph Core["crates/*"]
    PORTS["ports · Store, Channel, Model, Tool, Secrets, Clock, EventSink"]
    DOMAIN["domain · M01…M07"]
  end
  subgraph Adapters["crates/adapters"]
    SQLITE["sqlite · migrations + transaction"]
    SEC["security · Argon2/HMAC/RNG"]
    FAKE["channels/models · adapter giả"]
    MCP["mcp.rs · CatalogMcp stdio"]
    PLUG["plugins.rs · manifest cố định"]
  end
  subgraph Data["Dữ liệu"]
    CTRL[("control.sqlite")]
    WSA[("workspaces/A/main.sqlite")]
    WSB[("workspaces/B/main.sqlite")]
  end
  WEB -->|HTTPS + cookie + CSRF| HTTP
  DESK -->|mở URL console| WEB
  HTTP --> STATE
  HTTP --> WS
  HTTP --> INBOX
  WS --> PORTS
  INBOX --> DOMAIN
  INBOX --> PORTS
  PORTS --> DOMAIN
  SQLITE -.hiện thực Store.-> PORTS
  FAKE -.hiện thực Channel/Model/Tool.-> PORTS
  SEC -.hiện thực Secrets/Clock.-> PORTS
  MCP -->|một chiều, chỉ đọc| PORTS
  PLUG --> DOMAIN
  SQLITE --> CTRL
  SQLITE --> WSA
  SQLITE --> WSB
  MCPCLIENT -->|JSON-RPC stdio| MCP
```

**Luật phụ thuộc** (được `scripts/check-structure.mjs` kiểm trong `npm run test:ci`):

| Tầng | Được phụ thuộc | Bị cấm |
|---|---|---|
| `crates/domain` | `serde`, `thiserror` | SQLite, axum, tokio, adapter, usecase |
| `crates/ports` | `crates/domain` | Hạ tầng cụ thể |
| `crates/usecases` | `domain`, `ports` (dev: tokio để test async) | SQLite, axum, adapter |
| `crates/adapters` | `domain`, `ports`, thư viện hạ tầng | `usecases` (chỉ dev-dependency được phép) |
| `apps/server` | cả 4 crate + axum/tokio/tower-http | — |

`Cargo.toml` bật `unsafe_code = "forbid"` cho toàn workspace. Không có dynamic library loader; plugin là dữ liệu đã biên dịch sẵn.

## 3. Các module nghiệp vụ M01–M07

| Module | Luật nằm ở | Hiện thực / lưu trữ | Trạng thái trong bản này |
|---|---|---|---|
| **M01 Workspace & quyền** | `domain/identity.rs` | `usecases/workspace.rs`, `adapters/sqlite/{identity,invitation}.rs`, `security.rs` | Có: 5 vai trò, phiên cookie, CSRF HMAC, ủy quyền mời/khóa có hạn, epoch, khóa thu hồi phiên, xem trước/nhận lời mời một lần, giao lead mẫu cùng giao dịch |
| **M02 CRM** | `domain/crm.rs` | `adapters/sqlite/crm.rs`, `sqlite/mod.rs` | Có: lead, phạm vi `Visibility` (toàn nhóm / được giao / được cấp), phân trang, `change_log`, cursor HMAC, ingest chống trùng |
| **M03 Agent, kênh, model** | `domain/agent.rs` | `adapters/{channels,models}.rs`, `usecases/inbox.rs` | Có với kênh/model giả; chưa có Zalo cá nhân (zca-js sidecar + QR)/Messenger/webhook thật, chưa lưu hội thoại vào SQLite |
| **M04 Chăm sóc & duyệt** | `domain/care.rs`, `domain/tools.rs` | `usecases/inbox.rs` (trong bộ nhớ) | Có state machine chủ ca + phiên bản + duyệt một lần + gửi/đối soát; chưa có bảng `work_item`/`approval` bền vững hay HTTP duyệt |
| **M05 Công cụ, plugin, MCP** | `domain/tools.rs` | `adapters/plugins.rs`, `adapters/mcp.rs`, `usecases/inbox.rs` | Có registry plugin, capability intersection, `Delivery`/biên nhận, MCP đọc giá; chưa có thực thi công cụ bên thứ ba |
| **M06 Team chat** | `domain/team.rs` | không có bảng/HTTP | Chỉ có luật thành viên phòng; không có đường nối sang kênh khách hàng |
| **M07 Tri thức & chính sách giá** | `domain/knowledge.rs` | `usecases/inbox.rs` (History trong bộ nhớ) | Có phiên bản chính sách, cửa sổ hiệu lực, không cộng dồn ưu đãi, khôi phục bản cũ; chưa lưu DB, chưa có đào tạo DM |

Ba vòng đời được tách trong mã: **chủ ca** (`Owner` trong `care.rs`), **duyệt** (`Decision` trong `inbox.rs`), **gửi** (`Delivery`/`Receipt` trong `tools.rs`). Chúng không dùng chung một cờ "đã xong".

## 4. Tổ chức Agent

### 4.1 Manifest và runtime

Agent là **cấu hình có phiên bản**, không phải mã thực thi. Hai file mẫu:

```json
{
  "id": "sales",
  "revision": 1,
  "title": "Sales",
  "role": "sales",
  "skills": ["quote", "follow-up"],
  "knowledge": ["policy:v1"],
  "model": "fake-model-v1",
  "tools": ["catalog.read", "channel.send"],
  "requiresApproval": ["channel.send.discount_over_limit"]
}
```

`AgentSpec` (`domain/agent.rs`) là phần khai báo. Khi cài vào workspace, `Agent` thêm trạng thái runtime: `enabled`, `grants`, `budget_units`, `policy_revision`. **Quyền hiệu lực = `enabled` ∩ `spec.tools` ∩ workspace `grants` ∩ capability của plugin đã cài ∩ không nằm trong `requiresApproval` tại bước gọi.** Prompt/model không cấp quyền.

`role` trong manifest agent ("sales") là nhãn công việc; không được dùng thay `identity::Role` của người dùng. Ví dụ: Sales agent không đọc được mọi lead; người dùng vai trò Sales chỉ đọc lead được giao.

### 4.2 Định tuyến hội thoại

`SessionKey { workspace, channel, connection, peerKind, peer, thread }` là khóa hội thoại ổn định. `agent::resolve(&routes, key)`:

1. Lọc binding đúng workspace + channel + connection.
2. Ưu tiên binding có `exact = (peerKind, peer, thread)`.
3. Nếu không có, dùng binding tài khoản (`exact = None`).
4. Nhiều binding cùng khớp → `CONFLICT` (từ chối đoán).
5. Không có → `NOT_FOUND`.

Đổi phiên bản binding, khóa tài khoản hay gỡ agent đều làm draft cũ không qua được kiểm `Revisions` ở bước gửi.

### 4.3 Vòng đời một tin đến (M03 → M04 → M05)

```mermaid
sequenceDiagram
  actor C as Khách
  participant CH as FakeChannel (M03)
  participant IN as Inbox (M03–M05)
  participant MO as FakeModel
  participant TO as CatalogTool/MCP
  participant CA as Case (M04)
  participant HU as Người duyệt
  C->>CH: JSON đã chuẩn hóa từ adapter kênh
  CH->>IN: Inbound (đã kiểm workspace/connection)
  IN->>IN: resolve route, seen.event, budget
  IN->>MO: infer(text) → Intent
  IN->>TO: unit_price(sku) (chỉ đọc)
  IN->>IN: History.quote() theo chính sách + thời gian
  alt Trong hạn mức
    IN->>IN: tạo draft + Revisions(owner, agent, binding, knowledge, policy)
    IN->>CH: Delivery.start → Sending (điểm cam kết)
    CH-->>IN: Receipt Accepted/Failed/Unknown
  else Vượt hạn mức & được phép xin duyệt
    IN->>CA: handoff(NeedsApproval), tăng revision
    IN-->>HU: NeedsApproval (actionId, caseRevision, nội dung bất biến)
    HU->>IN: decide(decisionId, expectedRevision, approve)
    IN->>CA: decide(), tạo draft mới nếu duyệt
    HU->>IN: send_approved(actionId)
    IN->>CH: kiểm lại quyền + revision → gửi
  end
```

Điểm quan trọng trong `usecases/inbox.rs`:

- **Ngân sách** trừ trước khi gọi model (`agent.reserve(1)`), không hoàn nếu model lỗi.
- **Giá** chỉ lấy từ `Tool` (catalog), không lấy từ văn bản model. `History::quote` xét `sku`, số lượng tối thiểu, cửa sổ thời gian, `peer`, không cộng dồn hai ưu đãi (→ `ConflictingPolicy`).
- **Vượt hạn mức**: khách xin % > mức chính sách cho phép → cần `channel.send.discount_over_limit` và chuyển `Waiting(NeedsApproval)`. Duyệt tạo draft với `owner` revision mới; từ chối không tạo draft.
- **Khóa kênh**: mỗi hội thoại chỉ một lệnh đang `Ready`/`Sending`/`Unknown`; tin mới trả `Blocked`, không tạo lệnh thứ hai.
- **Biên nhận**: `Accepted` mới ghi outbox; `Failed` và `Unknown` không ghi. `Unknown` giữ `active`, mọi gửi mới bị chặn đến khi `apply_receipt`/`reconcile`. Biên nhận cuối lần hai trả `CONFLICT`.
- **Chuyển người**: `takeover` (theo vai trò + được giao) xóa proposal chờ; `hand_back` tăng revision. Draft duyệt trước đó mang revision cũ nên trả `FORBIDDEN`/`VERSION_CONFLICT`, không thể gửi sau khi người khác tiếp quản.

### 4.4 Loại trừ nội bộ

`domain/team.rs` chỉ cho thành viên phòng đọc/ghi ghi chú; không có hàm chuyển `Room` thành `Draft` hay `SessionKey` kênh khách. `FakeChannel::receive` từ chối `peerKind = group` và sai connection/workspace. Vì vậy tin nội bộ M06 không có đường ra khách qua M03/M05.

## 5. Plugin

- Manifest: `plugins/*.json` → `PluginSpec { id, kind, revision, capabilities }`; `kind ∈ model | channel | mcp`.
- `PluginRegistry::builtin()` nạp 3 manifest bằng `include_str!` (không quét thư mục, không dlopen, không chạy lệnh shell, không trường bí mật/khóa).
- Cài đặt = manifest đã biết + cấp capability cho agent trong workspace. `PluginRegistry::authorize(agent, plugin_id, capability)` gọi `domain::tools::authorize` để kiểm giao của `enabled`, `spec.tools`, `grants`, `plugin.capabilities` và `requires_approval`.
- Thêm plugin mới trong lát cắt này: thêm file JSON + thêm vào mảng `BUILTIN` + cấp capability trong manifest agent/demo + test. SDK/Agent Store/nạp gói từ xa chưa có.
- Xem `plugins/` và `crates/adapters/src/plugins.rs`.

## 6. Kênh (Channel)

Hợp đồng `ports::integrations::Channel`:

```rust
fn receive(&self, raw: &[u8]) -> Result<Inbound>;
fn online(&self, target: &SessionKey) -> bool;
fn send(&mut self, draft: &Draft) -> Result<Receipt>;
fn reconcile(&self, action_id: &str) -> Result<Receipt>;
```

`FakeChannel` (`adapters/channels.rs`) nhận JSON:

```json
{"workspace":"A","channel":"fake","connection":"C1","peerKind":"person",
 "peer":"P1","thread":"T","event":"E1","text":"Báo giá GH-01 30 chiếc"}
```

- Từ chối sai workspace/connection/channel hoặc `group` bằng `NOT_FOUND` (không lộ route).
- Khử trùng theo `action_id`: gửi lại cùng `Draft.action` trả cùng biên nhận, không thêm outbox.
- Dấu thử `[unknown]` → `Receipt::Unknown`; `[fail]` → `Failed`; cả hai không vào outbox.
- `reconcile(action_id)` trả biên nhận đã lưu hoặc `Unknown`.
- Kênh thật (Zalo cá nhân zca-js, Messenger, chatbox website) chưa có. Khi thêm kênh **có webhook** phải: xác minh chữ ký/nhà cung cấp → suy ra workspace từ **binding connection** phía máy chủ (không tin `workspace` trong payload) → lưu inbound/khử trùng trước khi trả 2xx → chỉ trả lời sau commit → tách secret theo tài khoản. Riêng **Zalo cá nhân** không có webhook: sidecar `zca-js` giữ QR login + listener, đẩy event qua IPC nội bộ; core ghi `inbound_message` + `work_job` rồi mới ack nội bộ, credentials (`cookie`, `imei`, `userAgent`) chỉ nằm trong SecretStore (xem RD §5.6). `POST /workspaces` không mở trên HTTP; `POST /hooks/{provider}/{connection}` chưa mở trong server demo (không mở endpoint nạp lead giả ra Internet).

Luồng kiểm soát kênh nằm ở §4.3; khác biệt giữa `Unknown` và `Failed` nằm ở `Receipt`/`Delivery` (`domain/tools.rs`).

## 7. MCP

`crates/adapters/src/mcp.rs` dùng `rmcp 3.17` (server, macros, transport-io) và chạy stdio:

```powershell
cargo run --locked -q -p ninebiz-server -- mcp-catalog
```

- Server `CatalogMcp`, `ToolRouter` chỉ có một tool `catalog_price`.
- Input: `{"sku":"GH-01"}`. Output: `{"sku":"GH-01","unitVnd":400000,"currency":"VND"}` (số nguyên VND).
- `CatalogTool` hiện thực `ports::Tool`; có thể thay bằng adapter đọc bảng giá thật mà không đổi domain.
- MCP **chỉ đọc**; không có tool đổi giá, chiết khấu, người nhận, giao hàng. Quyền và chính sách vẫn do `Inbox` + `PluginRegistry` + `domain` quyết định trước khi gọi.
- Không ghi log ra stdout khi server chạy (stdout là transport JSON-RPC).
- Có thể khai báo trong MCP client (ví dụ Orca/Codex/Claude) với `command` trỏ tới binary đã build `target/debug/9bizd.exe` và đối số `mcp-catalog`; không truyền token hay workspace trong đối số vì tool không cấp quyền.

## 8. API HTTP, WebSocket và phân quyền

Server `apps/server/src/http.rs` công bố đúng 12 thao tác trên 11 đường dẫn `/v1` + WSS `/v1/events`:

| Nhóm | Đường dẫn | Quyền / ghi chú |
|---|---|---|
| Phiên | `POST /v1/sessions`, `GET/DELETE /v1/sessions/current` | Cookie `__Host-9biz` (Secure, HttpOnly, SameSite=Lax, Path=/, không Domain); trả `csrf` trong JSON, client giữ trong bộ nhớ |
| Lời mời | `POST /v1/invites`, `POST /v1/invites/preview`, `POST /v1/invites/accept`, `POST /v1/invites/{id}/revoke` | Phát cần session + CSRF + `Idempotency-Key` + `Origin`; preview/accept cần Origin, không cần session; lặp key trả 200 không kèm URL; dùng lại mã trả 410 |
| Thành viên | `POST /v1/members/{id}/lock`, `GET /v1/members/{id}` | Owner hoặc quản lý được ủy quyền đúng phạm vi; khóa tăng `auth_epoch`, thu hồi phiên, hủy mã chờ, xóa grant |
| CRM | `GET /v1/leads`, `GET /v1/leads/{id}` | Lọc `Visibility` trước khi phân trang; Sales/CSKH chỉ được giao; Trainer cần grant còn hạn |
| Đồng bộ | `GET /v1/changes`, `GET /v1/events` (WSS) | Cursor gắn workspace + member + role + auth/scope epoch + session + hạn grant; quá hạn/cũ trả 410 `CURSOR_RESET`, phiên mất hiệu lực trả 401 trước |

- **Host routing trước phiên**: `Host` (bỏ cổng, không tin `X-Forwarded-Host`) chọn workspace trong `AppState.hosts`; không có host → 404. Cookie của A mang sang host B tra DB B nên 401, không đọc chéo.
- **Origin**: bắt buộc với mọi mutation + preview/accept/login/WSS; chấp nhận same-origin theo `Host` hoặc danh sách `9BIZ_ALLOWED_ORIGINS`. Thiếu/sai trả 403 `ORIGIN_DENIED`.
- **CSRF**: `X-CSRF-Token` = HMAC của cookie phiên; thiếu/sai trả 403 `FORBIDDEN` sau khi đã xác thực.
- **Phản hồi**: JSON camelCase; mọi route `/v1` có `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, CSP `default-src 'none'`; lỗi chỉ có `{code, requestId}`, không lộ SQL/đường dẫn/nguồn.
- **Mã lỗi** (`domain::Fault`): `INVALID_REQUEST` 400, `VALIDATION_FAILED` 422, `SESSION_INVALID` 401, `FORBIDDEN`/`ORIGIN_DENIED` 403, `NOT_FOUND` 404, `LOGIN_REQUIRED`/`LEAD_CONFLICT`/`CONFLICT`/`VERSION_CONFLICT` 409, `INVITE_UNAVAILABLE`/`CURSOR_RESET` 410, `RATE_LIMITED` 429, `UNAVAILABLE` 503.
- **WSS**: nâng cấp sau khi kiểm Origin + cookie + phiên; gửi control frame `{"v":1,"type":"ready"}` (không chứa ID tài nguyên). Mỗi lần có thay đổi, server đọc lại `Store::changes` có lọc quyền theo cursor của từng kết nối rồi mới gửi `Change`; cursor/phiên hỏng gửi `{"v":1,"type":"sync.required"}`. Broadcast chỉ là tín hiệu, không phải nguồn dữ liệu.
- **Web client**: khi nhận `ready`/`Change`/`sync.required` hoặc nối lại, gọi `GET /v1/changes` đến `more=false`, gộp theo `eventId` (và bỏ bản lead cũ theo `version`), sau đó đọc lại snapshot `/v1/leads` được phép. Gặp 410 thì bỏ cursor cũ, tải snapshot mới; 401 quay về đăng nhập. `csrf` không lưu localStorage.

## 9. Dữ liệu, giao dịch và cursor

Hai DB SQLite không trộn dữ liệu khách:

- `control.sqlite`: `host_bootstrap` (một SID chỉ định), `registry` (workspace, actor_sid, request_id, input_tag, data_root_id, state, schema_version), `hostname` (host ASCII lowercase ↔ workspace, enabled).
- `mỗi-workspace/main.sqlite`: `workspace`, `member`, `permission_grant`, `login_session`, `lead`, `invitation`, `reset_code`, `crm_inbox`, `opportunity`, `audit`, `change_log`, `command_key`.
- `migrations/*/0001_initial.sql` **giống từng byte** với `docs/sad/contracts/{control,workspace}.sql`; `npm run check:structure` báo lỗi nếu lệch.
- Fixture demo (`sqlite/demo.rs`): Workspace A `localhost` tên "An Phú", Workspace B `127.0.0.1` "Bình Minh"; cả hai có mã `L1` nhưng tên/nội dung khác; mã tắt SQLite `PRAGMA foreign_keys=ON`, `busy_timeout`, `trusted_schema=OFF`, mở DB bằng đường dẫn cố định từ server, không nhận tên tệp từ HTTP.
- **Lời mời**: `BEGIN IMMEDIATE`; kiểm mã (digest), `state='pending'`, hạn, `auth_epoch` và ủy quyền gốc của người phát; email đã tồn tại → `LOGIN_REQUIRED` 409; tạo member → dùng mã (`used_by`) → giao `L1` (`assigned_to`, tăng version) → `change_log` `member.created` + `lead.changed` + audit. Mọi bước cùng commit/rollback; kiểm số dòng cập nhật.
- **Vị từ `VISIBLE`** trong `sqlite/crm.rs` dùng chung cho `lead()`, `list()` và `changes()`: `all` (Owner/Manager), `assigned` (Sales/Care theo `assigned_to`), `grant` (Trainer có `lead.read` trên đúng lead, người cấp còn active và grant chưa hết hạn).
- **Cursor** = `seq.tag`, `tag = HMAC(cursor_key, context:seq)`; context gồm workspace, member, role, `auth_epoch`, `scope_epoch`, digest cookie, hạn grant gần nhất. `cursor_key` sinh ngẫu nhiên mỗi lần mở DB (khởi động lại ⇒ 410, client đồng bộ lại). `list` và `changes` dùng chung snapshot đọc SQLite; hạn grant trả qua `scopeValidUntil` (RFC 3339 hoặc null).
- **Khóa/đổi quyền**: khóa member tăng `auth_epoch`, revoke session, hủy invitation chờ, xóa grant; mọi phiên cũ fail `SESSION_INVALID`. Cursor cũ của cùng phiên không còn khớp context (epoch đổi) ⇒ 410.

## 10. Chạy và kiểm thử

Yêu cầu: Rust 1.90 (theo `rust-toolchain.toml`, profile minimal), Node ≥ 22.11, npm. Trên Windows nếu PowerShell chặn `npm.ps1`, dùng `npm.cmd`.

```powershell
npm.cmd ci
npm.cmd run build:web
npm.cmd run test:ci                # typecheck + check-structure + test client
cargo test --workspace --locked    # domain, adapters, usecases, server
npm.cmd run dev                    # build web + tạo fixture + chạy 9bizd demo
```

`npm run dev` mặc định:

- Dữ liệu tổng hợp tại `.local/demo` (tạo một lần; lần sau dùng lại, không ghi đè).
- Đăng nhập Owner: `owner@example.invalid` / `9biz-local-demo-2026` (đổi bằng `9BIZ_DEMO_PASSWORD` hoặc `--password` khi **tạo lần đầu**; không có mật khẩu mặc định nào cho production).
- Workspace A: `http://localhost:8787/`; Workspace B: `http://127.0.0.1:8787/` (cùng cổng, phân biệt bằng `Host`).
- Web được `9bizd` phục vụ từ `apps/web/dist`; nếu chưa build, chạy `npm run build:web` hoặc đặt `9BIZ_WEB_DIR`.

Lệnh khác:

```powershell
cargo run --locked -p ninebiz-server -- agent-demo   # kịch bản ngày 7, in kết quả
cargo run --locked -p ninebiz-server -- mcp-catalog  # MCP stdio, chỉ đọc giá
cargo run --locked -p ninebiz-tunnel -- --check config.json
cargo run --locked -p ninebiz-desktop -- --check --url http://localhost:8787/
```

Biến môi trường chính: `9BIZ_DATA`, `9BIZ_BIND`, `9BIZ_DEMO_PASSWORD`, `9BIZ_ALLOWED_ORIGINS` (phân tách bằng dấu phẩy), `9BIZ_WEB_DIR`, `9BIZ_TUNNEL_CONFIG`, `9BIZ_SERVER_URL`.

### Ma trận kiểm thử hiện có

| Bộ | Số ca | Nội dung |
|---|---|---|
| `domain` unit | 8 | phân quyền 5 vai trò, email, chuẩn hóa, route agent (ưu tiên/ambiguous), chủ ca + draft cũ + duyệt một lần, biên nhận unknown, chính sách giá cửa sổ/không cộng dồn, phòng nội bộ |
| `adapters` unit | 9 | ký/HMAC bound session, lời mời, FakeChannel (sai workspace/group/retry/unknown), FakeModel, PluginRegistry (manifest, capability, field lạ), MCP chỉ đọc |
| `usecases` unit | 5 | báo giá trong hạn mức + trùng event, vượt hạn mức + duyệt + takeover/handback làm draft cũ chết, từ chối, `Unknown` chặn gửi đến khi có biên nhận, thiếu giá bàn giao |
| `server` unit + tích hợp API/WSS | 1 + 4 | rate limiter; 2 workspace cùng `L1` khác nội dung + cookie chéo 401; lời mời một lần + CSRF/Origin + preview/accept + giao `L1` + Sales chỉ thấy `L1` + khóa thu hồi phiên + epoch; cursor/changes + 410 + cursor khác phiên; WebSocket thật gửi `ready`, `member.created`, `lead.changed` đúng workspace B sau commit |
| `tunnel` unit | 1 | chỉ nhận hostname DNS thường chữ thường, không wildcard/`.invalid`; chỉ nhận đích loopback có cổng; từ chối token nội tuyến |
| `tests/web/client.test.ts` | 5 | lỗi có kiểu, dedupe/version/cursor, header CSRF/idempotency, `204` |
| `scripts/check-structure.mjs` | nhiều kiểm tĩnh | file bắt buộc, migration khớp hợp đồng SAD, luật phụ thuộc crate, manifest agent/plugin, `unsafe` bị cấm |

Chưa có test trình duyệt/4G thật, test tải, test hiệu năng, test migration PostgreSQL/D1 hay test xuyên kênh thật.

## 11. Kịch bản lỗi đã xử lý trong mã

| Tình huống | Hành vi |
|---|---|
| Hai trình duyệt cùng nhận mã I1 | `BEGIN IMMEDIATE` + `UPDATE ... WHERE state='pending'`; chỉ một giao dịch tạo member; giao dịch sau 410 |
| Cùng email nhận lời mời | Trả `LOGIN_REQUIRED` 409 sau khi mã hợp lệ; không đổi vai trò, không giao thêm lead; mã còn chờ cho người cấp hủy |
| Lead mẫu đã được giao / bị đổi | `LEAD_CONFLICT` 409; mã bị hủy + audit, không tạo member dở |
| Người cấp bị khóa/mất ủy quyền trước khi nhận | `eligible()` kiểm lại mọi lần preview/issue/accept → 410 hoặc không phát được; epoch đổi làm cursor cũ 410 |
| Gửi lại request phát lời mời cùng `Idempotency-Key` | 200 kèm cùng `id`/`expiresAt`, không trả lại token/URL; đổi body → 409 |
| Mất mạng/refresh khi đang xem lead | Snapshot + cursor lấy trong cùng transaction đọc; WSS báo `sync.required`/Change; client đọc `/changes` đến hết rồi mới cập nhật; 401 → đăng nhập lại, 410 → tải lại danh sách |
| Ghi đè quyết định khi người khác vừa tiếp quản | `Case.revision` tăng ở `handoff/claim/hand_back/decide`; draft mang revision cũ → `FORBIDDEN`/`VERSION_CONFLICT`; `decision_id` lặp cùng nội dung trả lại kết quả cũ, khác nội dung → 409 |
| Kênh không rõ đã gửi hay chưa | `Receipt::Unknown` giữ `active`, chặn tin tự động kế tiếp; chỉ `apply_receipt`/`reconcile` mới mở khóa; biên nhận cuối lặp lại trả `CONFLICT` |
| Hai ưu đãi cùng áp dụng | `History::quote` trả `ConflictingPolicy`; `Inbox` chuyển người, không tự cộng dồn/đoán thứ tự |
| Event trùng cùng nội dung | `crm_inbox` digest khớp → trả lại `lead_id` cũ; khác nội dung cùng khóa → `CONFLICT` |
| Webhook/lead giả gọi từ Internet | Không có route `/hooks` hay `POST /v1/ingest` trong server; ingest chỉ là method `Store::ingest` gọi nội bộ từ adapter đã xác minh |

## 12. Giới hạn đã biết (chưa làm)

- Chưa có kênh thật (Zalo cá nhân zca-js sidecar/QR login, Messenger), webhook, chatbox website, hay adapter model thật; `FakeChannel`/`FakeModel` chỉ để chạy thử. Chưa có sidecar `zca-js`, queue bền vững, web setup wizard hay installer một lệnh — đó là các hạng mục R-01…R-08 trong [RD](../rd/9BIZ-RD.vi.md).
- `usecases/inbox.rs` giữ hội thoại, quyết định và biên nhận **trong bộ nhớ**; chưa có migration/bảng cho work item, approval, delivery, outbox nền. Khởi động lại mất trạng thái ngày 7 (Sprint 0 SQLite vẫn bền).
- Chưa có HTTP cho luồng duyệt/chuyển ca; chỉ có API `usecases::inbox` và bản in `agent-demo`.
- `PluginRegistry` cố định manifest biên dịch sẵn; chưa có cài/gỡ plugin động, Agent Store, SDK đóng gói, chữ ký gói.
- MCP mới có một tool đọc giá trên catalog cố định; chưa có resource/prompt, OAuth, HTTP transport hay ghi dữ liệu.
- Chưa có `work_item`/`goal`/`mission`/báo cáo; M06/M07 mới có luật domain, chưa có bảng và giao diện.
- Rate limiter trong bộ nhớ theo host + subject, chưa lấy IP thật (khi đặt sau Tunnel cần đọc IP tin cậy ở biên); chưa có giới hạn tầng mạng/TLS. Server chưa tự kết thúc TLS; dùng sau reverse proxy/Tunnel.
- Chưa có xác minh email, quên/đặt lại mật khẩu (bảng `reset_code` có trong migration nhưng chưa có luồng), dọn nền session/invite/cursor quá hạn, hoặc dọn grant hết hạn chủ động (các truy vấn đã lọc theo `expires_at`).
- Chưa có PostgreSQL/D1; SQL hiện là SQLite. Cursor key sinh lại mỗi lần mở DB (đúng chủ đích an toàn, đổi lại là tải lại toàn bộ).
- `apps/tunnel` chỉ kiểm cấu hình; chưa chạy `cloudflared`, chưa có DPAPI/named pipe/Windows service. `apps/desktop` là vỏ mở trình duyệt + UI tĩnh; chưa có Tauri IPC/capabilities thật (dependency Tauri còn tùy chọn, chưa dùng).
- Chưa có test tải/đồng thời nhiều tiến trình ngoài các ca SQLite hiện có.

## 13. Mở rộng nhanh

- **Thêm thao tác API**: DTO + handler trong `apps/server/src/http.rs` (validate id, Origin/CSRF nếu mutation, gọi `usecases`), thêm vào `router()`, thêm test `apps/server/tests/api.rs`. Mọi phản hồi `/v1` tự có no-store nhờ middleware.
- **Thêm luật module**: khai báo kiểu/luật thuần trong `crates/domain/src/`, không đưa SQL/HTTP vào; thêm test unit trong cùng file; nếu cần I/O thêm trait ở `crates/ports`.
- **Thêm adapter**: hiện thực trait trong `crates/adapters` hoặc crate mới; nối vào `usecases`/`apps/server`, thêm vào `workspace.members` nếu là binary/crate mới. Cập nhật `scripts/check-structure.mjs` để giữ luật phụ thuộc.
- **Thêm agent/plugin**: thêm manifest JSON vào `agents/` hoặc `plugins/` (đúng khóa, không trường thừa), thêm vào `include_str!`/`BUILTIN`, cấp grant tường minh, bổ sung test quyền. Không đưa đường dẫn tùy ý, URL hay token vào manifest.
- **Thêm kênh thật**: tạo adapter hiện thực `Channel`; với kênh webhook xác minh nhà cung cấp trước khi gọi `receive`; với Zalo cá nhân dùng sidecar `zca-js` (QR login, listener, send qua IPC) và chỉ lưu credentials trong SecretStore; giữ `action_id` ổn định qua retry; không log token/payload; viết test biên nhận Unknown/Failed và kiểm tra quyền tại thời điểm gửi.

## 14. Liên kết

- Thiết kế và phân tích Orca: [9biz-architecture.vi.md](9biz-architecture.vi.md)
- Mô hình source tree, mục đích thư mục và mẫu mở rộng: [9biz-source-tree.vi.md](9biz-source-tree.vi.md)
- Cơ chế tích hợp (hooking, plugin, webhook, integration, MCP): [9biz-integration.vi.md](9biz-integration.vi.md)
- Đối chiếu GitHub OpenClaw & Orca: [9biz-openclaw-orca-analysis.vi.md](9biz-openclaw-orca-analysis.vi.md)
- Tài liệu RD (webapp-first, queue worker, SQLite/PostgreSQL, Zalo cá nhân zca-js): [9BIZ-RD.vi.md](../rd/9BIZ-RD.vi.md) · [9BIZ-RD.vi.pptx](../rd/9BIZ-RD.vi.pptx)
- SAD Local: [docs/sad/9BIZ-Local-SAD.vi.md](../sad/9BIZ-Local-SAD.vi.md)
- Hợp đồng OpenAPI/SQL/schema: [docs/sad/contracts/README.md](../sad/contracts/README.md)
- Mô hình kiểm SQL độc lập: [check_invariants.py](check_invariants.py)
