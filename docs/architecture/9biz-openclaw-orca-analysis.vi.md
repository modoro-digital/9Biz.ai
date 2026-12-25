# Đối chiếu cấu trúc GitHub OpenClaw và Orca — bài học cho 9BIZ.AI

**Ngày khảo sát: 25/12/2026 · nhánh `main` · công cụ: GitHub REST API (git tree) + tài liệu trong repo**

| Repo | URL | Tree SHA tại lúc khảo sát | Quy mô trả về | Ghi chú |
|---|---|---|---|---|
| OpenClaw | `openclaw/openclaw` | `10f87ed7dccaa302fafb1527ca973e573ff1af94` | 67.317 entry · 64.699 blob · `extensions/` 14.005 file / **189 thư mục plugin** · 190 manifest `openclaw.plugin.json` | GitHub trả `truncated: true` (repo rất lớn) — số liệu là phần trả về, không phải toàn bộ repo |
| Orca | `stablyai/orca` | `1aca67dffac8f6099c1c1cf10548c8421decfac2` | 51.736 entry · 46.948 blob · `src/main` 18.316 file · `src/renderer` 14.697 · `src/shared` 5.503 · `mobile` 4.545 · `cloud` 507 | `truncated: false` |

Cả hai đều là **monorepo TypeScript** nhưng phục vụ hai loại sản phẩm khác nhau: OpenClaw là **agent/gateway tự vận hành** với rất nhiều kênh và provider AI; Orca là **ứng dụng desktop/mobile/cloud điều khiển đội bot** (Electron + cloud relay). 9BIZ.AI là **modular monolith Rust đa doanh nghiệp** (mỗi Workspace một DB), nên chỉ nên chọn lọc cơ chế, không sao chép nguyên khối.

---

## 1. Ảnh chụp cấu trúc hai repo

### 1.1 OpenClaw — cây thư mục chính

```text
openclaw/
├─ src/                          32.059 file
│  ├─ gateway/                   6.197   HTTP/WS gateway, server-methods, hooks ingress
│  ├─ agents/                    5.937   agent runtime, harness, tool policy, prompt
│  ├─ infra/                     3.603   hạ tầng, outbound delivery hooks
│  ├─ config/                    2.108   schema/config (zod), hooks, plugins
│  ├─ plugins/                   1.808   registry, discovery, activation, capability, reload, compat
│  ├─ commands/ · cli/           1.642 + 1.472
│  ├─ plugin-sdk/                820     API cho plugin tác giả (typed hooks, channel/provider contracts)
│  ├─ auto-reply/                1.186   pipeline trả lời, message hooks
│  ├─ state/ · sessions/ · skills/ · secrets/ · cron/ · channels/
│  └─ hooks/                             internal hooks (HOOK.md) + lifecycle + discovery
├─ extensions/                   14.005 file · 189 thư mục plugin
│  ├─ discord/ telegram/ slack/ whatsapp/ matrix/ feishu/ msteams/ zalo/ zalouser/ imessage/ ...
│  ├─ openai/ anthropic/ google/ xai/ ollama/ openrouter/ ... (provider AI)
│  ├─ mcp-relay/ policy/ memory-core/ knowledge/ workboard/ browser/ codex/ ...
├─ packages/                     1.665   gateway-protocol, agent-core, ai, net-policy...
├─ apps/                         4.303   ios, android, macos, shared
├─ ui/                           2.799   Control UI
├─ crates/                       76      Rust: gateway-client, iroh, node-host
├─ skills/ · docs/ · test/ · qa/ · scripts/ · security/ · patches/
```

**Nhận xét:** OpenClaw tách **core (`src/`)** khỏi **plugin đóng gói (`extensions/<id>/`)** rất rõ. Mỗi kênh/provider là một package riêng có `package.json`, `openclaw.plugin.json`, entry `index.ts`, có thể có `api.ts`/`runtime-api.ts`/`contract-api.ts`/`src/`. Có hơn 230 file test cho plugin/contract và bộ `qa/scenarios` chạy kịch bản thật.

### 1.2 Orca — cây thư mục chính

```text
orca/
├─ src/
│  ├─ main/                      18.316  Electron main process
│  │  ├─ plugins/                273 file: workers, catalog, panels, installation,
│  │  │                                  contributions, activation, consent, artifacts,
│  │  │                                  hooks, events, commands, runtime, storage...
│  │  ├─ rpc/ orchestration/ terminal/ agent-session-*/ workspaces/ worktrees/ providers/ ...
│  ├─ renderer/                  14.697  giao diện
│  ├─ shared/                    5.503   plugin manifest/declarative/approval/artifacts...
│  ├─ cli/                       750     `orca plugins ...`, authoring templates, dev-watch
│  └─ preload/                   288
├─ resources/plugins/            37      plugin bundled + types (`orca-host.d.ts`, `orca-frame.d.ts`)
├─ examples/plugins/             7 plugin mẫu: hello-orca, hello-tsx, hello-components, hello-worker-panel...
├─ docs/schemas/plugins/         2       JSON Schema: orca-plugin.v2, orca-catalog.v2
├─ mobile/                       4.545   app mobile (React Native/Expo), connectors/webhooks UI
├─ cloud/                        507     Cloudflare Workers/packages: connector-wake, connector-contract, push...
├─ native/                       166     sidecar, terminal host, windows-agent-hook, computer-use-macos...
├─ config/                       1.032   build plugins, plugin-authoring scripts, runtime verification, oxlint...
├─ tests/                        396     e2e, layout, plugin tests
└─ docs/ · skills/ · .mcp.json
```

**Nhận xét:** Orca tách theo **tiến trình/khía cạnh** (`main`/`renderer`/`shared`/`cloud`/`mobile`/`native`), còn hệ plugin được chia thành các miền nhỏ trong `src/main/plugins/*` (khoảng 25 thư mục con) và `src/shared/plugins/*`. Có JSON Schema công khai trong `docs/schemas/plugins/`, CLI tạo/kiểm plugin (`src/cli/plugins/authoring`), và ví dụ chạy được trong `examples/plugins/`.

---

## 2. Phân tích OpenClaw

### 2.1 Plugin: manifest-first, registry trung tâm, capability rõ ràng

Từ `docs/plugins/architecture.md` và `docs/plugins/architecture-internals/load-pipeline.md`:

1. **Discovery** tìm plugin theo path cấu hình, workspace, global root, bundled.
2. **Manifest-first:** đọc `openclaw.plugin.json` / bundle manifest trước khi chạy mã. Manifest dùng để nhận diện, biết channel/skill/config schema, validate config, hiển thị UI, tính `activation` và `setup`.
3. **Safety gate trước khi load:** chặn entry thoát khỏi plugin root, thư mục world-writable, owner path không khớp uid (trừ bundled); kiểm tra `plugins.enabled/allow/deny/entries/slots`.
4. **Runtime:** native plugin load **in-process**, gọi `register(api)` đồng bộ, đăng ký vào **central registry** (`src/plugins/registry-types.ts`) các capability: provider AI, speech, embedding, channel/messaging, tools, hooks, gateway routes, CLI, background services...
5. **Surface đọc registry** thay vì import trực tiếp module plugin. Core sở hữu contract + policy + fallback; plugin vendor sở hữu API nhà cung cấp; channel/feature plugin tiêu thụ capability chung.

Điểm đáng học:

| Cơ chế OpenClaw | Ý nghĩa |
|---|---|
| **Activation planning** (`activation.*`, `providers`, `channels`, `commandAliases`, `contracts.tools`, hooks) | Chỉ load plugin cần cho lệnh/channel/provider/agent harness đang dùng; giảm thời gian khởi động và bề mặt lỗi |
| **Plugin shape** (`plain-capability`, `hybrid-capability`, `hook-only`, `non-capability`) | Phân loại plugin theo thứ nó đăng ký; cảnh báo `hook-only` cho plugin mới, khuyến khích capability tường minh |
| **Channel plugin + shared message tool** | Core giữ một tool `message` dùng chung, session/thread bookkeeping và dispatch; plugin kênh chỉ sở hữu `describeMessageTool`, schema riêng, target resolution, action cuối. Ngăn mỗi kênh tự tạo tool gửi riêng gây lệch policy |
| **Registry snapshot + reload có drain** | Sửa/ cài plugin cần `install/update/reload/restart`; reload chờ việc đang chạy (tối đa 20s, `--wait` 10 phút), nếu bản mới lỗi khởi động thì khôi phục bản cũ; plugin lỗi bị cô lập, plugin lành vẫn chạy |
| **Không có hot-poll file** | Gateway đọc inventory một lần; thay đổi file phải reload rõ ràng — tránh trạng thái nửa vời |
| **Capture source cho plugin ngoài** | Plugin ngoài chạy từ bản sao source đã chụp, không đọc trực tiếp cây đang sửa dở; có cleanup; hạn chế 512 MiB trống khi capture |

**Điểm yếu/bất lợi cho 9BIZ:** plugin native **chạy cùng tiến trình Gateway** và tài liệu tự nhận *không phải sandbox*; hệ sinh thái 189 extension kéo theo chi phí build/test/version rất lớn; nhiều lớp tương thích (`compat/`, legacy hook) để giữ plugin cũ.

### 2.2 Hooks: ba hệ thống tách biệt

OpenClaw phân biệt rõ ba thứ thường bị gộp:

| Hệ thống | Cách làm | Kiểm soát | Hạn chế tự công bố |
|---|---|---|---|
| **Typed plugin hooks** | `api.on("before_tool_call", handler)` trong plugin native, chạy trước/sau agent, tool, message, session, lifecycle | Cần plugin enabled + quyền riêng: `contracts.conversationAccess`, `hooks.allowConversationAccess`, `allowPromptModification`, `allowModelRequest`; hook catalog có kiểu | Chạy trong tiến trình Gateway, không sandbox; một số hook (incognito) bị lược dữ liệu |
| **Internal hooks** | `HOOK.md` + handler TS/JS theo sự kiện `command:new`, `session:*`, `gateway:*` | Cấu hình `hooks.internal`, enable tường minh; có bundled hooks | **Trusted code**: full FS/network/env; chạy tuần tự, không ưu tiên, **không timeout/retry/exactly-once**, fire-and-forget, restart có thể mất việc |
| **Inbound HTTP webhooks** | `POST /hooks/wake`, `/hooks/agent`, `/hooks/<mapped>` | Token riêng (`hooks.token`), cấm token ở query, giới hạn body, allowlist agent/session, rate-limit 429 khi sai token nhiều | Là điểm vào từ ngoài; nội dung ngoài phải coi là dữ liệu không đáng tin |

Lifecycle hooks (`before_install`, `gateway_start`, `gateway_stop`, `cron_reconciled`, `cron_changed`) cho thấy hook không chỉ để chặn hành động mà còn quản lý vòng đời dịch vụ, có `AbortSignal`, drain, `replaceAll` idempotent.

**Bài học:** 9BIZ nên giữ phân tách ba lớp này, nhưng **không** cho internal hook chạy mã JS/TS toàn quyền; thay bằng handler Rust biên dịch sẵn hoặc WASM có capability. Các hook quan sát phải đi qua outbox bền vững, không fire-and-forget như OpenClaw internal hooks.

### 2.2b Zalo cá nhân (`extensions/zalouser`, `zca-js`) — bổ sung 25/12/2026

> **Đính chính:** 9BIZ **không dùng Zalo OA**. Kênh Zalo là **Zalo cá nhân** dùng thư viện unofficial `zca-js` + **đăng nhập QR**; `extensions/zalo` trong OpenClaw là Bot API/webhook, còn `extensions/zalouser` mới là mẫu cho Zalo cá nhân.

Bằng chứng từ `docs/channels/zalouser.md`, `extensions/zalouser/{package.json,src/*}` và README `zca-js` (`github.com/RFS-ADRENO/zca-js`):

- **Thư viện & đăng nhập:** plugin dùng `zca-js` **2.2.0** (unofficial, mô phỏng Zalo Web qua trình duyệt). `zalo.loginQR()` phát callback: type 0 = QR code/image, 1 = đã quét, 2 = thông tin tài khoản, 3 = mã, 4 = credentials (`cookie`, `imei`, `userAgent`). Credentials lưu keyed store và refresh khi thay đổi; nếu không có sẽ phải quét QR lại.
- **Một listener / tài khoản:** `api.listener.on("message")` + `start()`; **chỉ một web listener mỗi tài khoản** — mở Zalo Web trên trình duyệt sẽ dừng listener. Lỗi 401/403 là lỗi xác thực không retry vô hạn.
- **Ingress bền vững:** message có `type` (`ThreadType.User`/`Group`), `threadId`, `isSelf`, `data.msgId`, `uidFrom`, `idTo`, `content`/media. OpenClaw dùng `eventId = data.msgId`, `laneKey = direct:<uidFrom> | group:<idTo>`, poll 1s, append retry `[0,100,300ms]`, dedupe theo khóa; tài liệu ghi rõ **Zalo không gửi lại tin khi Gateway/listener offline**.
- **Chính sách & gửi:** DM policy `pairing | allowlist | open | disabled` (mặc định `pairing`), group allowlist + mention gating; text chunk tối đa **2000 ký tự**; gửi qua `api.sendMessage`; bỏ echo `isSelf`.
- **Rủi ro:** tài liệu tự cảnh báo đây là tích hợp **unofficial**, Zalo có thể **khóa/ban tài khoản**; không có SLA từ Zalo.

**Bài học cho 9BIZ:** dùng **sidecar Node đóng gói kèm** (SEA/bundle, pin `zca-js`) nối core Rust qua IPC nội bộ; QR hiển thị trên web, credentials chỉ ở SecretStore; listener đẩy event vào `inbound_message` + `work_job` bền vững trước khi ack nội bộ; outbound qua `outbound_action` + `sendMessage`, đối soát `Unknown`; hiển thị cảnh báo rủi ro + yêu cầu xác nhận trước khi bật. Chi tiết ở [9BIZ-RD.vi.md §5.6](../rd/9BIZ-RD.vi.md).

### 2.3 Webhook vào và MCP relay

**Webhook vào (`docs/automation/cron-jobs/webhooks.md`, `docs/gateway/config-hooks.md`):**

- Tắt mặc định; bật bằng `hooks.enabled`; token riêng, không dùng token Gateway.
- Ba nhóm endpoint: `/hooks/wake` (đánh thức main session), `/hooks/agent` (tạo agent turn), `/hooks/<name>` (mapping cấu hình → wake/agent qua template hoặc JS transform).
- **Idempotency:** `Idempotency-Key` / `X-OpenClaw-Idempotency-Key` / trường payload; kết quả chỉ nhớ **5 phút sau khi run kết thúc** và **mất khi restart Gateway** ⇒ có thể chạy trùng; wake không được khử trùng.
- **Mapping/fan-out:** `sessionMode` default `isolated`; `allowRequestSessionKey: false` mặc định, có prefix allowlist; `forEach` chạy theo batch, trả 200 cho item đầu rồi xử lý nốt nền, có thể trùng khi retry batch; body cap và giới hạn item.
- **Tách nhận việc và gửi kết quả:** HTTP 200 chỉ nghĩa “đã nhận/chạy”, không có nghĩa model xong hay tin đã giao; `waitForCompletion` mới trả `completion` chi tiết nhưng vẫn không kèm nội dung trả lời.
- **Gmail preset:** Pub/Sub → watcher → hook; cảnh báo phải tạo restricted reader agent trước khi nối inbox lạ, tránh prompt injection; token từng chỗ (push token, hook token) và cảnh báo token lộ trong command line với công cụ cũ.

**MCP relay (`docs/plugins/mcp-relay.md`):** plugin bundled, tắt mặc định, mở **WebSocket outbound** tới `mcp.openclaw.ai`; máy khách từ xa (ChatGPT/Claude/Codex) nối vào relay chứ **không cần mở cổng Gateway**. Truy cập qua đăng nhập hoặc mã ghép đôi một lần, hết hạn 10 phút; mức quyền `Read and write` hoặc `Full role access`, không vượt quá quyền hiện tại của người dùng; thu hồi grant đóng luôn phiên nhúng. Đây là mô hình **đảo chiều kết nối** rất đáng học cho 9BIZ Local sau NAT.

### 2.4 Đánh giá OpenClaw

- **Mạnh:** capability ownership rõ, registry trung tâm, activation lazy, contract test cho channel, vòng đời reload có drain/rollback, tách 3 loại hook, webhook mapping linh hoạt, MCP relay không mở cổng.
- **Rủi ro/chi phí:** plugin in-process tin cậy; internal hook không sandbox, không retry bền; idempotency webhook chỉ trong RAM 5 phút; bề mặt cấu hình khổng lồ; monorepo 14k file extension dễ trôi phiên bản.

---

## 3. Phân tích Orca

### 3.1 Plugin: manifest v2 có hồ sơ thực thi và consent tường minh

Từ `docs/reference/plugin-manifest.md`, `docs/reference/plugin-host-api.md`, `docs/reference/plugin-isolated-frames.md`, `docs/site/content/docs/plugins/overview.mdx` và source `src/main/plugins`, `src/shared/plugins`:

- **Manifest strict:** `orca-plugin.json` version 2; từ chối **mọi khóa lạ ở mọi cấp**; có `engines.orca` (bắt buộc) và `pluginApi` phiên bản major; host API 1 được **đóng băng** (chỉ thêm, không xóa/đổi nghĩa; major mới đi song song).
- **Execution profile — nguyên tắc quyền tối thiểu:** `data` (theme/syntax/translation, không chạy code) → `declarative` (command/shortcut/recipe) → `sandboxed-ui` (panel) → `trusted-worker` (`main`, events, hooks). Khai báo vượt quá profile bị từ chối; giới hạn số lượng contribution (panel ≤64, command ≤256, hook ≤8, event ≤5, MCP server ≤16...).
- **Capability & consent:** capability như `workspace:read/write`, `agent:read/launch`, `terminal:send`, `secrets:own`, `settings:own`, `automation:read/write`... Người dùng duyệt; có `consent fingerprint`, `plugin-update-access-growth` ⇒ nếu bản cập nhật xin thêm quyền, UI báo **Review update**, bản cũ tiếp tục chạy đến khi duyệt. Có `kill list` (vô hiệu hóa bản cài xấu), rollback phiên bản, nội dung có hash/integrity.
- **Publisher & catalog:** publisher suy ra từ chủ repository (GitHub/GitLab) như Go module; namespace chính thức bị khóa (`stablyai`, `official`, `aux`...); `plugin-listing-policy` cấm trả phí, impersonation, mã làm rối, thu thập dữ liệu; JSON Schema công khai; CLI `orca plugins` có template create/validate/dev-watch/check; repo có `examples/plugins/*` và `resources/plugins/types` để viết plugin có kiểu.
- **Miền source trong `src/main/plugins/`:** `activation`, `artifacts` (hash/containment), `bootstrap`, `catalog` (marketplace, auto-update, provenance), `cli`, `commands`, `consent`, `contributions`, `development` (dev folder/watch), `discovery`, `events`, `hooks`, `installation`, `logging`, `panels`, `runtime`, `source-loading`, `status-bar`, `storage`, `testing`, `view`, `workers` (host-api, parent-process, supervision, child-runtime, worker-admission). Đây gần như là bản đồ hoàn chỉnh các mối quan tâm của một hệ plugin trưởng thành.

**Cách Orca cô lập thực thi (rất mạnh):**

- `trusted-worker` chạy trong **plugin worker tiến trình riêng** (out-of-process), có admission/supervision/timeout; `onError` cho hook quyết định fail-open (`pass`, mặc định) hay fail-closed (`deny`) khi plugin lỗi/timeout/crash. Hooks chạy tuần tự theo thứ tự cài đặt, tối đa **2 giây**, quá hạn coi như pass/deny theo cấu hình; ghi log plugin/hook/thời gian.
- Panel/editor chạy trong **isolated guest** (Electron `<webview>` riêng): partition `persist:orca-plugin-<hash>`, origin `orca-plugin-frame://...`, CSP nghiêm ngặt; **mạng bị chặn ở tầng session** (`webRequest` + proxy loopback drop + tắt DNS prefetch + chặn WebRTC UDP + cấm tải file/popup/thiết bị), storage tách theo plugin và xóa khi gỡ; có content hash/rev toàn cây khi mở lại.
- Host API trả lỗi có kiểu: `capability_denied`, `consent_required`, `not_permitted`, `rate_limited` (kèm `retryAfterMs`), `unavailable`, `conflict`, `too_large`, `cancelled`, `timeout`... để plugin xử lý đúng thay vì đoán.

### 3.2 MCP và Connectors/Webhook

**MCP (`docs/site/content/docs/agents/mcp-servers.mdx`):**

- Cấu hình **một lần theo host** (máy/remote server), mọi agent dùng chung; `orca mcp list --json` cho inventory.
- Hỗ trợ remote HTTP (`url`) và command stdio; **đăng nhập một lần** (OAuth) rồi mọi agent dùng phiên đó; **secret/sign-in do Orca giữ, không ghi vào file cấu hình của agent**.
- Bật/tắt theo **agent** và theo **workspace/repository**; bot chỉ nhận MCP khi bật “Your MCP servers”, tắt là thu hồi ngay; command server có tùy chọn “share one process across agents” (tiết kiệm RAM nhưng không chạy trong thư mục workspace).
- Plugin có thể đóng góp `contributes.mcpServers` (tối đa 16) — tức MCP là một loại contribution có kiểm duyệt.

**Connectors & webhook (`docs/site/content/docs/bots/connectors.mdx`, `cloud/packages/connector-contract`, `cloud/apps/connector-wake`):**

- **Mô hình cloud-first, local kéo ra ngoài:** với connector đám mây (Slack, Discord, GitHub, Linear, webhook), máy tính **chủ động nối ra Orca Cloud** để nhận việc; **không cần mở cổng vào máy**. Máy tắt/ngủ thì yêu cầu chờ tới ~1 ngày rồi chạy khi máy trở lại. Telegram/Feishu/iMessage/Google chạy trực tiếp trên máy hoặc host ghép cặp.
- **Webhook:** URL giống mật khẩu; có thể thêm **signing secret**; rotate/delete khi lộ. Phía cloud có bộ contract riêng (`webhook-routes.ts`): route quản lý hook (`/v1/connector/webhooks/...`: mint, state `live|paused`, reveal, rotate `stopNow`, secret, sample, calls, envelope) và route cho máy (`/v1/connector/webhook-calls/...`: envelope, `start` cấp grant một lần cho mỗi call/run). `connector-wake` là Worker riêng với JWKS/JWT/preauth, host-id, metrics, alerts.
- **Envelope & lọc dữ liệu nhạy cảm (`webhook-envelope.ts`):** giới hạn body 1 MiB, header value 1.024 byte; body chỉ `json | form | text`; **scrub bỏ khóa/cookie/signature/proxy header trước khi lưu/chuyển**; envelope lưu `receivedAt`, `contentType`, `headers`, `body`, `truncated` (body bị cắt nhưng filter đã chạy trên toàn bộ trước khi cắt). Có `operationId` cho thao tác quản lý và cơ chế khử trùng cho một số luồng.
- **Quyền theo bot/connector:** “Who can ask” cho Telegram/Feishu/Discord; quyền ghi GitHub/Linear theo ngữ cảnh (reply trong thread do Orca app đại diện, thao tác khác bằng tài khoản người dùng); tắt connector dừng việc mới nhưng không xóa app/lịch sử; xóa connector xóa danh sách người/role liên quan.

### 3.3 Đánh giá Orca

- **Mạnh:** mô hình tin cậy/consent rất chặt; profile thực thi và sandbox UI/worker thực chất; manifest có version + schema + giới hạn; nâng cấp xin thêm quyền phải duyệt lại; an toàn webhook (scrub, envelope, scan, rotate, call/run grant); MCP gom theo host, secret không rò vào agent; local không mở cổng nhờ outbound relay.
- **Rủi ro/chi phí:** độ phức tạp kỹ thuật rất lớn (worker supervision, isolated webview, cloud+local state, mobile); sản phẩm xoay quanh **một người dùng/đội nhỏ** với catalog/virtual filesystem của desktop IDE, không phải đa tenant doanh nghiệp; phụ thuộc Orca Cloud cho nhiều connector (trái định hướng “your data, your choice” nếu bê nguyên); nhiều connector dựa vào tin tưởng/khuyến nghị thay vì enforce (tài liệu tự ghi rõ ở vài chỗ).

---

## 4. So sánh trực tiếp

| Khía cạnh | OpenClaw | Orca | 9BIZ.AI hiện tại |
|---|---|---|---|
| Mô hình repo | Monorepo TS khổng lồ, `extensions/<id>` cho kênh/provider | Monorepo Electron + cloud + mobile, `src/main/plugins/*`, `docs/schemas`, `examples/plugins` | Rust workspace 4 crate + 3 app, `plugins/*.json`, `agents/*.json` |
| Manifest | `openclaw.plugin.json` + package.json; activation/setup; kiểm schema trước khi chạy | `orca-plugin.json` v2 strict; `execution`, `engines`, `pluginApi`, capability, contribution caps | `PluginSpec`/`AgentSpec` nhỏ, đã `deny_unknown_fields`; chưa có `engines`, profile, schema JSON công khai |
| Thực thi plugin | Native **in-process**, đăng ký vào central registry; cảnh báo không sandbox | `data`/`declarative` (không code) · `sandboxed-ui` (guest cách ly) · `trusted-worker` (process riêng) | Manifest biên dịch sẵn + adapter Rust tin cậy; chưa có plugin bên thứ ba/sandbox |
| Quyền | `plugins.enabled/allow/deny/entries`, hook access flags, capability registration | Capability enum + consent fingerprint + duyệt lại khi cập nhật xin thêm quyền + kill list | `Agent.grants ∩ spec.tools ∩ plugin.capabilities`; chưa có UI consent/duyệt nâng revision |
| Hook | 3 hệ: typed plugin hooks, internal `HOOK.md` (fire-and-forget), HTTP webhooks | 3 hệ: worker hooks (`onError pass/deny`, ≤2s), worker events, host API (không phải hook); webhook là connector | Mới có luật domain cố định + `EventSink` báo thức; đề xuất trước trong `9biz-integration.vi.md` chưa hiện thực |
| Webhook vào | `/hooks/wake`, `/hooks/agent`, `/hooks/mapped`; token riêng; idempotency nhớ 5 phút RAM; mapping/fan-out; cảnh báo prompt injection | Cloud route riêng, envelope scrub + limit, hook live/paused, secret rotate, call start grant; local kéo outbound | Chưa mở `/hooks`; chỉ có `Store::ingest` idempotent nội bộ |
| Webhook ra | Automation delivery (tài liệu delivery/webhook results) | Có signing secret + rotate; xử lý ở cloud relay; envelope chuẩn hóa | Chưa có; đề xuất HMAC + outbox + DLQ |
| Connector/Integration | Kênh trong `extensions/` (Discord, Telegram, Slack, Zalo, ...), provider AI trong extension, CLI/skills | `connectors` cloud/local; OAuth & token do cloud/Orca giữ; bot/workspace/account scope; MCP per host | FakeChannel/FakeModel/CatalogTool; MCP server đọc giá |
| MCP | `mcp-relay` outbound WS tới relay, pairing code, grant read-write/full | Inventory theo host, sign-in một lần, bật theo agent/workspace, secret do Orca giữ, plugin đóng góp MCP server | `9bizd mcp-catalog` stdio, một tool đọc giá |
| Kiểm thử/kiểm soát | Contract test kênh, QA scenario, scripts audit, doctor | Schema validate, e2e, tests plugin, content hash, runtime verification scripts | 28 test Rust + 5 test web, `check-structure.mjs`, migration khớp byte SAD |
| Phù hợp 9BIZ | Học cơ chế registry/capability/activation/channel/mcp relay; **không** copy in-process plugin hay hook fire-and-forget | Học manifest/consent/execution profile, isolated worker, envelope, outbound relay, MCP assignment; **không** copy toàn bộ hạ tầng desktop/cloud | Cần bổ sung dần theo lộ trình, giữ ưu tiên đa tenant, DB riêng từng workspace |

---

## 5. 9BIZ.AI nên học gì, không nên copy gì

### 5.1 Nên đưa vào thiết kế (đề xuất)

| # | Cơ chế | Học từ | Áp dụng vào 9BIZ |
|---|---|---|---|
| 1 | **Manifest strict + version + schema công khai** | Orca (`engines`, `pluginApi`, unknown key bị từ chối, JSON Schema, CLI validate/template) + OpenClaw activation metadata | Thêm `schemas/{plugin,agent,hook,webhook}.schema.json`, `engines`, `apiVersion`, `execution` cho manifest; `9bizd plugin validate` + test CI; giữ `deny_unknown_fields` phía Rust |
| 2 | **Execution profile + consent theo capability** | Orca (`data/declarative/sandboxed-ui/trusted-worker`) | Plugin built-in tin cậy; plugin ngoài chạy **WASM/tiến trình riêng**, không native trong `9bizd`; duyệt capability, `consent_fingerprint`, khi nâng revision xin thêm quyền phải duyệt lại; kill list/rollback + content hash |
| 3 | **Central registry + capability ownership + lazy activation** | OpenClaw (`register(api)` central registry, activation planning, shapes, channel plugin owns schema/target only) | Giữ `PluginRegistry` thành registry trung tâm cho Channel/Model/Tool/Integration/Hook/Webhook; plugin khai báo `activation` (`channel`, `eventType`, `provider`) để worker chỉ nạp cần thiết; core sở hữu shared draft/approval/delivery; channel plugin chỉ verify/normalize/target/send/reconcile |
| 4 | **Hook chain có kiểm soát lỗi rõ ràng** | Orca (`onError: pass|deny`, timeout 2s, ordering, observe-only after hooks) + OpenClaw permission flags cho hook nhạy cảm | Thêm vào `hook_binding`: `onError` (mặc định `pass`; guard bảo mật đặt `deny`), `timeoutMs` (policy pre-action ≤20ms fail-closed; worker hook ≤2s), `observeOnly`, thứ tự theo `(priority, plugin_id)`; danh mục hook đóng, có version + capability riêng (`hooks.conversation.read`, `hooks.prompt.modify`, `hooks.tool.gate`) |
| 5 | **Outbound relay cho Local sau NAT** | Orca connectors (máy chủ động kéo việc từ cloud, không mở cổng; request chờ khi máy offline) + OpenClaw `mcp-relay` outbound WS | Bổ sung topology thứ hai cho tích hợp: **direct tunnel** (SAD) hoặc **relay** (`9biz-tunnel`/`connector-wake` giữ kết nối outbound tới relay/cloud; webhook vào ở relay, máy kéo về qua kênh đã xác thực, không mở cổng inbound). Pairing code một lần + grant có hạn + thu hồi đóng phiên |
| 6 | **Envelope webhook & scrub dữ liệu nhạy cảm** | Orca `connector-contract` (body ≤1 MiB, header ≤1024, kind json/form/text, scrub cookie/auth/signature, `truncated` flag, route management/calls riêng, `operationId`, start grant theo call/run) | Thêm envelope schema vào `webhooks/verify` + `webhook_inbox`: lưu **headers đã lọc**, raw body (hoặc ref) + digest + cờ truncated; route quản trị (`/v1/webhooks/...` cần session+CSRF) tách khỏi route máy/ingress (`/hooks/...` xác minh provider); state `live|paused`, rotate secret `stopNow` |
| 7 | **Idempotency bền vững, không nhớ trong RAM** | OpenClaw có Idempotency-Key nhưng chỉ nhớ 5 phút trong RAM → mất khi restart, wake không dedupe | Giữ ưu điểm OpenClaw (bắt buộc key/operationId) nhưng lưu **bền trong DB** (`webhook_inbox`, `operations`), khử trùng qua restart; dedupe cả wake; hết hạn theo chính sách, không dựa trí nhớ tiến trình |
| 8 | **Webhook mapping/fan-out có biên** | OpenClaw `hooks.mappings`: template/transform, `sessionMode isolated/persistent`, `allowRequestSessionKey=false` mặc định, prefix allowlist, `forEach` batch có cap, `waitForCompletion` tách nhận/giao | Nếu làm mapping webhook→action: bảng mapping tường minh (không JS transform tùy ý), giới hạn item/call, session key chỉ do server suy ra hoặc prefix allowlist, tách `202 accepted` khỏi kết quả thực thi; không trả nội dung nhạy cảm trong receipt |
| 9 | **MCP có vòng đời & phân quyền theo ngữ cảnh** | Orca (một inventory theo host/workspace, sign-in một lần, secret không vào file agent, bật theo agent/workspace) + OpenClaw relay (pairing, access ceiling bằng quyền hiện tại, revoke đóng phiên) | Trong 9BIZ: `mcp_server` theo workspace (hoặc host local), `mcp_grant` theo agent/connection, secret_ref server-side; import tool sau khi duyệt capability; tool ghi cần approval; thu hồi ẩn tool + hủy phiên; cân nhắc relay outbound cho MCP client ngoài |
| 10 | **DevEx & kiểm soát chất lượng** | Orca `examples/plugins`, CLI authoring/validate/dev-watch, docs schema; OpenClaw shared contract test kênh + QA scenario + doctor | Thêm `examples/plugins/hello-hook`, `schemas/`, lệnh `9bizd plugin validate/create`; bộ **contract test kit** cho Channel/Hook/WebhookVerifier; `doctor` kiểm cấu hình/kết nối; test kiến trúc hiện có mở rộng kiểm schema |
| 11 | **Queue kênh bền vững + Zalo cá nhân QR** | OpenClaw `extensions/zalouser` (`zca-js` 2.2.0, QR login, listener, ingress queue `msgId`/`laneKey`, retry `[0,100,300ms]`, không resend khi offline) + durable ingress nói chung | `sidecars/zalo` (Node + zca-js, đóng gói SEA/bundle) ↔ IPC nội bộ; `inbound_message` + `work_job` theo `lane_key` (`direct`/`group`); `outbound_action` + đối soát `Unknown`; QR hiển thị web qua SSE/WSS; credentials trong SecretStore; cảnh báo rủi ro khóa/ban |

### 5.2 Không nên sao chép nguyên

- **Không** cho plugin bên thứ ba chạy native/in-process như OpenClaw native plugins hoặc dùng JS/TS hook toàn quyền như `HOOK.md`; 9BIZ đa doanh nghiệp và cần cô lập dữ liệu, cộng thêm SAD yêu cầu kết nối/công cụ chạy tách tiến trình khi cần.
- **Không** dùng hàng đợi/idempotency chỉ trong bộ nhớ (OpenClaw 5 phút, mất khi restart); 9BIZ phải dùng outbox/inbox bền vững trong DB workspace.
- **Không** bê mô hình “một người dùng sở hữu toàn bộ máy” của Orca làm chuẩn phân quyền; 9BIZ cần owner/manager/sales/care/trainer, tách workspace, DB riêng và grant có hạn như SAD.
- **Không** dựng ngay hệ sinh thái panel/theme/UI sandbox, marketplace, auto-update, SQLite mobile, worker cloud phức tạp như Orca ở Sprint 0; chi phí vận hành rất lớn, chưa có nhu cầu sản phẩm.
- **Không** phụ thuộc Orca Cloud/relay bên ngoài cho bản “tự vận hành”: relay là tùy chọn triển khai (tự dựng hoặc Tunnel), không được biến thành điểm bắt buộc làm mất dữ liệu khi không có mạng / không có cloud.

---

## 6. Cập nhật cụ thể cho thiết kế tích hợp 9BIZ

Các điểm dưới đây bổ sung cho [9biz-integration.vi.md](9biz-integration.vi.md):

| Hạng mục | Thiết kế trước | Bổ sung sau đối chiếu |
|---|---|---|
| Plugin manifest | `PluginSpec { id, kind, revision, capabilities }` | Thêm `apiVersion`/`engines`, `execution` (mức quyền tối thiểu), `activation` (channel/provider/event), `consent` (fingerprint), JSON Schema + CLI validate; kind mở rộng `hook`, `integration` |
| Nâng cấp plugin | Duyệt lại capability mới | Thêm `update access growth` review, **giữ bản cũ chạy** đến khi duyệt; rollback phiên bản; kill switch; content hash/artifact verification như Orca |
| Hook binding | `priority`, `filter`, `enabled` | Thêm `onError: pass|deny`, `timeoutMs`, `observeOnly`, capability từng hook (conversation read / prompt modify / tool gate); guard bảo mật đặt `deny`; pre-action timeout ≤20ms fail-closed |
| Webhook envelope | Body + headers thô, HMAC, trả 2xx sau lưu inbox | Thêm giới hạn 1 MiB/header 1024, content kind `json|form|text`, **scrub** cookie/auth/signature trước khi lưu/chuyển, cờ `truncated`; tách route quản trị `/v1/webhooks/*` khỏi route ingress `/hooks/*`; state `live|paused`; rotate secret `stopNow`; `operationId` |
| Webhook relay | Chỉ direct `/hooks/{provider}/{connection_ref}` sau Tunnel | Thêm topology **relay outbound**: local mở kết nối ra relay, relay nhận webhook (có thể verify ở biên), xếp hàng envelope đã scrub + grant theo call/run; local kéo về, không mở cổng vào máy; pairing code một lần, thu hồi đóng phiên |
| Channel plugin | `receive/online/send/reconcile` | Giữ core sở hữu draft/approval/delivery; adapter kênh thêm `resolveTarget`/`describeCapabilities`/`messageSchema` nhưng **không** tự tạo tool gửi riêng; schema đóng, thêm action phải qua core |
| MCP | 9BIZ phơi `catalog_price`; đề xuất tiêu thụ MCP ngoài | Thêm mô hình inventory theo workspace/host, grant theo agent/connection, đăng nhập một lần & secret server-side, bật/tắt theo agent/workspace, option share process cho command server; relay outbound + pairing như OpenClaw nếu cần client ngoài |
| Cây mã plugin | `adapters/src/plugins.rs` một file | Khi có ≥2 loại plugin/worker, tách theo miền: `plugins/{manifest,registry,activation,consent,artifacts,workers,webhooks,connectors}`; thêm `crates/plugin-sdk` khi mở SDK bên thứ ba; thêm `schemas/plugins/*.schema.json`, `examples/plugins/<id>/` |
| Kiểm thử | Test hành vi + check structure | Thêm contract test dùng chung cho Channel/Hook/WebhookVerifier; CLI `plugin validate` kiểm manifest + gọi host API hợp lệ; schema test; doctor kiểm secret/kết nối/tồn đọng |

### 6.1 Cây thư mục đề xuất khi mở rộng hệ plugin (Rust)

```text
schemas/
  plugin.schema.json          # PluginSpec + execution/activation/apiVersion
  agent.schema.json           # AgentSpec
  hook.schema.json            # HookSpec/binding
  webhook-envelope.schema.json
examples/plugins/
  hello-hook/                 # plugin.json + src/ (WASM hoặc adapter mẫu)
  zalo-personal-stub/         # khung channel plugin Zalo cá nhân (zca-js sidecar, QR login; chưa gọi mạng thật)
crates/
  plugin-sdk/                 # (mới) hợp đồng ổn định cho tác giả plugin + host API version
  adapters/src/
    plugins/
      mod.rs                  # entry + re-export
      manifest.rs             # kiểm schema/execution/engines/activation
      registry.rs             # registry trung tâm capability (thay plugins.rs khi lớn)
      activation.rs           # chọn plugin cần nạp theo route/event/provider
      consent.rs              # grant, consent fingerprint, update access growth
      artifacts.rs            # content hash, containment, rollback/kill list
      workers/                # runner WASM/tiến trình riêng, supervision, timeout
    webhooks/{verify,envelope,sign,deliver,relay}.rs
    connectors/{mod,oauth,zalo_personal,messenger,website}.rs
sidecars/zalo/                # (mới) Node + zca-js đóng gói SEA/bundle; bridge QR login/listener/send qua IPC
apps/server/src/http/
  hooks.rs                    # ingress công khai /hooks/... (giới hạn body, rate)
  connector_webhooks.rs       # route máy/relay: /v1/connector/webhooks, webhook-calls
  plugin_admin.rs             # cài/gỡ/cấp quyền/rotate/replay (session + CSRF)
```

> Lưu ý thứ tự: không dựng hết cây này ngay. Hiện thực theo lộ trình trong `9biz-integration.vi.md` (SecretStore + outbox + grant → webhook ra → webhook vào → kênh thật/OAuth → MCP ngoài + sandbox). Mỗi bước chỉ thêm thư mục/file tương ứng khi có test và nhu cầu thực tế.

---

## 7. Giới hạn của phân tích

- Tree OpenClaw bị GitHub cắt (`truncated: true`) nên số file/extension có thể còn lớn hơn; các nhận định cấu trúc dựa trên phần trả về + tài liệu chính thức trong repo.
- Tài liệu và mã hai repo đang thay đổi rất nhanh (cả hai cập nhật trong ngày 25/12/2026); số liệu gắn với tree SHA đã ghi ở đầu tệp.
- Đây là phân tích **cấu trúc và cơ chế**, không phải benchmark hiệu năng hay đánh giá bảo mật độc lập; chưa chạy mã của hai repo.
- OpenClaw/Orca giải quyết bài toán cá nhân/đội nhóm; 9BIZ.AI đa doanh nghiệp nên mọi cơ chế học được phải qua lại bộ lọc: **cô lập workspace, quyền theo vai trò, DB riêng, outbox bền vững, không mở cổng vào máy khi không cần**.

## 8. Nguồn tham chiếu chính

- OpenClaw: `https://github.com/openclaw/openclaw`
  - `docs/plugins/architecture.md`, `docs/plugins/architecture-internals/load-pipeline.md`, `docs/plugins/architecture-internals/channel-surfaces.md`
  - `docs/plugins/hooks.md`, `docs/plugins/hooks/lifecycle.md`, `docs/automation/hooks.md`, `docs/gateway/config-hooks.md`, `docs/automation/cron-jobs/webhooks.md`, `docs/cli/webhooks.md`
  - `docs/plugins/manifest.md`, `docs/plugins/manage-plugins.md`, `docs/plugins/mcp-relay.md`, `docs/channels/channel-routing`, `docs/channels/zalouser.md`
  - Source: `src/plugins/`, `src/plugin-sdk/`, `src/channels/plugins/`, `src/hooks/`, `extensions/*`, `extensions/zalouser/{package.json,src/*}` (`zca-js` 2.2.0), `crates/*`
  - `zca-js` README (`https://github.com/RFS-ADRENO/zca-js`): `zalo.loginQR()`, `api.listener.on("message")` + `start()`, `api.sendMessage(...)`, một web listener/tài khoản, cảnh báo unofficial/ban
- Orca: `https://github.com/stablyai/orca`
  - `docs/reference/plugin-manifest.md`, `docs/reference/plugin-host-api.md`, `docs/reference/plugin-isolated-frames.md`, `docs/reference/plugin-listing-policy.md`
  - `docs/site/content/docs/plugins/overview.mdx`, `docs/site/content/docs/agents/mcp-servers.mdx`, `docs/site/content/docs/bots/connectors.mdx`, `docs/site/content/docs/agents/hooks-memory.mdx`
  - `cloud/packages/connector-contract/src/{webhook-envelope,webhook-routes,webhook-messages}.ts`, `cloud/apps/connector-wake/`
  - Source: `src/main/plugins/*`, `src/shared/plugins/*`, `src/cli/plugins/*`, `resources/plugins/*`, `examples/plugins/*`, `docs/schemas/plugins/*`
- Nội bộ 9BIZ: [9biz-integration.vi.md](9biz-integration.vi.md) · [9biz-source-tree.vi.md](9biz-source-tree.vi.md) · [9biz-source-architecture.vi.md](9biz-source-architecture.vi.md) · [9biz-architecture.vi.md](9biz-architecture.vi.md) · [9BIZ-RD.vi.md](../rd/9BIZ-RD.vi.md)
