# Cơ chế tích hợp: Hooks · Plugin · Webhook · Integration · MCP

**Thiết kế đề xuất cho 9BIZ.AI · 25/12/2026 · đối chiếu với mã nguồn hiện có**

Tài liệu mô tả cách tích hợp hệ thống bên ngoài mà vẫn giữ các bất biến của SAD: quyền do server quyết định, ghi nghiệp vụ + lịch sử + outbox trong cùng giao dịch, không giữ DB transaction khi gọi mạng/LLM, không log bí mật, mọi gửi ra ngoài đều có idempotency/đối soát. Phần **hiện có** và **đề xuất** được tách rõ trong §8. Tệp này không thay đổi `migrations/*/0001_initial.sql` đã khóa với hợp đồng SAD.

> **Đính chính kênh Zalo (25/12/2026):** 9BIZ **không dùng Zalo OA**. Kênh Zalo là **Zalo cá nhân** qua thư viện unofficial `zca-js` + **đăng nhập QR**, chạy bằng **sidecar Node đóng gói kèm** nối với core qua IPC nội bộ; **không có webhook/OA token**. Vì vậy mọi ví dụ `zalo-oa`/`zalo_oa`/`/hooks/zalo` dưới đây chỉ còn là minh họa cho **cơ chế webhook chung** (Messenger, CRM, chatbox, thanh toán); thiết kế Zalo cá nhân xem [9BIZ-RD.vi.md §5.6](../rd/9BIZ-RD.vi.md) và cây đích `sidecars/zalo` trong RD §4.

---

## 1. Bốn khái niệm, một mô hình

| Khái niệm | Là gì | Chạy ở đâu | Ví dụ |
|---|---|---|---|
| **Hook** | Điểm móc vào vòng đời xử lý: trước hành động (policy) hoặc sau khi giao dịch đã commit (sự kiện) | Trong/server hoặc worker, theo cơ chế cố định của lõi | Chặn báo giá vượt hạn mức; sau khi tạo lead thì báo cho webhook/automation |
| **Plugin** | Gói năng lực có manifest, phiên bản, capability; cài vào workspace và được cấp quyền tường minh | Adapter biên dịch sẵn (hiện tại) · WASM/tiến trình riêng (tương lai) | `fake-channel-v1`, `catalog-mcp-v1`, `zalo-personal-v1` |
| **Webhook** | Kênh HTTP giữa hệ thống ngoài và 9BIZ: **inbound** nhận sự kiện có xác minh; **outbound** gửi sự kiện có chữ ký | HTTP ingress công khai (inbound) · worker gửi ra (outbound) | Messenger/CRM/chatbox gọi vào; 9BIZ gọi CRM khách khi có `lead.created` |
| **Integration** | Một kết nối đã cấu hình giữa plugin và hệ thống ngoài, gồm secret_ref, scopes, ánh xạ sự kiện/trường, cursor đồng bộ | Cấu hình trong workspace; thực thi qua adapter/worker | Một tài khoản Zalo cá nhân (QR zca-js); một trang Messenger; đồng bộ lead sang Google Sheets |

**Quan hệ:** Integration dùng Plugin để nói chuyện với dịch vụ ngoài; Webhook là một transport của Integration/Kênh (trừ Zalo cá nhân dùng sidecar zca-js qua IPC); Hook là điểm gọi vào Plugin/adapter hoặc phát sự kiện ra Webhook.

```mermaid
flowchart TB
  subgraph External["Hệ thống ngoài"]
    ZALO["Zalo cá nhân (unofficial)"]
    MSG["Messenger / CRM / chatbox"]
    SAAS["CRM, Sheets, Calendar"]
    HOOKCLIENT["Endpoint nhận webhook của khách"]
  end
  subgraph Edge["Biên HTTP / apps/server"]
    INB["POST /hooks/{provider}/{connection_ref}"]
    MGMT["/v1/plugins · /v1/connections · /v1/hooks · /v1/webhooks"]
    WSS["WSS /v1/events (chỉ cho UI)"]
  end
  subgraph Core["Lõi usecases + domain"]
    UC["Usecase (M01–M05)"]
    HOOKPRE["Pre-action policy hook"]
    TX["Giao dịch workspace: nghiệp vụ + audit + change_log + outbox"]
  end
  subgraph Adapt["Adapters & Worker"]
    ADAPTER["Channel / Model / Tool / MCP adapter"]
    VERIFY["WebhookVerifier + webhook_inbox"]
    WORKER["Outbox worker: lease, retry, DLQ, ký HMAC"]
    SIDECAR["Sidecar zca-js (Node đóng gói kèm)"]
    SECRET["SecretStore (ref only)"]
  end
  ZALO <-->|QR login · listener/send| SIDECAR
  SIDECAR <-->|IPC nội bộ| ADAPTER
  MSG -->|webhook có chữ ký| INB --> VERIFY --> TX
  SAAS -->|OAuth/token_ref| MGMT --> UC
  UC --> HOOKPRE --> TX
  TX -->|outbox sau commit| WORKER
  WORKER -->|HTTP có chữ ký| HOOKCLIENT
  WORKER -->|gọi adapter / hook plugin| ADAPTER
  ADAPTER -->|API nhà cung cấp| MSG
  ADAPTER --> SAAS
  ADAPTER -.->|chỉ đọc secret_ref| SECRET
  SIDECAR -.->|credentials qua core| SECRET
  UC --> WSS
```

### Nguyên tắc chung

1. **Mọi đường vào đều có ngữ cảnh workspace đã xác minh.** Webhook inbound suy ra workspace từ hostname hoặc `connection_ref` tra trong sổ đăng ký; không nhận `workspace_id` từ payload/query. API quản trị cần phiên nhân viên + Origin + CSRF.
2. **Quyền là giao của nhiều tập:** plugin được cài ∩ capability khai báo ∩ grant của workspace ∩ agent/kết nối được phép ∩ hạn grant. Hook/webhook không được miễn kiểm quyền.
3. **Sau commit mới phát sự kiện.** Ghi nghiệp vụ, audit, `change_log` và `outbox` trong một giao dịch; worker chỉ đọc outbox đã commit. Không giữ giao dịch DB khi gọi HTTP/LLM/MCP.
4. **At-least-once + idempotency.** Mọi bên nhận phải khử trùng theo `eventId`/khóa nghiệp vụ; gửi lại dùng cùng `action_id`/`event_id`; kết quả `Unknown` phải đối soát trước khi thử lại.
5. **Bí mật chỉ là tham chiếu.** DB chỉ lưu `secret_ref`; secret thật ở DPAPI/Keychain/Vault; không có trong manifest, log, URL, prompt hay payload webhook.

---

## 2. Hooking (điểm móc)

### 2.1 Chỉ mở các điểm móc có kiểu, không có “chạy mã tùy ý”

| Điểm móc | Thời điểm | Kiểu thực thi | Được làm | Không được làm |
|---|---|---|---|---|
| `policy.pre_action` | Trong usecase, trước khi commit hành động | Đồng bộ, timeout ngắn (≤ 20 ms), thứ tự `priority` rồi `id` | `Allow`, `Deny(code)`, `RequireApproval(code, scope)`; trả lý do đã lọc | Gọi mạng/LLM/DB, sửa giá/người nhận/workspace, ghi đè luật domain |
| `action.execute` | M05 gọi công cụ/adapter thực thi | Qua `Tool`/`Channel` port, async có timeout | Đọc catalog, gửi qua adapter, trả biên nhận | Tự cấp quyền, tự chọn người nhận/chiết khấu từ text model |
| `event.after_commit` | Sau khi transaction commit, worker đọc outbox | Async, at-least-once, có retry/DLQ | Gửi webhook, gọi hook quan sát, kích hoạt automation | Rollback giao dịch đã commit, gọi DB trong lúc giữ transaction khác, tự ghi đè bảng nghiệp vụ |
| `channel.verify/normalize` | Khi webhook/kênh nhận dữ liệu | Adapter đồng bộ trước khi lưu inbox | Xác minh chữ ký, chuẩn hóa `Inbound` | Tin `workspace`/`role` trong payload; trả 2xx trước khi lưu bền vững |
| `channel.send/reconcile` | M05 gửi/đối soát | Adapter, có `action_id` ổn định | Gửi, trả `Accepted/Failed/Unknown`, đối soát | Gửi lại mù khi `Unknown`; log token/nội dung khách |

**Luật vàng:** `policy.pre_action` là lớp bổ sung quanh luật đã có, **không thay thế** `domain::tools::authorize`, `History::quote`, `Case` revision hay kiểm tra quyền. Dù hook nói `Allow`, domain và store vẫn kiểm lại tại thời điểm ghi.

### 2.2 Pre-action hook

Đầu vào có kiểu, không chứa secret:

```rust
// Đề xuất: crates/domain/src/integration.rs (thuần, không I/O)
pub struct ActionContext<'a> {
    pub workspace_id: &'a str,
    pub actor_id: &'a str,
    pub action: &'a str,        // "channel.send", "quote.create", ...
    pub resource_id: &'a str,   // lead id, case id...
    pub revision: u64,
    pub params_digest: &'a str, // digest của nội dung đã chuẩn hóa, không phải PII thô
}

pub enum HookDecision {
    Allow,
    Deny(&'static str),                 // mã lý do ổn định
    RequireApproval(&'static str, u64), // lý do + hạn yêu cầu
}
```

- Chỉ handler **biên dịch sẵn/đáng tin** hoặc WASM cách ly mới được đăng ký pre-action hook; không nạp thư viện động.
- Lỗi/timeout với hành động nhạy cảm (gửi khách, đổi giá, cấp quyền) ⇒ **fail-closed**: từ chối bằng mã chung + audit đã lọc.
- Kết quả hook được ghi audit kèm `plugin_id`, `revision`, `hook_id`, `decision`; không ghi payload khách.
- Ví dụ hiện có trong domain (chưa phải hook động): `AgentSpec.requires_approval` + `Case::handoff(NeedsApproval)` + `History::quote` trả `ConflictingPolicy`.

### 2.3 After-commit hook và outbox

Khi usecase ghi thay đổi, trong **cùng transaction** workspace ghi thêm một dòng `outbox` (và `change_log` cho UI/WSS hiện có). Sự kiện có phong bì ổn định:

```json
{
  "v": 1,
  "eventId": "ev-7f3c...",
  "workspaceId": "A",
  "type": "lead.created",
  "occurredAt": "2026-12-25T08:00:00Z",
  "aggregateId": "L1",
  "revision": 1,
  "correlationId": "req-...",
  "causationId": null,
  "hookDepth": 0,
  "data": { "leadRef": "L1" }
}
```

- `data` mặc định chỉ chứa **tham chiếu**; payload chi tiết chỉ thêm khi subscription/hook được cấp scope đọc trường tương ứng.
- Loại sự kiện dùng chung tên với `Change` trong OpenAPI: `lead.created`, `lead.changed`, `member.created`, `access.changed`, và mở rộng `case.changed`, `delivery.changed`, `channel.changed`, `webhook.received`, `delivery.dead_letter`.
- **Worker** (`apps/jobs-worker` hoặc `9bizd worker`, xem §7.3):
  1. Nhận lease một dòng delivery đến hạn (`lease_until`, `next_attempt_at`).
  2. Kiểm lại cài đặt plugin/binding còn `enabled`, grant còn hạn, kết nối chưa revoke; nếu mất quyền ⇒ `superseded`, không gọi ra ngoài.
  3. Khử trùng theo `(workspace_id, hook_id/plugin_id, eventId)`; nếu đã xong thì bỏ qua.
  4. Gọi handler/webhook trong thời gian giới hạn (ví dụ 10 s), ghi `attempts`, HTTP status/rỗi đã lọc.
  5. Thành công ⇒ `delivered`; lỗi tạm thời ⇒ backoff + jitter; hết lượt ⇒ `dead_letter` + sự kiện vận hành.
- **Chống đệ quy:** hook kích hoạt usecase mới phải tạo sự kiện có `causationId=eventId` gốc, `hookDepth + 1`; giới hạn cứng (ví dụ 4) và không cho cùng cặp `(hook_id, event_type)` chạy lại trong chuỗi do chính nó tạo ra.
- **Thu hồi:** xóa/khóa plugin, tắt hook, thu hồi grant hoặc xóa kết nối phải chặn các delivery đang chờ ngay tại bước kiểm lại trước khi gửi; delivery đã gửi thành công không thể thu hồi.

### 2.4 Mẫu khai báo hook (đề xuất, dữ liệu)

```json
{
  "id": "hook-lead-to-crm",
  "pluginId": "webhook-outbound-v1",
  "eventType": "lead.created",
  "mode": "after_commit",
  "filter": { "sample": false },
  "priority": 100,
  "enabled": true,
  "capability": "hooks.subscribe"
}
```

Hook binding thuộc workspace, được tạo bởi Owner/Manager có quyền và ghi audit; không nằm trong manifest plugin để tránh plugin tự đăng ký khi chưa được duyệt. Filter chỉ được dùng các trường đã khai báo, không biểu thức mã tùy ý.

---

## 3. Plugin

### 3.1 Manifest và phân loại

Hiện tại `PluginSpec` (`crates/domain/src/tools.rs`) có `id, kind ∈ {model, channel, mcp}, revision, capabilities` và `PluginRegistry::builtin()` nạp 3 manifest `plugins/*.json` bằng `include_str!`. Đề xuất mở rộng `kind`:

| `kind` | Vai trò | Ví dụ capability |
|---|---|---|
| `model` | Sinh Intent/đề xuất; không cấp quyền | `model.infer` |
| `channel` | Nhận/gửi/đối soát kênh khách | `channel.receive`, `channel.send` |
| `mcp` | Công cụ qua MCP hoặc phơi MCP server | `catalog.read`, `mcp.tools.call` |
| `hook` | Xử lý policy/event hook trong nước | `hooks.subscribe`, `policy.pre_action` |
| `integration` | Đồng bộ/tiện ích hệ thống ngoài (OAuth, cursor) | `integration.sync`, `integration.webhook` |

Manifest vẫn **chỉ dữ liệu**: không shell, URL, đường dẫn tệp, token hay mã; mọi hành vi nằm ở adapter tương ứng hoặc sandbox đã duyệt.

### 3.2 Vòng đời plugin

```mermaid
stateDiagram-v2
  [*] --> Available: manifest hợp lệ + chữ ký/nguồn
  Available --> Installed: Owner duyệt cài + cấp capability
  Installed --> Configured: gắn connection / binding / model
  Configured --> Enabled: bật cho workspace/agent
  Enabled --> Paused: tạm dừng / lỗi kết nối
  Paused --> Enabled: khắc phục + kiểm lại quyền
  Installed --> Upgraded: revision mới xin thêm quyền
  Upgraded --> Installed: Owner duyệt lại phần quyền mới
  Enabled --> Revoked: thu hồi / gỡ / khóa
  Revoked --> [*]
```

| Bước | Việc xảy ra | Kiểm chứng |
|---|---|---|
| `Available` | Kiểm schema manifest, `id`/`revision`, capability hợp lệ, nguồn/chữ ký (giai đoạn Store) | Không có mã nào chạy trước bước cài |
| `Installed` | Ghi `plugin_installation` + `plugin_grant` (capability, scope, hạn), audit | Grant là tập con của capability; không tự động cấp toàn bộ |
| `Configured` | Tạo `connection`/`hook_binding`/gán model cho agent | Secret chỉ nhập ghi-một-lần vào kho bí mật, DB nhận `secret_ref` |
| `Enabled` | Plugin xuất hiện trong registry runtime của workspace | Mỗi lần gọi vẫn kiểm `enabled ∩ grants ∩ capabilities` |
| `Paused` | Dừng nhận/gửi mới; giữ lịch sử; hiển thị lý do | Không gửi mới; delivery đang chờ bị giữ/không nhận lease |
| `Revoked` | Thu hồi grant, hủy binding/subscription, ẩn tool; xóa token nếu có | Delivery chờ thành `superseded`; audit giữ lại |
| `Upgraded` | Revision mới khai báo capability mới ⇒ bắt buộc duyệt lại phần chênh | Không âm thầm nâng quyền khi nâng phiên bản |

### 3.3 Cấp quyền và mức tin cậy

- Công thức quyền hiệu lực hiện có: `agent.enabled && spec.tools.contains(cap) && grants.contains(cap) && plugin.capabilities.contains(cap) && !requires_approval.contains(cap)`.
- Plugin bên thứ ba **không chạy native trong tiến trình 9bizd**. Hai lựa chọn:
  1. **WASM component** (ưu tiên): host functions có kiểm soát (đọc capability, ghi log đã lọc, HTTP allowlist theo connection), giới hạn bộ nhớ/fuel/thời gian, không filesystem/mạng trực tiếp.
  2. **Tiến trình riêng/sidecar**: giao tiếp IPC có ACL, lease có hạn, không cầm credential DB; phù hợp công cụ nặng/bên thứ ba.
- Không `dlopen`/native addon, không `eval`, không shell từ manifest; stdout MCP/stdio là giao thức, không lẫn log.
- Gỡ plugin phải: ngừng phân phát, chặn gọi mới, chuyển delivery liên quan sang `superseded`, xóa secret_ref khỏi kho theo chính sách, giữ audit.

---

## 4. Webhook

### 4.1 Ba thứ dễ nhầm

| Cơ chế | Người nhận | Có payload? | Dùng cho |
|---|---|---|---|
| **WSS `/v1/events`** (hiện có) | Trình duyệt/ứng dụng nhân viên có cookie phiên | `Change` đã lọc quyền sau khi đọc lại `change_log` | Báo UI tải bù `/v1/changes`; **không phải webhook ra ngoài** |
| **Webhook inbound** (đề xuất) | 9BIZ nhận từ nhà cung cấp/dịch vụ ngoài | Payload nhà cung cấp đã xác minh chữ ký | Tin khách từ Messenger/chatbox/CRM; sự kiện thanh toán, form, CRM. **Zalo cá nhân không dùng webhook** (sidecar zca-js + IPC) |
| **Webhook outbound** (đề xuất) | Endpoint HTTPS của khách/hệ thống ngoài | Phong bì sự kiện có chữ ký HMAC | Automation, đồng bộ CRM, thông báo sự kiện |

### 4.2 Webhook inbound

**Đường dẫn đề xuất:** `POST /hooks/{provider}/{connection_ref}` (và `GET` cho bước challenge nếu nhà cung cấp yêu cầu, ví dụ Messenger). `connection_ref` là mã mờ ngẫu nhiên, không phải `workspace_id`, không chứa secret. **Zalo cá nhân không có webhook**: dùng sidecar zca-js listener → IPC nội bộ → `inbound_message` + `work_job` (xem [RD §5.6](../rd/9BIZ-RD.vi.md)).

```mermaid
sequenceDiagram
  participant P as Provider (Messenger/CRM/...)
  participant E as HTTP ingress /hooks
  participant R as Sổ route (hostname hoặc connection_ref)
  participant S as SecretStore
  participant D as Workspace DB
  participant W as Worker xử lý
  P->>E: POST /hooks/messenger/<connection_ref> + raw body + signature
  E->>R: tra connection_ref → workspace, provider, trạng thái
  R-->>E: workspace A, connection C1 (active)
  E->>S: lấy secret theo secret_ref của C1
  E->>E: xác minh chữ ký + timestamp + kích thước body
  E->>D: BEGIN IMMEDIATE; UPSERT webhook_inbox (connection, event_id)
  alt Trùng cùng digest
    D-->>E: đã nhận trước đó
    E-->>P: 200 (không xử lý lại)
  else Trùng khóa khác digest
    D-->>E: ghi quarantine + audit
    E-->>P: 409/202 theo chính sách, không ghi đè bản gốc
  else Mới
    D-->>E: received
    E-->>P: 200/202 SAU COMMIT
  end
  W->>D: lease webhook_inbox received
  W->>W: adapter normalize → Inbound / Ingest
  W->>D: gọi usecase idempotent; đánh dấu processed
  W-->>D: lỗi tạm thời → giữ received, backoff; hết lượt → failed/quarantine
```

Quy tắc bắt buộc:

- **Xác minh trước khi tin:** chữ ký HMAC/khóa công khai theo từng provider, so sánh hằng-thời-gian; timestamp lệch quá biên độ (ví dụ ±5 phút) từ chối; nonce/`event_id` chống replay; giới hạn body (ví dụ 1 MB) và content-type.
- **Chỉ trả 2xx sau khi lưu bền vững `webhook_inbox`.** Nếu DB bận/đầy ⇒ 503 để provider thử lại; không bao giờ xác nhận trước rồi xử lý sau trong bộ nhớ.
- **Khóa khử trùng:** `(connection_id, provider_event_id)`; nếu provider không có event id thì dùng digest canonical của payload sau khi xác minh + timestamp/cửa sổ; cùng khóa khác digest ⇒ cách ly và audit, giữ bản gốc.
- **Không tin payload:** `workspace`, `role`, `agent_id`, `user_id` nội bộ trong payload đều bị bỏ qua; adapter suy ra từ connection + định danh tài khoản/gửi đã ánh xạ. `FakeChannel::receive` hiện đã kiểm workspace/connection/group; `Store::ingest` đã khử trùng bằng `crm_inbox`.
- **Trả lời chung:** sai chữ ký/không rõ connection trả 401/404/403 gọn, không lộ workspace/tên provider tồn tại; rate limit theo `connection_ref` + IP do biên tin cậy cung cấp.
- **Xử lý nền:** worker chuẩn hóa thành `Inbound` (kênh) hoặc gọi ingest/CRM (lead, đơn, thanh toán) theo adapter; mọi bước dùng lại khóa khử trùng để an toàn khi chạy lại sau crash.
- **Lưu trữ:** payload thô chỉ giữ theo hạn cần thiết (ví dụ 14 ngày log kỹ thuật) và che/không log PII; nếu cần lưu lâu dùng tham chiếu tới object store có phân quyền, không nhét PII vào log vận hành.
- **Hiện trạng:** server demo **chưa mở** `/hooks/...` vì chưa có verifier/connection thật; `Store::ingest` chỉ dùng nội bộ. Mở route chỉ khi có verifier + inbox + test như trên.

### 4.3 Webhook outbound

Đăng ký qua API quản trị (Owner/Manager, session + CSRF): URL HTTPS, danh sách `event_types` được phép, secret_ref, trạng thái active/paused/revoked. Subscription có thể là kênh của một plugin (`integration.webhook`) hoặc hook after-commit.

**Phong bì gửi đi:**

```json
{
  "v": 1,
  "eventId": "ev-7f3c...",
  "workspaceId": "A",
  "type": "lead.created",
  "occurredAt": "2026-12-25T08:00:00Z",
  "revision": 1,
  "data": { "leadRef": "L1" }
}
```

**Header:**

```text
Content-Type: application/json
User-Agent: 9BIZ.AI-Webhook/1
X-9Biz-Event: lead.created
X-9Biz-Event-Id: ev-7f3c...
X-9Biz-Timestamp: 1798761600
X-9Biz-Signature: v1=<hex hmac-sha256(secret, timestamp + "." + rawBody)>
```

- Bên nhận phải kiểm chữ ký trên **raw body**, timestamp trong biên độ, và khử trùng `eventId`. Thứ tự gửi không được bảo đảm.
- **Gửi lại/backoff:** timeout kết nối/đọc (ví dụ 10 s); 2xx = `delivered`; 408/425/429/5xx = thử lại với exponential backoff + jitter (ví dụ 10 s → 1 m → 5 m → 30 m → 2 h → 6 h → 24 h, tôn trọng `Retry-After` có giới hạn); 3xx **không** tự follow; 4xx khác = `dead_letter` (lỗi cấu hình/chữ ký, không thử vô hạn).
- **Hàng đợi lỗi (DLQ)** tách khỏi retry tự động; Owner xem nguyên nhân đã lọc, được phép replay thủ công có audit (tạo event mới hay giữ eventId theo nghiệp vụ phải chốt; mặc định giữ `eventId` để bên nhận idempotent).
- **An toàn SSRF:** chỉ HTTPS (trừ allowlist localhost rõ ràng khi phát triển), chặn IP private/loopback/link-local/metadata và hostname nội bộ trừ khi cấu hình allowlist tường minh; phân giải DNS lại tại lúc gửi và khóa IP đích; cấm redirect; không đưa credential vào URL; giới hạn kích thước/độ sâu response.
- **Cô lập tài nguyên:** giới hạn đồng thời/rate theo workspace + subscription; một endpoint chậm không làm nghẽn workspace khác; delivery dùng lease để nhiều worker không gửi trùng; crash sau khi gửi ⇒ `delivering` quá hạn ⇒ đối soát/retry theo `eventId`, không gửi song song.
- **Thu hồi:** revoke subscription chuyển delivery chưa gửi sang `superseded`; delivery đã ra khỏi máy không thể thu hồi, audit ghi rõ.

### 4.4 Bảng mã lỗi inbound/outbound

| Tình huống | Hành vi |
|---|---|
| Sai chữ ký / timestamp cũ / thiếu header | Từ chối 401/403 gọn; rate limit; audit đã lọc |
| `connection_ref` lạ / connection paused/revoked | 404/403 gọn; không lộ workspace |
| Trùng cùng `event_id` + cùng digest | 200 idempotent, không tạo bản ghi mới |
| Trùng `event_id` + khác digest | Giữ bản gốc, quarantine + audit, trả 409/202 theo chính sách |
| DB không ghi được | 503 để provider retry; không trả 2xx |
| Crash sau khi lưu inbox, trước xử lý | Worker nhận lại `received`; usecase idempotent (`crm_inbox`) |
| Outbound nhận 429/5xx | Retry backoff + jitter; tôn trọng `Retry-After` trong trần |
| Outbound nhận 4xx (không phải 408/429) | Dead-letter + cảnh báo; không thử vô hạn |
| Endpoint trỏ IP nội bộ/metadata | Chặn trước khi mở kết nối; ghi audit lý do |
| Subscription bị thu hồi khi đang chờ | `superseded`; kiểm lại quyền trước khi gửi |

---

## 5. Integration và MCP

### 5.1 Integration (connector)

Một integration = `connection` + plugin adapter + scopes + secret_ref + ánh xạ + cursor:

- **Kết nối:** provider (zalo-personal, messenger-page, website-chatbox, google-sheets, caldav/calendar…), `label`, `secret_ref`, scopes, trạng thái `active|paused|revoked|error`, `route_epoch`.
- **OAuth/token:** uỷ quyền một lần bởi Owner; token lưu kho bí mật; chỉ server đổi token; tuyệt đối không trả token về client (chỉ cờ `connected`/hạn/scope). Refresh có khóa chống chạy song song; lỗi token ⇒ pause integration + báo Owner, không lặp vô hạn.
- **Ánh xạ dữ liệu:** bảng/mapping khai báo chứ không phải script; mọi ghi vào CRM/việc phải qua usecase/domain để giữ luật quyền, phiên bản, audit. Không map trực tiếp vào bảng nghiệp vụ từ adapter ngoài.
- **Cursor đồng bộ:** `integration_cursor(connection_id, stream, cursor, updated_at)`; đồng bộ theo lô có khóa/lease, chống chạy trùng; không dùng thời gian thiết bị ngoài làm thứ tự sự kiện.
- **Rate limit/circuit breaker:** theo nhà cung cấp + kết nối; 429/5xx mở mạch tạm thời; tách hàng đợi lỗi khỏi retry tự động; hiển thị trạng thái cho Owner.
- **Thu hồi:** revoke connection ⇒ chặn webhook mới, hủy delivery chờ, xóa/thu hồi token theo chính sách, giữ audit; event đã nhận trước đó không tự xóa khỏi lịch sử nghiệp vụ.

Ví dụ ánh xạ thực tế:

| Integration | Loại | Inbound | Outbound / tool | Lưu ý |
|---|---|---|---|---|
| Zalo cá nhân (zca-js) | channel + integration | **Không webhook/OA**: sidecar zca-js giữ listener `message`, đẩy event qua IPC local; ánh xạ `msgId` + `uidFrom`/group id ↔ connection/peer | Gửi qua `sendMessage` của zca-js; text ≤ 2000 ký tự; rate limit theo tài khoản | Unofficial, có rủi ro khóa/ban tài khoản; QR login; credentials (`cookie`, `imei`, `userAgent`) chỉ trong SecretStore; một web listener/tài khoản; Zalo không gửi lại tin khi offline |
| Facebook Messenger | channel + integration | Webhook Page (verify chữ ký, thử thách hub) | Send API theo Page | Tách Page/người gửi; không dùng phiên web nhân viên làm danh tính khách |
| Chatbox website | channel | Widget gửi event bằng mã website + phiên khách riêng | Trả lời trong widget | Không tái dùng cookie nhân viên; chỉ trả dữ liệu của chính khách |
| Google Sheets/CRM ngoài | integration sync | Poll/webhook thay đổi | Đẩy lead/ghi chú theo field mapping | Chống lặp theo `external_id` + cursor; xung đột dừng và báo, không ghi đè mù |
| Calendar/booking | mcp/tool | — | Đọc lịch, tạo lịch (cần duyệt) | Tool ghi cần `requiresApproval`; không tự xác nhận khi chưa có xác nhận nhà cung cấp |
| Thanh toán/đơn | webhook inbound | Xác minh chữ ký provider, lưu inbox, ingest đơn | Cập nhật CRM/order | Không bao giờ đánh dấu đã thanh toán từ lời LLM; chỉ từ sự kiện đã xác minh |
| Automation ra ngoài | hook + webhook outbound | — | Gọi endpoint khách khi `lead.created`… | Chữ ký HMAC, retry/DLQ, SSRF guard |

### 5.2 MCP hai chiều

**A. 9BIZ là MCP server (hiện có một phần):** `9bizd mcp-catalog` chạy stdio, phơi đúng một tool đọc giá `catalog_price`. Quy tắc giữ nguyên: read-only, không đổi giá/chiết khấu/người nhận/gửi, stdout chỉ JSON-RPC, capability `catalog.read` nằm trong manifest plugin. Mở rộng sau này (resource tri thức, tool khác) phải thêm capability + test quyền; không tự động biến mọi usecase thành MCP tool.

**B. 9BIZ tiêu thụ MCP server bên ngoài (đề xuất):**

- Một `connection` loại `mcp` trỏ tới server đã allowlist: stdio với lệnh cố định (không tham số từ request, không shell) hoặc Streamable HTTP HTTPS có `secret_ref`.
- Khi kết nối/đổi revision: quản lý MCP gọi `initialize`/`tools/list`, cache schema theo revision; chỉ import tool sau khi Owner duyệt capability tương ứng. Tool biến mất khi server ngắt/revoke.
- Mỗi lần gọi từ M05 đi qua `Tool` port: kiểm quyền workspace/agent, `requiresApproval` cho tool ghi, timeout + giới hạn kích thước output + giới hạn đồng thời; output MCP là **dữ liệu không đáng tin**, không được tự thực thi lệnh, không cấp thêm quyền.
- Ghi audit `tool`, `server_id`, `revision`, `args_digest`, trạng thái/kết quả đã lọc; không ghi secret.

### 5.3 Kho bí mật

```rust
// Đề xuất: crates/ports/src/lib.rs (hoặc module secrets)
pub trait SecretStore: Send + Sync {
    fn put(&self, name: &str, value: &str) -> Result<String>; // trả secret_ref
    fn get(&self, secret_ref: &str) -> Result<String>;        // chỉ adapter/worker gọi
    fn delete(&self, secret_ref: &str) -> Result<()>;         // xóa khi revoke
    fn rotate(&self, secret_ref: &str, value: &str) -> Result<String>;
}
```

- Adapter cài đặt: DPAPI (Windows service/dịch vụ riêng) hoặc OS keychain/Vault; bản dev dùng biến môi trường/kho tệp có ACL chỉ dịch vụ đọc, không commit.
- DB chỉ lưu `secret_ref` dạng mã mờ; log/audit/webhook payload/LLM prompt không bao giờ có secret; thông báo lỗi không echo giá trị.

---

## 6. Bảng dữ liệu đề xuất (chưa áp dụng)

> Không sửa `migrations/workspace/0001_initial.sql` hay `migrations/control/0001_initial.sql`. Khi hiện thực sẽ thêm `0002` và tăng kiểm tra `PRAGMA user_version` trong `adapters/src/sqlite/mod.rs`.

**Workspace DB (`migrations/workspace/0002_integration.sql` đề xuất):**

| Bảng | Cột chính | Mục đích |
|---|---|---|
| `plugin_installation` | `id, plugin_id, revision, kind, enabled, installed_by, installed_at` | Plugin đã cài trong workspace |
| `plugin_grant` | `installation_id, capability, scope_id, granted_by, expires_at` | Grant tường minh, có hạn, theo tài nguyên |
| `connection` | `id, provider, plugin_id, label, secret_ref, state, route_epoch, created_by, created_at` | Kết nối tích hợp/kênh; không chứa secret |
| `connection_scope` | `connection_id, capability` | Scope của kết nối (bot scope, webhook scope…) |
| `hook_binding` | `id, plugin_id, event_type, mode, filter_json, priority, enabled, created_by` | Binding pre-action/after-commit |
| `outbox` | `seq, event_id UNIQUE, event_type, aggregate_id, revision, payload_json, correlation_id, causation_id, available_at, created_at` | Sự kiện chờ phát — ghi cùng giao dịch nghiệp vụ |
| `outbox_delivery` | `event_id, subscriber, state, attempts, next_attempt_at, lease_until, last_status, updated_at` | Trạng thái từng đích (hook/webhook), lease chống gửi trùng |
| `webhook_inbox` | `id, connection_id, provider_event_id, payload_digest, raw_ref, state, received_at, processed_at` | Nhận webhook bền vững trước khi trả 2xx; khử trùng |
| `outbound_subscription` | `id, url, secret_ref, event_types_json, state, created_by, created_at` | Đăng ký webhook ra; URL/secret cấu hình bởi quyền quản trị |
| `integration_cursor` | `connection_id, stream, cursor, updated_at` | Vị trí đồng bộ có kiểm soát |

**Control DB (`migrations/control/0002_connection_route.sql` đề xuất, nếu dùng ingress dùng chung):**

- `connection_route(connection_ref PRIMARY KEY, workspace_id, provider, state)` để tra workspace trước khi mở DB workspace. `connection_ref` ngẫu nhiên, không chứa `workspace_id`/secret; chỉ tiến trình provisioning/quản trị ghi.
- Với mô hình hostname riêng từng workspace như SAD Local, có thể dùng host định tuyến trước rồi mới tra `connection` trong DB workspace; vẫn phải xác minh chữ ký trước khi xử lý.

**API quản trị đề xuất (chưa mở, cần cập nhật OpenAPI + test hợp đồng):**

| Nhóm | Đường dẫn (đề xuất) | Quyền |
|---|---|---|
| Plugin | `GET /v1/plugins`, `POST /v1/plugins/{id}/install`, `POST /v1/plugins/{id}/revoke` | Owner (hoặc quản lý được ủy quyền); cài/nâng revision xin quyền phải duyệt |
| Kết nối | `GET/POST /v1/connections`, `POST /v1/connections/{id}/test`, `/pause`, `/revoke` | Owner/Manager; secret nhập ghi-một-lần, response chỉ có trạng thái/scope đã che |
| Hook | `GET/POST /v1/hooks`, `PATCH/DELETE /v1/hooks/{id}` | Owner/Manager; capability `hooks.subscribe` |
| Webhook ra | `GET/POST /v1/webhooks/subscriptions`, `POST .../{id}/rotate-secret`, `POST .../{id}/replay` | Owner/Manager; audit replay |
| Webhook vào | `POST /hooks/{provider}/{connection_ref}` (+ `GET` thử thách) | Công khai qua xác minh provider; **không** dùng cookie/CSRF nhân viên; rate limit + body limit |

---

## 7. Cấu trúc mã đề xuất

### 7.1 Cây thư mục bổ sung (mới)

```text
crates/
  domain/src/
    integration.rs        (mới) HookSpec/Decision, ConnectionState, Subscription, EventEnvelope, chính sách retry (thuần)
  ports/src/
    secrets.rs            (mới) trait SecretStore
    integrations.rs       mở rộng: HookHandler, WebhookVerifier, WebhookSigner, IntegrationSync?
    store.rs              mở rộng: outbox, plugin_installation/grant, connection, webhook_inbox, cursor
  usecases/src/
    integration.rs        (mới) cài/thu hồi plugin, quản lý connection/subscription (kiểm quyền + audit)
    hooks.rs              (mới) chạy pre-action hook; ghi outbox sau commit
    webhooks.rs           (mới) verify → lưu inbox → enqueue; quản lý outbound
crates/adapters/src/
  secrets/{mod.rs,dpapi.rs,env.rs}      (mới) SecretStore theo môi trường
  hooks/mod.rs                          (mới) handler biên dịch sẵn (ví dụ chuyển lead sang outbox webhook)
  webhooks/{verify.rs,sign.rs,deliver.rs} (mới) HMAC, SSRF guard, retry
  connectors/{zalo_personal.rs,messenger.rs,website.rs,sheets.rs} (mới, khi làm thật)
  mcp/                                  tách server catalog và client MCP adapter (đề xuất)
sidecars/
  zalo/                                 (mới) Node + zca-js đóng gói SEA/bundle; bridge QR login, listener, send qua IPC
apps/
  server/src/http/hooks.rs              (mới) ingress công khai /hooks/... + body limit + rate
  server/src/http/channels.rs           (mới) API kết nối kênh: QR Zalo, trạng thái, logout
  server/src/http/integrations.rs       (mới) CRUD quản trị (session + CSRF + Origin)
  worker/src/main.rs                    (mới) worker lease outbox/webhook/inbox; hoặc `9bizd worker`
migrations/
  workspace/0002_integration.sql        (mới)
  control/0002_connection_route.sql     (mới, nếu cần ingress dùng chung)
plugins/
  webhook-outbound-v1.json              (mẫu tương lai, kind=hook/integration)
  zalo-personal-v1.json                 (mẫu tương lai, kind=channel)
hooks/                                  (mới, nếu tách binding mẫu khỏi DB)
```

### 7.2 Thứ tự triển khai & tiêu chí nghiệm thu

| Giai đoạn | Làm gì | Demo/bằng chứng phải có |
|---|---|---|
| **1 · Nền tảng** | `SecretStore`, `plugin_installation/grant`, `connection`, `outbox`/`outbox_delivery`, `hook_binding`; `policy.pre_action` + after-commit hook | Cài plugin cần grant; hook pre-action chặn được hành động vượt hạn mức; outbox ghi cùng transaction và worker nhận sau commit; thu hồi thì delivery chờ bị hủy |
| **2 · Webhook outbound** | Subscription CRUD, ký HMAC, worker retry/backoff/DLQ, SSRF guard, replay có audit | Endpoint thử trả 500 lần đầu rồi 200 → nhận đúng một event cuối; 4xx vào DLQ; chặn URL metadata/private; bên nhận xác minh chữ ký và khử trùng `eventId` |
| **3 · Webhook inbound** | Route `/hooks/{provider}/{connection_ref}`, verifier, `webhook_inbox`, worker chuẩn hóa → `Store::ingest`/Channel | Sai chữ ký 401; trùng cùng digest 200 không tạo lead mới; trùng khác digest bị cách ly; DB lỗi trả 503; crash sau inbox vẫn xử lý đúng một lần; payload chứa `workspace_id` giả bị bỏ qua |
| **4 · Kênh thật + OAuth** | Zalo cá nhân (zca-js sidecar + QR login), Messenger, website chatbox; session/refresh, rate limit, pause/revoke, đối soát `Unknown` | Hai workspace cùng nhận webhook/Zalo event không lẫn dữ liệu; tắt profile Zalo A không ảnh hưởng profile B; QR hết hạn/401 → pause + re-login; logout xóa credentials khỏi SecretStore; gửi `Unknown` phải đối soát trước khi retry |
| **5 · MCP ngoài + plugin sandbox** | Adapter tiêu thụ MCP server bên ngoài, WASM/out-of-process runner, ký gói Agent Store | Tool ngoài chỉ xuất hiện sau khi duyệt capability; tool ghi cần approval; server MCP treo bị timeout/circuit breaker; plugin gỡ thì tool ẩn và delivery chờ bị hủy |

Mỗi giai đoạn cần test: đúng quyền, sai quyền, sai workspace, trùng lặp, retry/backoff, revoke giữa lúc chờ, không log bí mật, không giữ transaction khi gọi ngoài.

---

## 8. Hiện trạng mã nguồn so với thiết kế

| Năng lực | Đang có trong repo | Còn phải xây (đề xuất §2–§7) |
|---|---|---|
| **Hooks** | Luật domain cố định: `tools::authorize`, `AgentSpec.requires_approval`, `Case` handoff/duyệt, `History::quote`; `change_log` + `EventSink.changed()` chỉ báo thức; WSS `/v1/events` phát `Change` đã lọc quyền | Hook engine có kiểu (`pre_action`, `after_commit`), bảng `hook_binding`, outbox bền vững, worker retry/DLQ, chống đệ quy, thu hồi delivery chờ |
| **Plugin** | `PluginSpec` (model/channel/mcp), 3 manifest `plugins/*.json`, `PluginRegistry::builtin()` + `authorize`; capability intersection trong `adapters/plugins.rs` | Bảng cài đặt/grant theo workspace, duyệt capability khi cài/nâng revision, vòng đời pause/revoke, sandbox WASM/tiến trình riêng, chữ ký gói/Agent Store |
| **Webhook inbound** | Chưa mở route `/hooks`; `Store::ingest` đã idempotent (`crm_inbox` + digest), `FakeChannel` kiểm binding workspace/connection/group | `WebhookVerifier`, bảng `webhook_inbox`, route công khai + challenge, worker chuẩn hóa, connection_ref/route, lưu thô có hạn, test replay/crash |
| **Webhook outbound** | Chưa có; chỉ WSS nội bộ cho UI (không phải webhook) | Subscription, phong bì + ký HMAC, worker lease/retry/backoff/DLQ, SSRF guard, replay có audit, API quản trị |
| **Integration/OAuth** | Chỉ adapter giả: `FakeChannel`, `FakeModel`, `CatalogTool`; chưa có `SecretStore`, OAuth, cursor đồng bộ, rate limit nhà cung cấp | `SecretStore` (DPAPI/Vault), bảng `connection`/`integration_cursor`, adapter connector thật, token refresh, circuit breaker, quản trị pause/revoke |
| **Zalo cá nhân (zca-js)** | Chưa có sidecar/QR login; chỉ `FakeChannel` | `sidecars/zalo` (pin `zca-js`, đóng gói SEA/bundle), adapter `zalo_personal` + IPC, `zalo_connect` usecase, QR hiển thị web qua SSE/WSS, credentials trong SecretStore, listener → inbox bền vững, rate limit + đối soát `Unknown`, cảnh báo rủi ro ban |
| **MCP** | 9BIZ **phơi** MCP server stdio `mcp-catalog` với một tool đọc `catalog_price`; plugin manifest `catalog-mcp.json`; test tool list/price | 9BIZ **tiêu thụ** MCP server ngoài qua `Tool` adapter, import/duyệt tool theo capability, approval cho tool ghi, timeout/giới hạn output, audit args_digest |
| **Bí mật** | Chưa có `SecretStore`; demo dùng mật khẩu fixture băm Argon2id; không có secret nhà cung cấp | `secret_ref` only, kho DPAPI/OS/Vault, rotate/delete khi revoke, cấm log/payload |

> Tóm lại: **phần lớn cơ chế tích hợp đang là thiết kế ở tài liệu này**, chưa phải mã chạy được. Các mảnh đã có là nền tảng tốt: plugin registry + capability intersection, `Store::ingest` idempotent, `Delivery`/`Receipt` với `Unknown`, `change_log` + WSS có lọc quyền, `FakeChannel` kiểm binding, MCP server đọc giá.

## 9. Liên kết

- [Cặp tài liệu RD: kiến trúc webapp-first, queue worker, SQLite/PostgreSQL, Zalo cá nhân zca-js](../rd/9BIZ-RD.vi.md) · [slide](../rd/9BIZ-RD.vi.pptx)
- [Mô hình source tree & mẫu mở rộng](9biz-source-tree.vi.md)
- [Mô tả mã nguồn hiện có](9biz-source-architecture.vi.md)
- [Phân tích thiết kế ban đầu](9biz-architecture.vi.md)
- [Đối chiếu OpenClaw & Orca — bổ sung thiết kế](9biz-openclaw-orca-analysis.vi.md)
- [Hợp đồng SAD](../sad/contracts/README.md)

## 10. Bổ sung sau khi đối chiếu OpenClaw & Orca

Chi tiết đầy đủ ở [9biz-openclaw-orca-analysis.vi.md](9biz-openclaw-orca-analysis.vi.md). Các điều chỉnh quan trọng so với bản thiết kế phía trên:

| Hạng mục | Bổ sung |
|---|---|
| Plugin manifest | Thêm `apiVersion`/`engines`, `execution` (quyền tối thiểu), `activation`, `consent fingerprint`, JSON Schema + CLI validate; nâng revision xin thêm quyền phải duyệt lại, bản cũ tiếp tục chạy đến khi duyệt; rollback + kill switch + content hash |
| Hook | Thêm `onError: pass|deny` cho từng hook (guard bảo mật đặt `deny`), `timeoutMs` (pre-action ≤20 ms fail-closed; worker hook ≤2 s), `observeOnly`, thứ tự `(priority, plugin_id)`; phân tách rõ 3 bề mặt: guard/policy hook, event hook chạy worker qua outbox, webhook HTTP công khai |
| Webhook | Envelope giới hạn 1 MiB/header 1024, content `json/form/text`, **scrub** cookie/auth/signature trước khi lưu/chuyển, cờ `truncated`; tách route quản trị `/v1/webhooks/*` khỏi route ingress/relay; trạng thái `live|paused`; rotate secret `stopNow`; idempotency lưu bền trong DB (không nhớ 5 phút trong RAM) |
| Topology Local | Thêm relay outbound: máy chủ động kết nối ra relay, không mở cổng vào máy (phù hợp SAD Tunnel/NAT); pairing code một lần, grant có hạn, thu hồi đóng phiên — bổ sung cạnh topology direct `/hooks` sau Tunnel |
| Channel | Core giữ shared draft/approval/delivery; adapter kênh chỉ xác minh, chuẩn hóa, resolve target, schema riêng và action cuối; không tự tạo tool gửi riêng |
| MCP | Inventory theo workspace/host, grant theo agent/connection, đăng nhập một lần và secret ở server; bật/tắt theo agent/workspace; relay outbound + pairing khi cần client ngoài |
| Cây mã | Khi hệ plugin lớn: tách `adapters/src/plugins/{manifest,registry,activation,consent,artifacts,workers}`, thêm `schemas/`, `examples/plugins/`, `crates/plugin-sdk`; chưa dựng ngay, làm theo lộ trình |
