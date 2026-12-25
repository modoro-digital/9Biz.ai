# 9BIZ.AI — Kiến trúc hợp nhất (Architecture + RD v1.1)

**Ngày:** 25/12/2026 · **Trạng thái:** đề xuất cập nhật SAD Local · **Cặp tài liệu:** [9BIZ-Architecture-Full.vi.pptx](9BIZ-Architecture-Full.vi.pptx) (**69 slide**, có hình minh họa + speaker notes, không giới hạn số slide) và tệp MD này.

> **Đính chính kênh Zalo (25/12/2026):** 9BIZ **không dùng Zalo OA**. Kênh Zalo là **Zalo cá nhân** qua thư viện unofficial **`zca-js`** + **đăng nhập QR**, chạy bằng **sidecar Node đóng gói kèm** (SEA/bundle) nối core Rust qua IPC nội bộ. Zalo cá nhân **không có webhook/OA token**; có rủi ro Zalo khóa/ban tài khoản. Webhook chỉ dùng cho kênh khác (Messenger, CRM, chatbox, thanh toán…). Chi tiết tại §2.3.

> **Quy ước cho agent/người đọc**
> - `MUST` = bắt buộc; `SHOULD` = nên làm, có thể hoãn nếu ghi lý do; `MAY` = tùy chọn.
> - “Hiện có” = đã có trong mã nguồn tại thời điểm 25/12/2026; “Đề xuất” = thiết kế chưa hiện thực, **không được mô tả như đã xong**.
> - Mã quyết định: `D1…D6`; hạng mục triển khai: `R-01…R-08`; nguồn ngoài ghi tại §4.8.
> - Bộ tài liệu này **hợp nhất** toàn bộ 6 tài liệu kiến trúc (`docs/architecture/*`) và RD v1.1 (`docs/rd/9BIZ-RD.vi.md`), tổ chức lại theo **3 vấn đề trọng tâm** của RD. Khi xung đột với tài liệu cũ: bản này thay thế định hướng **desktop-first** trong `docs/sad/`; các hợp đồng SQL/OpenAPI đã khóa vẫn là nguồn chuẩn cho API hiện có; `migrations 0001` giữ khớp byte SAD.
> - File PPTX là bản trình bày; **file MD này là bản chi tiết cho agent** + phụ lục kịch bản từng slide (Phụ lục A).

---

## 0. Nền tảng: SAD Local & kiến trúc hiện có

### 0.1 Ba vấn đề trọng tâm và 6 quyết định

| Vấn đề | Quyết định | Nội dung cốt lõi |
|---|---|---|
| **1. Webapp-first** | **D1, D2** | Sản phẩm chính là webapp chạy trên daemon nội bộ; **một lệnh chỉ cài đặt** (giống Ollama/9Router/OpenClaw ở ý tưởng one-liner), không onboarding CLI, không tự mở browser; setup qua web `/setup#<token>`. Một binary `9bizd` phục vụ web nhúng + API/WSS + worker; `apps/desktop` chỉ còn tùy chọn/legacy. |
| **2. Queue bền vững & Zalo cá nhân** | **D3** | Queue trong SQLite workspace: `inbound_message` → `work_job` theo `lane_key` (1 job chủ động/hội thoại) → `outbound_action` (gửi có `action_id`, biên nhận `Accepted/Failed/Unknown`); lease 30s/heartbeat 10s; retry/DLQ; `Unknown` chặn lane đến reconcile. Kênh Zalo là **Zalo cá nhân `zca-js` + QR login** qua sidecar (không Zalo OA/webhook). |
| **3. Dữ liệu** | **D4** | **SQLite mặc định** cho local mỗi workspace một DB; **PostgreSQL** khi nhiều worker/máy cùng ghi, cần HA/PITR, analytics lớn; không dùng chung SQLite nhiều tenant; PostgreSQL không nằm trong installer mặc định. |
| **Xuyên suốt** | **D5** | Cập nhật SAD Local: thay tiêu chí desktop-first/đóng Desktop bằng cài một lệnh + web setup + browser/điện thoại; giữ lõi M01–M07, quyền, tách DB workspace, outbox/idempotency/Unknown; `migrations 0001` khớp byte SAD. |
| **Định dạng** | **D6** | Mọi tài liệu RD/Architecture phát hành theo cặp **1 PPTX có hình minh họa + 1 MD chi tiết**; bản hợp nhất này không giới hạn số slide (69 slide). |

**Bản đồ 3 vấn đề → chương tài liệu:**

| Chương | Nội dung | Slide PPTX |
|---|---|---|
| §0 | Nền tảng SAD, kiến trúc hiện có M01–M07, trạng thái hiện có/đề xuất | 1–7 |
| §1 | Webapp-first: cài đặt, binary, build/release, setup web, source tree đích, SAD impact P0 | 8–23 |
| §2 | Queue bền vững & Zalo cá nhân zca-js; tích hợp Hook/Plugin/Webhook/Integration/MCP; SAD impact P1 | 24–46 |
| §3 | SQLite vs PostgreSQL, D4, vận hành, nâng cấp, rủi ro, P2 | 47–57 |
| §4 | Đối chiếu OpenClaw/Orca, hiện trạng & khoảng trống, mở rộng, bản đồ SAD, lộ trình, quyết định mở, nguồn | 58–69 |
| Phụ lục A | Kịch bản từng slide (tiêu đề + speaker notes) | 69 slide |

### 0.2 Nguồn hợp nhất

| Nguồn | Vai trò trong bản hợp nhất |
|---|---|
| `docs/sad/9BIZ-Local-SAD.vi.md`, `docs/sad/contracts/*` | Bất biến SAD, OpenAPI, SQL control/workspace, schema event/control; `migrations 0001` khóa byte |
| `docs/architecture/9biz-architecture.vi.md` | Thiết kế gốc modular monolith, ranh giới module, M01–M07, theo dấu yêu cầu chiết khấu, dữ liệu theo workspace |
| `docs/architecture/9biz-source-architecture.vi.md` | Mô tả **đúng mã hiện có**: 4 crate + 3 app, module M01–M07, API/WSS, kênh, MCP, test, giới hạn |
| `docs/architecture/9biz-source-tree.vi.md` | Cây thư mục hiện có, quy ước, luật phụ thuộc, công thức thêm module/agent/plugin/kênh/MCP/migration/web/test/ADR |
| `docs/architecture/9biz-integration.vi.md` | Cơ chế tích hợp: Hook (pre-action/after-commit/outbox), Plugin (manifest/lifecycle/capability), Webhook inbound/outbound, Integration/OAuth/SecretStore, MCP hai chiều, bảng dữ liệu/API/code map |
| `docs/architecture/9biz-openclaw-orca-analysis.vi.md` | Đối chiếu GitHub OpenClaw & Orca: plugin/consent/execution profile/hooks/webhook envelope/connector relay/MCP; bằng chứng `extensions/zalouser` dùng `zca-js` 2.2.0 |
| `docs/rd/9BIZ-RD.vi.md` + `.pptx` | RD v1.1: D1–D6, 3 vấn đề, evidence, queue/Zalo, SQLite/PostgreSQL, SAD impact, lộ trình R-01…R-08, nguồn |
| Ngoài: OpenClaw, Orca, `zca-js` | Nguồn bằng chứng đối chiếu (xem §4.8); khảo sát ngày 25/12/2026 |

### 0.3 Bất biến SAD Local không được phá

1. **Lõi M01–M07 giữ nguyên.** Workspace/quyền, CRM, agent/kênh/model, chăm sóc/duyệt, công cụ/plugin/MCP, team chat, tri thức/giá. Mỗi workspace một DB riêng; không dùng chung SQLite nhiều tenant.
2. **Quyền do server quyết định.** Không nhận `workspace`, `role`, `agent`, `isLocal` từ payload/query. Quyền hiệu lực là giao của nhiều tập: plugin được cài ∩ capability khai báo ∩ grant của workspace ∩ agent/kết nối được phép ∩ hạn grant. Kiểm lại quyền ở bước claim và trước khi gửi.
3. **Ghi nghiệp vụ bền vững trong một giao dịch.** Nghiệp vụ + audit + `change_log` + outbox/queue commit cùng nhau. Không giữ transaction DB khi gọi model/LLM/HTTP/Zalo. Write transaction ngắn (< ~50ms).
4. **Bí mật chỉ là tham chiếu.** DB chỉ lưu `secret_ref`; secret thật ở SecretStore (DPAPI/Keychain/file ACL/Vault). Không có token/cookie/imei/API key trong manifest, log, URL, prompt hay payload webhook.
5. **Idempotent & đối soát.** At-least-once + dedupe theo khóa; gửi lại dùng cùng `action_id`; biên nhận `Accepted/Failed/Unknown`; `Unknown` chặn lane đến khi reconcile, không gửi lại mù. Tin đã gửi ra ngoài không thu hồi được.
6. **Hợp đồng đã khóa.** `migrations/control/0001` và `workspace/0001` khớp byte SAD; OpenAPI/contracts là nguồn chuẩn cho API hiện có. Thay đổi lớn phải cập nhật SAD/contracts/QA evidence trước khi triển khai.

### 0.4 Kiến trúc hiện có: modular monolith Rust

- **Apps:** `apps/server` (HTTP `/v1`, WSS `/v1/events`, host routing, cookie/CSRF/Origin/rate limit, phục vụ `apps/web/dist` từ đĩa), `apps/web` (React + Vite: login, `/join`, dashboard lead/lời mời/khóa, WSS sync), `apps/desktop` (vỏ mở browser; sẽ thành tùy chọn/legacy), `apps/tunnel` (mới validate config, chưa chạy `cloudflared`).
- **4 crate lõi, phụ thuộc một chiều:**

```text
apps/server  ──►  crates/adapters  ──►  crates/usecases  ──►  crates/ports  ──►  crates/domain
                  (SQLite, security,    (workspace, inbox,     (Store, Channel,     (M01–M07,
                   channels, models,     setup/queue/Zalo      Model, EventSink,    Fault; chỉ
                   plugins, MCP)         đề xuất)              SecretStore...)      serde/thiserror)
```

  - `domain`: luật nghiệp vụ thuần, không SQL/HTTP/IO; `unsafe_code = "forbid"` toàn workspace.
  - `ports`: trait biên, chỉ phụ thuộc domain.
  - `usecases`: điều phối luồng, kiểm quyền, giao dịch; phụ thuộc domain + ports.
  - `adapters`: hiện thực ports (SQLite store, security Argon2id/cookie/CSRF HMAC, `FakeChannel`/`FakeModel`, plugin registry, `CatalogMcp` stdio).
  - `apps/server`: nơi duy nhất lắp ráp router + state + worker.

- **Module nghiệp vụ M01–M07 (hiện trạng):**

| Module | Luật ở | Hiện thực / lưu trữ | Trạng thái hiện có |
|---|---|---|---|
| **M01 Workspace & quyền** | `domain/identity.rs` | `usecases/workspace.rs`, `adapters/sqlite/{identity,invitation}.rs`, `security.rs` | 5 vai trò, phiên cookie, CSRF HMAC, mời/khóa có hạn, epoch, khóa thu hồi phiên, nhận lời mời một lần, giao lead mẫu cùng giao dịch |
| **M02 CRM** | `domain/crm.rs` | `adapters/sqlite/crm.rs`, `sqlite/mod.rs` | Lead, `Visibility` (toàn nhóm / được giao / được cấp), phân trang, `change_log`, cursor HMAC, ingest chống trùng (`crm_inbox` + digest) |
| **M03 Agent, kênh, model** | `domain/agent.rs` | `adapters/{channels,models}.rs`, `usecases/inbox.rs` | `AgentSpec`, `Binding`, route hội thoại; `FakeChannel`/`FakeModel`; chưa có kênh thật, chưa lưu hội thoại SQLite |
| **M04 Chăm sóc & duyệt** | `domain/care.rs`, `domain/tools.rs` | `usecases/inbox.rs` (trong bộ nhớ) | State machine chủ ca, revision, duyệt một lần, tiếp quản/trả ca, gửi/đối soát; chưa có bảng `work_item`/`approval` bền vững hay HTTP duyệt |
| **M05 Công cụ, plugin, MCP** | `domain/tools.rs` | `adapters/plugins.rs`, `adapters/mcp.rs`, `usecases/inbox.rs` | Registry plugin biên dịch sẵn + capability intersection; `Delivery`/`Receipt`; MCP đọc `catalog_price`; chưa có thực thi công cụ bên thứ ba |
| **M06 Team chat** | `domain/team.rs` | chưa có bảng/HTTP | Luật thành viên phòng; chưa có đường nối sang kênh khách hàng |
| **M07 Tri thức & giá** | `domain/knowledge.rs` | `usecases/inbox.rs` (trong bộ nhớ) | `Rule`/`History`, cửa sổ hiệu lực, không cộng dồn ưu đãi, khôi phục bản cũ; chưa lưu DB, chưa đào tạo DM |

- **Ba vòng đời tách biệt:** chủ ca (`Owner` trong `care.rs`) · duyệt (`Decision` trong `inbox.rs`) · gửi (`Delivery`/`Receipt` trong `tools.rs`) — không dùng chung một cờ “đã xong”.
- **Kiểm thử hiện có:** 28 test Rust + 5 test web (Node) + 147 check cấu trúc (`scripts/check-structure.mjs`); migrations `0001` khớp byte SAD; SQLite workspace tách 2 tenant demo.
- **API hiện có:** 12 route `/v1`, WSS `/v1/events`, host routing, cookie/CSRF/Origin/rate limit, phục vụ web dist từ đĩa; CLI `demo/serve/agent-demo/mcp-catalog`.

### 0.5 Hiện có vs đề xuất (đọc đúng trạng thái)

| Năng lực | Hiện có trong mã | Còn phải xây (đề xuất) |
|---|---|---|
| Lõi Rust | `domain`, `ports`, `usecases` (workspace + inbox), `adapters` SQLite/security/fake channel/model/plugin/MCP; 28 test | Queue schema + worker; `SecretStore`; Zalo cá nhân zca-js sidecar |
| Server | 12 route `/v1`, WSS `/v1/events`, host routing, cookie/CSRF/Origin/rate limit, web dist từ đĩa, CLI demo/serve/agent-demo/mcp-catalog | Asset nhúng (R-01), `/setup/*` + `/healthz`, worker nền, installer/service, API kết nối kênh/QR Zalo |
| Web | React login, `/join`, dashboard lead/lời mời/khóa, WSS sync; 5 test Node | Setup wizard, cấu hình kết nối/Zalo QR, queue/ops UI |
| Desktop / Tunnel | `apps/desktop` vỏ mở browser; `apps/tunnel` mới validate config | Desktop thành optional/legacy; tunnel thật ngoài phạm vi RD này |
| DB | Migrations control/workspace `0001` khớp byte SAD; SQLite workspace tách 2 tenant demo | `0002` queue/setup; PostgreSQL chưa có; backup/khôi phục tự động |
| Install | Chưa có installer; chạy `npm run dev` / `cargo run` | Một lệnh cài, artifact ký, service nền, setup link một lần |
| Kênh & tích hợp | `FakeChannel` (verify binding, idempotent, `[unknown]`), `FakeModel`, `CatalogMcp` stdio | Webhook `/hooks` (Messenger/CRM), sidecar Zalo zca-js QR, hook/plugin/webhook/integration/MCP mở rộng |

> **Tóm lại:** phần lớn cơ chế tích hợp/queue/Zalo trong tài liệu là **thiết kế**; các mảnh đã có là nền tảng tốt: plugin registry + capability intersection, `Store::ingest` idempotent, `Delivery`/`Receipt` với `Unknown`, `change_log` + WSS lọc quyền, `FakeChannel` kiểm binding, MCP server đọc giá.

### 0.6 Source tree hiện có, quy ước & luật phụ thuộc

Cây hiện có (tóm tắt — chi tiết trong `9biz-source-tree.vi.md`):

```text
9BizAi/
├─ Cargo.toml / Cargo.lock / rust-toolchain.toml
├─ package.json / package-lock.json / tsconfig.json
├─ crates/
│  ├─ domain/src/{lib,identity,crm,agent,care,tools,team,knowledge}.rs
│  ├─ ports/src/{lib,store,integrations,...}.rs
│  ├─ usecases/src/{workspace,inbox,...}.rs
│  └─ adapters/src/{sqlite/*,security.rs,channels.rs,models.rs,plugins.rs,mcp.rs}
├─ apps/
│  ├─ server/{src/{main,http,...}.rs,tests/}
│  ├─ web/src/{App,JoinScreen,LoginScreen,Dashboard,client}.tsx/ts
│  ├─ desktop/  (vỏ mở browser — sẽ optional/legacy)
│  └─ tunnel/   (validate config)
├─ migrations/{control,workspace}/0001_initial.sql   # khớp byte SAD
├─ plugins/*.json · agents/*.json · scripts/ · tests/
├─ docs/{sad,architecture,rd}/
```

- **Quy ước:** `snake_case` cho Rust/SQL; `PascalCase` cho type; manifest plugin/agent JSON chỉ khóa đúng `PluginSpec`/`AgentSpec` (`deny_unknown_fields`), không trường thừa, không URL/secret/đường dẫn tùy ý.
- **Luật phụ thuộc:** domain ← ports ← usecases ← adapters ← `apps/server`; cấm vòng ngược; usecases không gọi SQL/HTTP trực tiếp; web chỉ nói chuyện qua `/v1` + WSS.
- **Nơi đặt code khi mở rộng:**

| Muốn thêm | Đặt ở đâu | Kiểm tra gì |
|---|---|---|
| API / route | `apps/server/src/http.rs` + DTO + usecase | Origin/CSRF nếu mutation; test `apps/server/tests/api.rs` |
| Luật nghiệp vụ (M08…) | `crates/domain/src/<module>.rs` | Test unit trong module; không SQL/HTTP/IO |
| Lưu trữ / adapter | `crates/adapters/src/...` hiện thực port | Test transaction/idempotency; cập nhật `check-structure` |
| Kênh mới | `crates/adapters/src/channels/<id>.rs` | `Channel` receive/online/send/reconcile; Unknown/Failed |
| Plugin / agent | `plugins/<id>.json` · `agents/<id>.json` | `PluginSpec`/`AgentSpec` deny_unknown_fields; grant tường minh |
| Zalo cá nhân | `usecases/zalo_connect.rs` + `sidecars/zalo` | QR callback, IPC, SecretStore; không log credentials |
| Migration | `migrations/{control,workspace}/000N_*.sql` | Không sửa 0001; test nâng cấp từ bản cũ |
| Màn hình web | `apps/web/src/*.tsx` + client | Typecheck + test Node; không nhận secret/role từ server |
| Test / ADR | Unit trong module; integration `tests/`; `docs/architecture` | `npm run test:ci` (test web + check-structure); ADR ghi lý do + phương án bỏ |

---

## 1. Vấn đề 1 — Webapp-first: cài một lệnh, setup trên web

### 1.1 Vì sao bỏ desktop-first (D1, D2)

| Mô hình cũ — desktop-first | Mô hình mới — webapp-first |
|---|---|
| Cài bằng MSI / WebView2 / bộ cài riêng từng OS | Một lệnh cài `9bizd`; web asset nhúng sẵn trong binary |
| Desktop mở lần đầu và tự tạo Owner (onboarding desktop) | Installer chỉ cài + xác minh + bật service + in URL |
| Màn hình quản trị nằm trong vỏ desktop, khó dùng từ xa | Setup lần đầu qua web wizard `/setup#<token>` một lần |
| Cập nhật desktop + service + UI dính nhau | Mọi cấu hình (Owner, AI, kênh Zalo QR, queue) trên web |
| Tiêu chí QA: “mở được Desktop trên Windows” | Browser hoặc điện thoại qua Tunnel; desktop chỉ tùy chọn |
| Khó dùng từ điện thoại / trình duyệt / tablet | Tiêu chí QA: VM sạch → một lệnh → web setup → reboot vẫn chạy |

**Nguyên tắc:** một lệnh **chỉ cài đặt** — không onboarding CLI, không tự mở browser, không hỏi cấu hình, không cần Node/Rust/PostgreSQL trên máy đích. Logic tạo Owner nằm trong usecase Rust (`usecases/setup.rs`), không nằm trong shell script.

### 1.2 Bằng chứng mẫu cài đặt

| Mẫu | Lệnh / cách làm | Onboarding | Bài học cho 9BIZ |
|---|---|---|---|
| **OpenClaw** | `curl -fsSL openclaw.ai/install.sh \| bash` (Windows: `iwr openclaw.ai/install.ps1 \| iex`) | Tự cài Node/Git + package; mặc định chạy onboarding CLI/browser; có `--no-onboard`, gateway service, `doctor` | Học một lệnh + service; **bỏ onboarding CLI** |
| **Ollama** | `curl -fsSL ollama.com/install.sh \| sh` | `install.sh` phát hiện OS/arch, tải binary, tạo user/group, cài service nền; không wizard | Học install-only, không hỏi gì; 9BIZ thêm verify hash/chữ ký |
| **9Router** | `npm install -g 9router` | Dashboard `http://localhost:20128` để cấu hình provider; API OpenAI-compatible `/v1` | Học web dashboard sau cài; 9BIZ không bắt cài Node |
| **9BIZ (đề xuất)** | `curl -fsSL https://get.9biz.ai \| sh` (Windows: `irm https://get.9biz.ai/install.ps1 \| iex`) | Installer cài `9bizd` + service loopback + in URL `/setup#<token>`; setup trên web | Một lệnh install-only + web setup + verify hash/chữ ký |

### 1.3 Kiến trúc triển khai một máy

```mermaid
flowchart TB
  subgraph External["Ngoài máy"]
    B["Browser / điện thoại<br/>Owner · nhân viên · mobile"]
    T["Tunnel / reverse proxy<br/>(tùy chọn, HTTPS/WSS)"]
    MSG["Messenger / CRM / chatbox<br/>webhook — không phải Zalo cá nhân"]
    ZALO["Zalo cá nhân<br/>unofficial · QR login"]
  end
  subgraph Host["Một máy / VPS nhỏ — service nền, loopback 127.0.0.1:8787"]
    S["9bizd — một binary Rust"]
    W["Web app nhúng<br/>/setup · /login · Dashboard · ZaloConnect"]
    A["API /v1 + WSS /v1/events<br/>cookie · CSRF · Origin · rate limit"]
    Q["Worker queue (in-process)<br/>inbound → job → outbound · lease 30s"]
    U["Usecases M01–M05 + adapters<br/>SQLite · security · channels · models · MCP"]
    SC["Sidecar Zalo (tùy chọn)<br/>Node + zca-js SEA/bundle · IPC nội bộ"]
    C[("control.sqlite<br/>host_bootstrap · registry · setup")]
    D[("workspaces/&lt;id&gt;/main.sqlite<br/>lead · queue · audit · outbox")]
    SEC["SecretStore<br/>DPAPI / Keychain / file ACL / Vault — chỉ secret_ref"]
    LOG["Logs / backup / healthz<br/>/healthz · metrics queue · backup định kỳ"]
    S --- W & A & Q & U
    S --- SC
    S --> C & D & SEC & LOG
  end
  B <-->|"loopback hoặc HTTPS/WSS qua Tunnel"| T
  T <-->|"HTTPS/WSS"| A
  MSG -->|"webhook (qua Tunnel)"| A
  SC <-->|"QR login + listener/send"| ZALO
```

- **Không cần Desktop** để cài, chạy hay setup. `apps/desktop` chỉ là vỏ tùy chọn/legacy, không nằm trong bản cài mặc định.
- `9bizd` bind loopback `127.0.0.1:8787` mặc định. Muốn remote: dùng Tunnel/reverse proxy có TLS; hoặc cấu hình listen nội bộ tường minh (không tự mở `0.0.0.0`).
- Một binary gồm: HTTP/WS server, asset web nhúng, usecases, adapters SQLite/security/fake hoặc thật, worker in-process. Có thể chạy worker riêng (`9bizd worker`) khi cần cô lập.
- **Zalo cá nhân không có webhook/OA:** core giao tiếp với **sidecar zca-js** qua IPC nội bộ; sidecar giữ QR login + listener + gửi tin, không truy cập DB. Sidecar là gói ký tùy chọn tải khi Owner bật kênh Zalo (hoặc bundle sẵn trong bản phát hành nếu chấp nhận kích thước).
- **Setup luôn qua web:** `http://127.0.0.1:8787/` (hoặc link Tunnel) mở wizard nếu chưa có Owner.

### 1.4 Một binary `9bizd`

| Thành phần | Nội dung |
|---|---|
| Web nhúng | `npm run build:web` → `apps/web/dist` → nhúng qua `build.rs`/`rust-embed`; chạy binary trên máy không có repo/dist vẫn mở web; CI kiểm hash asset |
| API / WSS / setup | Giữ 12 route `/v1` + WSS `/v1/events`; thêm `/setup/*`, `/healthz`, fallback SPA; cookie/CSRF/Origin/rate limit như SAD |
| Worker in-process | Queue nhận/gửi tin chạy trong tiến trình `9bizd`; có thể chạy riêng `9bizd worker`; không giữ transaction khi gọi model/Zalo |
| CLI & service nền | `run` · `setup-url` · `status` · `worker` · `demo` · `mcp-catalog`; service systemd user / LaunchAgent / Windows Task; `9bizd setup-url` in setup link mới khi token hết hạn |
| Cấu hình | File cấu hình cục bộ + biến môi trường; mặc định loopback; cấu hình kênh/AI có thể để trống lúc setup, làm sau trên web |

### 1.5 Build, đóng gói & phát hành

Pipeline:

```text
npm run build:web → apps/web/dist
  → build.rs / rust-embed nhúng asset (CI kiểm hash)
  → cargo build --release --locked -p ninebiz-server → target/release/9bizd
  → scripts/release/build.mjs đóng gói tar.gz/.zip theo OS/arch
  → manifest.json + SHA256SUMS + .sig Ed25519 + release channel (stable/beta)
```

- **Tin cậy chuỗi cung ứng:** `manifest.json` gồm version, channel, OS/arch, hash, chữ ký, URL. Installer xác minh checksum + chữ ký trước khi giải nén; sai thì dừng, không ghi đè bản đang chạy; rollback về `releases/<version>` trước.
- **Sidecar Zalo:** `sidecars/zalo` (Node + `zca-js` pin version) đóng gói SEA/bundle → `9biz-zalo-sidecar-<os>-<arch>` + hash + ký; chỉ tải khi Owner bật kênh Zalo; không cần cài Node trên máy đích; core không import Node.
- **CI gate:** `cargo test --workspace` · `npm run test:ci` (test web + check-structure) · kiểm asset hash nhúng · validate manifest/release · test cài trên VM sạch (Linux/macOS/Windows) trước khi phát hành.

### 1.6 Lệnh cài một dòng & installer

**Lệnh đề xuất (chưa phát hành):**

```bash
# macOS / Linux / WSL
curl -fsSL https://get.9biz.ai | sh
```

```powershell
# Windows PowerShell
irm https://get.9biz.ai/install.ps1 | iex
```

**8 bước installer an toàn & idempotent:**

1. Phát hiện OS/arch + kênh phát hành (stable/beta).
2. Tải manifest + artifact + SHA256 + chữ ký.
3. Xác minh hash + chữ ký **trước khi** giải nén (sai ⇒ dừng, không ghi đè bản chạy).
4. Ghi vào `releases/<version>`; đổi `current` atomic.
5. Tạo thư mục dữ liệu/log + ACL hạn chế; không ghi đè dữ liệu người dùng.
6. Cài/refresh service nền: systemd user · LaunchAgent · Windows Scheduled Task.
7. Khởi động + chờ `/healthz`; lỗi ⇒ báo + rollback nếu nâng cấp.
8. In URL web (+ setup link một lần nếu chưa có Owner) rồi thoát 0; **không hỏi, không tự mở browser**.

**Installer LÀM:** tải/verify/cài/service/in URL; idempotent khi chạy lại; giữ dữ liệu; `--dry-run` xem trước; uninstall mặc định giữ dữ liệu (chỉ gỡ service + binary; xóa dữ liệu cần cờ rõ ràng).
**Installer KHÔNG LÀM:** không hỏi cấu hình/onboarding CLI; không tự mở browser; không tạo Owner/Workspace bằng shell; không cài Node/Rust/PostgreSQL; không mở `0.0.0.0`; không tắt TLS; không ghi đè/xóa dữ liệu.

### 1.7 Web setup wizard & setup token

```mermaid
sequenceDiagram
  actor O as Owner
  participant W as Web /setup
  participant S as 9bizd
  participant DB as control.sqlite / workspace DB
  O->>W: Mở /setup#<token> (fragment, không gửi HTTP)
  W->>S: POST /setup/claim {token} + Origin
  S->>DB: kiểm digest/hạn/trạng thái · tạo setup_session
  S-->>W: 200 + cookie setup-only (không phải phiên nhân viên)
  W->>S: POST /setup/complete {workspaceName, ownerEmail, password, timezone}
  S->>DB: TX tạo workspace + Owner Argon2id + audit; vô hiệu token
  S-->>W: 201 → chuyển /login
  W->>O: Dashboard (cấu hình AI/kênh Zalo QR sau)
```

- **Bước 1:** token nằm ở fragment URL (`/setup#<token>`), không gửi qua HTTP request/log/Referer. Server lưu **digest**, hạn **30 phút**, dùng **một lần**, chỉ chấp nhận loopback (hoặc Tunnel + token). Token thiếu/sai: thông báo chung, không lộ chi tiết; rate limit theo IP + token.
- **Bước 2:** tên doanh nghiệp/workspace, email Owner, mật khẩu ≥ 15 ký tự (`domain::identity::validate_new_password`), múi giờ; hiển thị điều khoản/độ tin cậy.
- **Bước 3 (tùy chọn):** cấu hình AI và kênh (Zalo cá nhân qua QR zca-js, Messenger) — có thể bỏ qua, cấu hình sau trong Dashboard.
- **Bước 4:** hoàn tất trong một transaction: tạo workspace + Owner (Argon2id) + audit; vô hiệu setup token; chuyển `/login`; setup bị khóa sau khi xong.
- **Bảng lỗi & bảo mật setup:**

| Tình huống | Hành vi bắt buộc |
|---|---|
| Token thiếu / sai / không khớp digest | Thông báo chung “link không hợp lệ”; không phân biệt tồn tại; rate limit IP + token |
| Token hết hạn hoặc đã dùng | 410; hướng dẫn chạy `9bizd setup-url` (chỉ local khi chưa có Owner) |
| Hai tab cùng claim/complete | `BEGIN IMMEDIATE` + điều kiện trạng thái: chỉ một giao dịch thắng; tab sau 409/410 |
| Origin lạ / thiếu CSRF / không phải loopback | 403; chỉ loopback hoặc Tunnel + token; không mở `/setup` công khai Internet |
| Setup đã hoàn tất | `/setup` bị khóa; không endpoint tạo Owner ẩn danh; đăng nhập qua `/login` |
| Mật khẩu yếu | Từ chối theo policy ≥ 15 ký tự; thông báo gọn |
| DB lỗi giữa complete | Rollback toàn bộ; token chưa bị đánh dấu dùng thì retry được; không tạo Owner dở |
| Log/lỗi trả về | Không log token, digest, mật khẩu, cookie setup; mã lỗi ổn định, audit đã lọc |

- **Schema bổ sung (đề xuất):** control DB thêm `setup_token` (digest, expires_at, used_at, state) + `setup_session` ngắn hạn; workspace tạo mới khi complete. Không sửa `0001`.
- **Ranh giới trách nhiệm:** installer = đưa daemon lên và in link; usecase setup Rust = kiểm token, tạo Owner/Workspace trong một transaction, audit, vô hiệu token.

### 1.8 Webapp là giao diện chính

| Màn hình | Nội dung chính |
|---|---|
| `SetupWizard` | `/setup#<token>`; claim → Workspace/Owner → tùy chọn AI & kênh → `/login`; lỗi token gọn |
| `Login` | Email + mật khẩu; cookie phiên HttpOnly; CSRF token cho mutation |
| `Dashboard` | Lead, lời mời, khóa/mở thành viên, agent & policy, trạng thái hệ thống; WSS `/v1/events` + tải bù `/v1/changes` |
| `ZaloConnect` | Hiển thị QR zca-js qua SSE/WSS ngắn hạn; trạng thái sidecar/tài khoản/session; logout/revoke xóa credentials |
| `Queue / Ops` | Độ sâu queue theo trạng thái, tuổi job cũ nhất, lane đang chạy, DLQ/resubmit có audit, `unknown_send` chờ đối soát |
| `Join / Mobile` | `/join` nhận lời mời một lần; mobile browser qua Tunnel HTTPS; không cần cài app/desktop |

- **Đồng bộ:** WSS `/v1/events` phát `Change` đã lọc quyền; client đọc `/v1/changes` đến hết cursor rồi mới cập nhật UI; mất kết nối → `sync.required`.
- **Desktop:** `apps/desktop` nếu còn chỉ là vỏ mở URL web, nằm sau cờ optional/legacy, không nằm trong `default-members`/CI bắt buộc.

### 1.9 Cây nguồn đích webapp-first

```text
9BizAi/
├─ apps/
│  ├─ server/                  # 9bizd: HTTP/WS + CLI + worker in-process
│  │  └─ src/{main,http,setup,channels,assets}.rs
│  ├─ web/                     # GIAO DIỆN CHÍNH (Owner + nhân viên, mobile browser)
│  │  └─ src/{App,JoinScreen,LoginScreen,SetupWizard,Dashboard,ZaloConnect,client}.tsx/ts
│  ├─ desktop/                 # TÙY CHỌN / legacy: không build/không cài mặc định
│  └─ tunnel/                  # tùy chọn truy cập từ xa
├─ sidecars/
│  └─ zalo/                    # (mới) Node + zca-js đóng gói SEA/bundle
│     ├─ package.json          # zca-js 2.x (pin version), build SEA
│     └─ src/bridge.ts         # QR login, listener, send, IPC NDJSON với 9bizd
├─ crates/                     # giữ 4 tầng: domain, ports, usecases, adapters
│  ├─ domain/src/messaging.rs  # (mới) MessageEnvelope, JobState, DeliveryState, QueuePolicy
│  ├─ ports/src/queue.rs       # (mới) QueueStore: enqueue/claim/renew/complete/fail/release/resubmit
│  ├─ usecases/src/            # setup.rs · channel_worker.rs · zalo_connect.rs (mới)
│  └─ adapters/src/
│     ├─ sqlite/{queue,worker,setup}.rs     # lease, DLQ, setup_token/session
│     └─ channels/             # zalo_personal (IPC sidecar), messenger, website, fake
├─ scripts/install/            # (mới) install.sh / install.ps1; chỉ cài + in URL
├─ scripts/release/ + packaging/  # (mới) manifest.json, SHA256SUMS, .sig Ed25519
├─ migrations/                 # control/0002, workspace/0002 (giữ 0001 khớp byte SAD)
├─ plugins/                    # zalo-personal-v1.json (mới); agents/ giữ nguyên
└─ docs/                       # sad/, architecture/, rd/
```

### 1.10 Tác động SAD — Webapp-first & lộ trình P0

| Hạng mục SAD | Trước đây (desktop-first) | Sau thay đổi (webapp-first) | Giữ nguyên |
|---|---|---|---|
| Cài đặt & gói | MSI/WebView2, desktop service, UI trong desktop | Một lệnh install-only, `9bizd` binary ký + service nền, web nhúng | Không cần Node/Rust/DB server trên máy đích |
| Setup & Owner | Onboarding trong desktop tạo Owner | Web wizard `/setup#<token>` một lần, usecase setup Rust | M01 quyền, Argon2id, audit, setup bị khóa sau xong |
| API & bảo mật | 12 route `/v1` + WSS `/v1/events` | Thêm `/setup/*`, `/healthz`; cập nhật OpenAPI | Cookie/CSRF/Origin/rate limit; no anonymous Owner |
| Giao diện | Desktop là sản phẩm chính | Webapp + mobile browser qua Tunnel; desktop optional/legacy | WSS change lọc quyền; cursor `sync.required` |
| Kiểm chứng QA | Mở Desktop, test 4G | VM sạch → một lệnh → web setup → reboot vẫn chạy; token 410 | Hai workspace không lẫn; không log secret/PII |
| Hợp đồng | SAD/Sprint-0/QA-EVIDENCE theo desktop | Cập nhật SAD §cài đặt/setup/API/QA; R-08 | `migrations 0001` khớp byte; OpenAPI là nguồn chuẩn |

**Lộ trình P0:** R-01 (nhúng web + hash asset) → R-06 (desktop optional/không default-members) → R-02 (installer POSIX/PowerShell + manifest/SHA/sig) → R-03 (web setup wizard + token một lần); R-08 cập nhật SAD/OpenAPI/contracts song song.
**Bằng chứng P0:** VM sạch không Node/Rust/PostgreSQL → chạy một lệnh → in URL → web setup từ browser (và điện thoại qua Tunnel) → reboot dịch vụ tự lên → mở setup lần hai bị khóa; token hết hạn/dùng lại 410; đóng browser không ảnh hưởng; cài lại giữ dữ liệu.

## 2. Vấn đề 2 — Queue worker bền vững & Zalo cá nhân zca-js

### 2.1 Yêu cầu & ràng buộc

1. **Nhận nhanh, lưu trước khi ack nội bộ:** với webhook phải trả 2xx trong khoảng 1–2 giây sau khi xác minh + ghi DB; với **Zalo cá nhân (zca-js)** sidecar chuyển event vào inbox bền vững trước khi worker xử lý, chỉ ack nội bộ sau commit. Mọi xử lý AI/chậm diễn ra nền.
2. **Đúng thứ tự trong một hội thoại** (`lane_key`), **song song giữa các hội thoại/khách khác nhau**; không để một khách spam làm nghẽn cả doanh nghiệp.
3. **Bền vững khi crash/restart:** job đã nhận không mất; lease hết hạn được thu hồi; kết quả ghi nhận idempotent.
4. **Không giữ transaction DB khi gọi model/HTTP/LLM/Zalo;** mọi điểm gửi ra ngoài đi qua trạng thái `sending` đã commit.
5. **At-least-once + dedupe:** webhook trùng, zca-js `msgId` trùng, worker chạy lại, retry gửi đều không tạo tin thứ hai hoặc cuộc gọi công cụ thứ hai.
6. **Unknown phải đối soát:** commit SENDING trước khi gửi; kết quả `Accepted/Failed/Unknown`; `Unknown` chặn lane đến khi reconcile, không gửi lại mù.
7. **Zalo không gửi lại tin khi listener offline** ⇒ phải giữ dịch vụ chạy liên tục, reconnect có backoff, ghi nhận gap và cảnh báo; không tuyên bố “không bao giờ mất tin”.

### 2.2 Bằng chứng queue từ OpenClaw & Orca

| Hệ | Bằng chứng / cơ chế | Bài học cho 9BIZ |
|---|---|---|
| **OpenClaw** | Session queue tuần tự trong một hội thoại, song song giữa các session; durable ingress queue (nhận event, append retry `[0,100,300ms]`, poll 1s, ack sau khi lưu); outbound debounce 500–800ms cùng người/lane, followup tuần tự, collect tùy chọn; tách cron/background pool khỏi capacity trả lời khách; ingress webhook trả 2xx sau khi lưu bền vững; `zalouser` dùng `eventId = data.msgId`, `laneKey = direct:<uidFrom> | group:<idTo>` | Durable inbox + lane per conversation + outbound action với receipt/đối soát; tách background pool; queue theo hội thoại |
| **Orca** | Cloud-first cho connector đám mây: máy chủ động nối ra ngoài, không mở cổng vào máy; yêu cầu chờ tới ~1 ngày khi máy offline rồi chạy khi máy trở lại; durable push queue + local reply queue; connector relay edge dùng Durable Objects SQLite cho socket/state ngắn hạn + Hyperdrive tới PostgreSQL; local desktop dùng `node:sqlite` (WAL, checkpoint, harden); pairing một lần, grant có hạn, thu hồi đóng phiên | Mô hình relay outbound cho Local sau NAT; tách state ngắn hạn khỏi DB bền vững; không tin cấu hình phía client |

**Kết luận:** dùng durable inbox + lane per conversation + outbound delivery; không dùng queue chỉ trong RAM; mỗi hội thoại một job; các hội thoại khác chạy song song; `Unknown` chặn lane.

### 2.3 Zalo cá nhân — `zca-js` + QR login (không Zalo OA)

#### 2.3.1 Quyết định kênh

- **Không dùng Zalo OA:** không OA access token/refresh token/OA secret; không webhook URL công khai cho Zalo; không `getUpdates` polling; không mô hình OA account ↔ connection/OA A-B; không dùng `extensions/zalo` (Zalo Bot API) làm kênh chính.
- **Dùng Zalo cá nhân:** thư viện unofficial **`zca-js`** (pin 2.x; mô phỏng Zalo Web qua trình duyệt), đăng nhập **QR** bằng `zalo.loginQR()`; sidecar Node đóng gói kèm (SEA/bundle) nối core Rust qua IPC nội bộ; credentials (`cookie`, `imei`, `userAgent`) chỉ ở SecretStore.
- **Rủi ro:** Zalo có thể **khóa/ban tài khoản**; unofficial, không có SLA từ Zalo. Chỉ dùng tài khoản doanh nghiệp/cá nhân được phép; hiển thị cảnh báo + yêu cầu xác nhận trước khi bật; không dùng tài khoản cá nhân của nhân viên khi chưa được phép.
- **Giới hạn tự nhiên:** chỉ **một web listener mỗi tài khoản** — mở Zalo Web trên trình duyệt sẽ dừng listener; Zalo không gửi lại tin khi Gateway/listener offline; text chunk tối đa **2000 ký tự**; nhiều tài khoản = nhiều profile/connection độc lập.

#### 2.3.2 Bằng chứng OpenClaw `extensions/zalouser` (zca-js 2.2.0)

| Cơ chế | Bằng chứng |
|---|---|
| Thư viện | `zca-js` **2.2.0** (unofficial, mô phỏng Zalo Web); pin version trong `extensions/zalouser/package.json` |
| Đăng nhập QR | `zalo.loginQR()` callback: **0** QR code/image · **1** đã quét · **2** thông tin tài khoản · **3** mã · **4** credentials (`cookie`, `imei`, `userAgent`) |
| Credentials | Lưu keyed store theo tài khoản/profile; refresh khi thay đổi; không nhúng manifest/log |
| Listener | `api.listener.on("message")` + `start({retryOnClose})`; **chỉ 1 web listener / tài khoản**; mở Zalo Web sẽ dừng listener |
| Ingress / dedupe | Event: `type` (`ThreadType.User`/`Group`), `threadId`, `isSelf`, `data.msgId`, `uidFrom`, `idTo`, `content`/media; `eventId = msgId`; `laneKey = direct:<uidFrom> \| group:<idTo>` |
| Retry / lỗi | Append retry `[0,100,300ms]`, poll 1s; lỗi **401/403 non-retryable** → pause, quét QR lại |
| Offline | Tài liệu OpenClaw ghi rõ **Zalo không gửi lại tin khi Gateway/listener offline** → giữ dịch vụ chạy, ghi gap |
| Chính sách | DM `pairing \| allowlist \| open \| disabled` (mặc định `pairing`); group allowlist + mention gating; text chunk 2000 ký tự |
| Rủi ro | Unofficial — có thể khóa/ban tài khoản; không có SLA; cần cảnh báo + xác nhận |

#### 2.3.3 Luồng QR login & quản lý phiên

1. Owner vào Dashboard → “Kết nối Zalo” → core (`usecases/zalo_connect.rs`) khởi động sidecar profile → gọi `zalo.loginQR()`.
2. Sidecar phát callback: `type 0` (QR code + image data URL), `type 1` (đã quét), `type 2` (thông tin tài khoản), `type 3` (mã), `type 4` (credentials).
3. Core chuyển QR image cho web qua SSE/WSS ngắn hạn (không lưu log, không ghi đĩa công khai); người dùng quét bằng app Zalo.
4. QR hết hạn → tạo lại/abort; thành công → lưu credentials vào **SecretStore** dưới `secret_ref`, không lưu cookie/imei/userAgent trong DB/log/manifest; hiển thị tên tài khoản + cảnh báo rủi ro.
5. **Duy trì phiên:** zca-js có thể refresh cookie/imei/userAgent trong lúc chạy; core/sidecar cập nhật credentials đã mã hóa khi thay đổi (có khóa chống ghi song song). Lỗi xác thực 401/403 hoặc listener đóng do phiên hết hạn ⇒ **pause connection**, báo Owner quét QR lại; job chưa gửi chuyển `superseded`; không retry vô hạn.
6. Nhiều tài khoản = nhiều profile/connection độc lập, không dùng chung cookie. Logout/revoke: gọi logout/stop listener, xóa credentials khỏi SecretStore, hủy job chờ của connection.

#### 2.3.4 Kiến trúc sidecar

```mermaid
flowchart LR
  subgraph Core["9bizd core (Rust)"]
    UC["usecases/zalo_connect.rs<br/>QR state · supervisor · pause/logout/revoke"]
    AD["adapters/channels/zalo_personal.rs<br/>IPC receive/send · map msgId"]
    DB[("Queue DB workspace SQLite<br/>inbound_message · work_job · outbound_action")]
    SEC["SecretStore<br/>chỉ secret_ref / credentials mã hóa"]
  end
  subgraph Sidecar["Sidecar Zalo (Node + zca-js, SEA/bundle)"]
    QR["zalo.loginQR()<br/>callback 0–4"]
    LS["api.listener.on('message') + start({retryOnClose})"]
    SD["api.sendMessage(...)<br/>text ≤ 2000 ký tự"]
    RF["Supervisor & refresh<br/>credentials → SecretStore"]
  end
  UC <-->|"IPC nội bộ NDJSON / JSON-RPC<br/>stdio hoặc loopback + token phiên"| Sidecar
  AD <-->|"event/ack · lệnh send/receipt"| DB
  Core -.-> SEC
  Sidecar <-->|"unofficial · QR login · listener/send"| Zalo["Zalo cá nhân (app/Web)"]
```

- **Ranh giới an toàn:** sidecar **không truy cập DB**, không tự quyết định gửi khách — chỉ thực hiện QR/login/listener/send theo lệnh core. Core giữ queue, quyền, duyệt, audit, SecretStore. Sidecar chạy như tiến trình con do `9bizd` giám sát; crash → supervisor restart có backoff.
- **Gói phát hành:** `sidecars/zalo` (Node + zca-js pin version, đóng gói SEA/bundle) → `9biz-zalo-sidecar-<os>-<arch>` + hash + ký; chỉ tải khi Owner bật kênh Zalo; core không import Node.
- **IPC:** NDJSON hoặc JSON-RPC qua stdio/loopback có token phiên ngắn hạn; core chỉ ack nội bộ sau khi commit inbox.

#### 2.3.5 Policy, nội dung & an toàn

- **DM policy:** `pairing | allowlist | open | disabled` (mặc định `pairing`/allowlist).
- **Group policy:** allowlist nhóm + mention gating.
- **ID số:** dùng `uidFrom`, group id — không dùng tên hiển thị (tên có thể đổi); map người gửi/nhóm → `SessionKey`/`lane_key`; phân quyền workspace vẫn do M01 quyết định.
- **Nội dung:** text chunk ≤ 2000 ký tự; media theo giới hạn kích thước/loại, tải qua job riêng; link media hết hạn cache an toàn hoặc xử lý lỗi.
- **Rate limit:** theo tài khoản Zalo + jitter/backoff; tránh spam và giảm rủi ro khóa tài khoản.
- **Không thu hồi được tin đã gửi;** retry phải qua `Unknown`/reconcile; không gửi lại mù.
- **Vận hành & rủi ro:** theo dõi `sidecar_connected`, `qr_pending`, `session_invalid`, `listener_closed`, `reconnect_count`, tuổi event chờ ghi inbox; tài khoản bị khóa/ban → pause/revoke, báo Owner, không tự tạo tài khoản mới; ghi rõ trong UI/terms đây là tích hợp unofficial.

### 2.4 Mô hình dữ liệu queue (workspace SQLite)

Ba bảng cốt lõi trong `workspaces/<id>/main.sqlite`:

| Bảng | Vai trò | Trường chính | Ràng buộc / trạng thái |
|---|---|---|---|
| `inbound_message` | Sự kiện nhận (webhook hoặc event từ sidecar) | `id`, `connection_id`, `provider_event_id`, `payload_digest`, `session_key`, `lane_key`, `body_ref`, `state`, `attempts`, `available_at`, `lease_token`, `lease_until`, `received_at` | `UNIQUE (connection_id, provider_event_id)`; states `received / queued / done` |
| `work_job` | Đơn vị thực thi theo làn hội thoại | `id`, `lane_key`, `kind`, `state`, `priority`, `attempts`, `available_at`, `dedupe_key`, `lease_token`, `lease_owner`, `lease_until`, `last_error_code` | Partial unique: `UNIQUE(lane_key) WHERE state IN active` (đảm bảo 1 job chủ động/lane); states `queued / claimed / running / waiting_approval / done / dead` |
| `outbound_action` | Lệnh gửi ra kênh, tách khỏi job | `action_id` (ổn định qua retry), `lane_key`, `connection_id`, `target_ref`, `revisions_json`, `content_ref`, `state`, `attempts`, `available_at`, `provider_message_id`, `receipt_ref`, `last_status`, `expires_at` | States `ready / sending / accepted / failed / unknown / superseded`; `Unknown` chặn lane đến reconcile |

**Ghi chú thiết kế:**

- `provider_event_id` với zca-js = `data.msgId`; webhook dùng event id của nhà cung cấp (hoặc digest canonical nếu không có).
- `lane_key` = `direct:<uidFrom>` hoặc `group:<idTo>` cho Zalo; webhook dùng khóa hội thoại tương ứng.
- `target_ref` là đích đã resolve (`threadId` + `ThreadType`), **không do model chọn**.
- `body_ref` là tham chiếu payload/raw đã lưu; không log PII; payload thô giữ theo hạn cần thiết.
- DLQ dùng `work_job.state = dead` (hoặc bảng DLQ tách nếu cần) + audit; resubmit thủ công có audit.
- DDL/migration đề xuất: `workspace/0002_queue.sql`, `control/0002_setup_connection.sql`; **không sửa `0001`**.

### 2.5 Enqueue, claim, lease & phục hồi

**Enqueue (trong cùng giao dịch nhận webhook hoặc event từ sidecar):**

```sql
BEGIN IMMEDIATE;
-- 1) chống trùng webhook / zca-js msgId
INSERT INTO inbound_message (id, connection_id, provider_event_id, payload_digest, session_key, lane_key, body_ref, received_at)
VALUES (?, ?, ?, ?, ?, ?, ?, ?);
-- 2) tạo job nếu là tin mới, chưa bị chặn bởi lane/case
INSERT INTO work_job (id, lane_key, kind, state, priority, available_at, dedupe_key)
VALUES (?, ?, 'inbound_turn', 'queued', ?, ?, ?);
COMMIT;   -- chỉ sau commit mới ack nội bộ sidecar / trả 2xx webhook
```

- Cùng khóa + cùng digest: idempotent, không tạo job mới (webhook trả 200).
- Cùng khóa + khác digest: giữ bản gốc, quarantine bản mới + audit, không ghi đè.
- Transaction chỉ chạm vài dòng, giữ dưới ~50ms; bật `busy_timeout`; **không gọi model/Zalo/HTTP trong transaction**.

**Claim & lease (pseudocode):**

```text
BEGIN IMMEDIATE;
chọn job due (state=queued, available_at <= now)
  ưu tiên (priority, available_at)
  với điều kiện lane chưa có job active (claimed/running/waiting_approval)
SET state=claimed, lease_token=random, lease_owner=worker_id,
    lease_until=now+30s, attempts=attempts+1
COMMIT;

# ngoài transaction:
#   heartbeat renew lease mỗi 10s
#   chạy usecase M03–M05 (model, policy, duyệt, handoff)
#   hoàn tất: UPDATE ... WHERE id=? AND lease_token=?  (fencing)
#   nếu UPDATE khớp 0 dòng ⇒ worker đã mất lease, bỏ kết quả
```

- **Lease 30s · heartbeat 10s**; hết hạn → recovery nhặt lại.
- **Fencing bằng `lease_token`**: mọi update kết quả phải khớp token; khớp 0 dòng = mất quyền, bỏ kết quả.
- **Recovery đúng điểm:** nếu chưa gọi kênh → đưa về `queued` (retry nếu còn attempts); nếu **đã commit `sending`** → chuyển `Unknown`, chờ reconcile, **không tự gửi lại**.
- **Backoff + jitter** khi lỗi tạm thời; hết `max_attempts` → `dead`/DLQ + audit + alert.
- **Waiting approval:** job → `waiting_approval`, lane parked và **nhả lease**; người duyệt trên web → resume đúng revision; không giữ transaction/lease khi chờ người.
- **Không giữ transaction DB khi gọi model/LLM/HTTP/Zalo.**

### 2.6 Công bằng, debounce, backpressure & Unknown

- **Công bằng:** mỗi lane tối đa 1 job chủ động; worker pool đề xuất `min(8, CPU×2)` (cấu hình được); mỗi workspace và mỗi connection Zalo có giới hạn riêng; ưu tiên duyệt/receipt/tin khách trước background; round-robin/aging để một lane spam không chiếm worker liên tục.
- **Debounce 500–800ms** cho cùng người/lane/quyền; giữ danh sách tin gốc; **followup tuần tự** mặc định, collect tùy chọn; không steer giữa nhiều người.
- **Cap 20/lane:** vượt ngưỡng: webhook trả 429/503 cho provider retry; sidecar backpressure + alert hoặc đánh dấu cần người; **không drop tin im lặng**.
- **Background pool riêng** (báo cáo, embedding, đồng bộ CRM) để không chặn trả lời khách.
- **Unknown — không gửi lại mù:**

```text
[commit outbound_action SENDING (action_id)] → [gọi sidecar/Zalo]
  → Accepted → done
  → Failed (chắc chắn chưa gửi) → retry cùng action_id
  → Unknown (timeout/mất IPC/không rõ đã gửi) → chặn lane, reconcile theo action_id/msgId
     · lưu provider_message_id (msgId), receipt_ref, last_status, hạn đối soát
     · audit mọi lần reconcile; không tự retry khi chưa có bằng chứng
```

### 2.7 Bảng lỗi & phục hồi queue

| Tình huống | Hành vi |
|---|---|
| Trùng cùng `(connection, provider_event_id)` + cùng digest | Bỏ qua/idempotent, không tạo inbox/job mới; webhook trả 200 |
| Trùng khóa khác digest | Giữ bản gốc, quarantine bản mới + audit; không ghi đè |
| Crash sau commit inbox, trước khi worker claim | Worker khởi động tiếp tục thấy `queued`; xử lý bình thường |
| Crash khi `claimed/running` (trước khi gửi) | Hết lease ⇒ recovery đưa lại `queued` (nếu còn attempts) hoặc DLQ; job idempotent |
| Crash sau commit `sending`, trước/trong khi gọi Zalo | Không tự gửi lại: hết lease ⇒ `unknown`, chờ reconcile theo `action_id`; chặn lane |
| zca-js lỗi tạm thời / 429 / 5xx | Backoff+jitter, tôn trọng `Retry-After` có trần; giữ thứ tự lane; hết lượt ⇒ DLQ + alert |
| Phiên Zalo hết hạn (401/403) hoặc QR hết hạn | Pause connection, yêu cầu Owner quét QR lại; job chưa gửi `superseded`; không retry vô hạn |
| Listener đóng (mở Zalo Web, mất mạng, sidecar crash) | Supervisor restart sidecar + reconnect backoff; ghi nhận gap; Zalo không gửi lại tin khi offline |
| Tài khoản Zalo bị khóa/ban | Pause/revoke connection, báo Owner, không tự tạo tài khoản mới; audit |
| Worker mất lease nhưng vẫn chạy | Mọi update kèm `lease_token` khớp 0 dòng; bỏ kết quả, không ghi đè |
| Hàng đợi đầy | Webhook 429/503 cho provider retry; listener/sidecar backpressure + alert hoặc policy xếp hàng có kiểm soát; không drop im lặng |
| Khóa tài khoản/revoke quyền giữa chừng | Kiểm lại quyền ở claim/trước gửi; job `superseded`; gửi đã ra ngoài không thu hồi được |
| Poison message | Sau `max_attempts` ⇒ DLQ có `last_error_code` đã lọc; admin xem/resubmit có audit |

### 2.8 Quan sát vận hành & CLI

- **Metrics/health:** độ sâu queue theo trạng thái, tuổi job cũ nhất, số lane đang chạy, tỷ lệ claim/giây, p95 thời gian chờ (tách thời gian chờ người), retries, DLQ, `unknown_send`, lỗi kênh, độ trễ event → inbox commit (webhook/listener); trạng thái sidecar Zalo (`connected`, `qr_pending`, `session_invalid`, `listener_closed`, `reconnect_count`), tuổi event chờ ghi inbox.
- **CLI:** `9bizd status` · `9bizd channels status` · `9bizd queue status --json` · `9bizd queue lanes` · `9bizd queue dlq list` · `resubmit <id>` (audit) · `9bizd queue unknown list` · `reconcile <action_id>`.
- **Alert:** queue lag/tuổi job vượt ngưỡng, DLQ tăng, `unknown_send > 0`, `listener_closed`/`session_invalid`, sidecar restart nhiều lần, 429 liên tục.
- **Health/readiness:** `/healthz` kiểm DB, worker heartbeat, sidecar (nếu bật). Không log token, cookie, nội dung khách hay PII trong metrics/alert.

### 2.9 Cơ chế tích hợp: Hook · Plugin · Webhook · Integration · MCP

#### 2.9.1 Bốn khái niệm

| Khái niệm | Là gì | Chạy ở đâu | Ví dụ |
|---|---|---|---|
| **Hook** | Điểm móc vòng đời: trước hành động (policy) hoặc sau khi giao dịch đã commit (sự kiện) | Trong server/worker theo cơ chế cố định của lõi | Chặn báo giá vượt hạn mức; sau khi tạo lead → outbox |
| **Plugin** | Gói năng lực có manifest, phiên bản, capability; cài vào workspace và được cấp quyền tường minh | Adapter biên dịch sẵn (hiện tại) · WASM/tiến trình riêng (tương lai) | `fake-channel-v1`, `catalog-mcp-v1`, `zalo-personal-v1` |
| **Webhook** | HTTP giữa hệ ngoài và 9BIZ: inbound nhận sự kiện có xác minh; outbound gửi sự kiện có chữ ký | HTTP ingress công khai · worker gửi ra | Messenger/CRM/chatbox/thanh toán gọi vào; 9BIZ gọi CRM khi `lead.created` |
| **Integration** | Kết nối đã cấu hình giữa plugin và hệ ngoài: `secret_ref`, scopes, ánh xạ, cursor | Cấu hình workspace; thực thi qua adapter/worker | Một tài khoản Zalo cá nhân (QR zca-js); một Page Messenger; đồng bộ lead sang Sheets |
| **MCP** | Giao thức tool/resource: 9BIZ vừa là MCP server (`catalog_price`) vừa tiêu thụ MCP server ngoài sau duyệt capability | Server stdio / adapter tool | Tool ghi cần approval; timeout/giới hạn output; secret ở server |
| **SecretStore** | Kho bí mật; DB chỉ lưu `secret_ref` | DPAPI/Keychain/file ACL/Vault | Credentials Zalo (`cookie`, `imei`, `userAgent`), token OAuth, webhook secret |

**Quan hệ:** Integration dùng Plugin để nói chuyện với dịch vụ ngoài; Webhook là một transport của Integration/Kênh (trừ Zalo cá nhân dùng sidecar qua IPC); Hook là điểm gọi vào Plugin/adapter hoặc phát sự kiện ra Webhook.

#### 2.9.2 Hook — ba bề mặt tách biệt

1. **Pre-action policy hook:** chạy trước hành động (ví dụ chặn báo giá vượt hạn mức, chặn gửi khi thiếu quyền). Guard bảo mật đặt `onError: deny` (fail-closed); timeout ≤ 20ms; hỗ trợ `observeOnly`; thứ tự `(priority, plugin_id)`; chỉ handler biên dịch sẵn/WASM có capability — không JS/TS tùy ý. Kiểm quyền như mọi luồng.
2. **After-commit event hook / outbox:** ghi nghiệp vụ + audit + `change_log` + `outbox` trong cùng giao dịch; worker chỉ đọc outbox đã commit; retry/DLQ; không giữ transaction khi gọi ngoài; không rollback được giao dịch đã commit; hook không được ghi đè bảng nghiệp vụ; chống đệ quy; timeout worker hook ≤ 2s; delivery chờ bị hủy khi revoke → `superseded`.
3. **Webhook HTTP công khai:** ingress `/hooks/{provider}/{connection_ref}` hoặc outbound subscription; verify/scrub, không tin payload; webhook là transport, không phải “hook chạy mã”.

**Hook binding (đề xuất):** `hook_binding(priority, filter, enabled, onError, timeoutMs, observeOnly, capability)`. Hook/webhook không được miễn kiểm quyền.

#### 2.9.3 Plugin — manifest, vòng đời, mức tin cậy

- **Manifest hiện tại:** `plugins/<id>.json` chỉ 4 khóa `id`, `kind`, `revision`, `capabilities`; `deny_unknown_fields`; không trường thừa/bí mật. Tương lai (theo Orca/OpenClaw): `apiVersion`/`engines`, `execution`, `activation`, `consent fingerprint`, JSON Schema + CLI validate.
- **Mức tin cậy / execution:** built-in adapter Rust tin cậy; plugin ngoài chạy WASM hoặc tiến trình riêng, không native in-process. Profile tham khảo Orca: `data` (theme/translation, không code) → `declarative` → `sandboxed-ui` → `trusted-worker` (process riêng, timeout, `onError pass/deny`).
- **Vòng đời:** cài → grant capability → chạy; nâng revision xin thêm quyền phải duyệt lại, bản cũ tiếp tục chạy đến khi duyệt; rollback; kill switch; content hash/artifact verification; gỡ plugin → ngừng phân phát, chặn gọi mới, delivery chờ `superseded`, xóa `secret_ref` theo chính sách, giữ audit.
- **Channel plugin:** `receive / online / send / reconcile`; đề xuất thêm `resolveTarget`, `describeCapabilities`, `messageSchema`. Core sở hữu shared draft/approval/delivery; plugin kênh **không tự tạo tool gửi riêng**.
- **Zalo cá nhân:** plugin `zalo-personal-v1`, adapter `zalo_personal` gọi sidecar zca-js qua IPC; `zalo_connect` giữ QR login, supervisor, pause/logout; credentials chỉ trong SecretStore.
- **Quyền hiệu lực:** `plugin enabled ∩ capability khai báo ∩ grant workspace ∩ agent/kết nối được phép ∩ hạn grant`.

#### 2.9.4 Webhook inbound/outbound & SecretStore

**Inbound (`POST /hooks/{provider}/{connection_ref}`):**

- `connection_ref` là mã mờ ngẫu nhiên, không chứa secret/workspace_id; tra sổ route → workspace/provider/trạng thái; **không nhận workspace từ payload**.
- Xác minh HMAC/chữ ký theo provider + timestamp + nonce; JSON ≤ 1 MiB; rate limit theo `connection_ref` + IP.
- Ghi `webhook_inbox` (connection_id, provider_event_id, payload_digest, raw_ref, state) trong transaction; cùng khóa cùng digest → 200 idempotent; khác digest → quarantine + audit, trả 409/202; lỗi DB → 503 để provider retry.
- Chỉ trả 2xx **sau commit**; worker normalize → `Channel`/`Ingest`; dùng lại khóa khử trùng để an toàn khi chạy lại sau crash; sai chữ ký 401/403 gọn, không lộ workspace.
- **Zalo cá nhân không dùng mục này** — không có HTTP callback từ Zalo.

**Outbound:**

- Subscription qua API quản trị (session + CSRF): URL HTTPS, `event_types`, `secret_ref`, trạng thái active/paused/revoked.
- Envelope JSON: `v`, `eventId`, `workspaceId`, `type`, `occurredAt`, `revision`, `data`; header `X-9Biz-Event`, `X-9Biz-Event-Id`, `X-9Biz-Timestamp`, `X-9Biz-Signature: v1=hex hmac-sha256(secret, timestamp + "." + rawBody)`.
- Bên nhận verify chữ ký trên raw body, timestamp trong biên độ, dedupe `eventId`; thứ tự gửi không bảo đảm.
- Retry: timeout kết nối/đọc (ví dụ 10s); 2xx = delivered; 408/425/429/5xx = exponential backoff + jitter (tôn trọng Retry-After có trần); 3xx không tự follow; 4xx khác = DLQ. DLQ tách khỏi retry tự động; replay thủ công có audit.
- SSRF guard: chỉ HTTPS (trừ allowlist dev rõ ràng), chặn IP private/loopback/link-local/metadata, DNS re-resolve lúc gửi, khóa IP đích, cấm redirect, không credential trong URL, giới hạn kích thước/độ sâu response.
- Cô lập tài nguyên: giới hạn đồng thời/rate theo workspace + subscription; lease/fencing chống gửi trùng; crash `delivering` quá hạn → reconcile/retry theo `eventId`; revoke → delivery chờ `superseded`.

**SecretStore:** DB chỉ lưu `secret_ref`; secret thật ở DPAPI/Keychain/file ACL/Vault; không có trong manifest/log/URL/prompt/payload webhook; rotate/delete khi revoke; không echo giá trị bí mật trong lỗi.

#### 2.9.5 Bảng tích hợp thực tế & MCP hai chiều

| Tích hợp | Inbound | Outbound / tool | Lưu ý |
|---|---|---|---|
| Zalo cá nhân (zca-js) | Sidecar listener → IPC (không webhook) | zca-js `sendMessage` qua sidecar; ≤ 2000 ký tự | Unofficial, QR login, SecretStore, rate limit, rủi ro ban |
| Facebook Messenger | Webhook Page có chữ ký + challenge hub | Send API theo Page | Tách Page/người gửi; không dùng phiên web nhân viên làm danh tính khách |
| Chatbox website | Widget gửi event bằng mã website + phiên khách riêng | Trả lời trong widget | Không tái dùng cookie nhân viên; chỉ trả dữ liệu của chính khách |
| Google Sheets / CRM ngoài | Poll/webhook thay đổi | Đẩy lead/ghi chú theo field mapping | Chống lặp theo `external_id` + cursor; xung đột dừng và báo, không ghi đè mù |
| Thanh toán / đơn | Webhook inbound xác minh chữ ký, lưu inbox, ingest đơn | Cập nhật CRM/order | Không bao giờ đánh dấu đã thanh toán từ lời LLM; chỉ từ sự kiện đã xác minh |
| Automation ra ngoài | — | Webhook outbound khi `lead.created`… | Ký HMAC, retry/DLQ, SSRF guard, lease/fencing |
| MCP | Nhận MCP client gọi `catalog_price` (stdio, read-only) | Tiêu thụ MCP server ngoài sau duyệt capability | Tool ghi cần approval; timeout/giới hạn output; secret ở server |

- **MCP hiện có:** `9bizd mcp-catalog` chạy stdio, phơi đúng một tool đọc giá `catalog_price`; read-only; stdout chỉ JSON-RPC; capability `catalog.read` trong manifest plugin.
- **MCP mở rộng (đề xuất):** inventory theo workspace/host, `mcp_grant` theo agent/connection, secret_ref server-side; import tool sau duyệt capability; tool ghi cần approval; thu hồi ẩn tool + hủy phiên.
- **Relay outbound cho Local sau NAT (bổ sung sau đối chiếu Orca/OpenClaw):** máy chủ động kết nối ra relay, không mở cổng vào máy; relay nhận webhook (có thể verify ở biên), xếp hàng envelope đã scrub + grant theo call/run; local kéo về qua kênh xác thực; pairing code một lần, grant có hạn, thu hồi đóng phiên. Song song topology direct `/hooks/{provider}/{connection_ref}` sau Tunnel.

#### 2.9.6 Bảng dữ liệu & API tích hợp đề xuất

| Bảng / API | Nội dung |
|---|---|
| `connection` | `id`, `provider`, `label`, `secret_ref`, scopes, `state (active\|paused\|revoked\|error)`, `route_epoch` |
| `webhook_inbox` | `id, connection_id, provider_event_id, payload_digest, raw_ref, state, received_at, processed_at` |
| `outbox_delivery` | `event_id, subscriber, state, attempts, next_attempt_at, lease_until, last_status, updated_at` |
| `outbound_subscription` | `id, url, secret_ref, event_types_json, state, created_by, created_at` |
| `hook_binding` / `plugin_installation` / `plugin_grant` | Binding hook có kiểu; cài plugin + capability grant theo workspace; consent/update access growth |
| `integration_cursor(connection_id, stream, cursor, updated_at)` | Đồng bộ theo lô có khóa/lease; không dùng thời gian thiết bị ngoài làm thứ tự |
| API quản trị | `GET/POST /v1/plugins`, `/v1/connections`, `/v1/hooks`, `/v1/webhooks/subscriptions`, `POST .../{id}/rotate-secret`, `.../replay` (session + CSRF; audit); ingress `POST /hooks/{provider}/{connection_ref}` (+ challenge) công khai qua xác minh provider, không cookie/CSRF nhân viên |

### 2.10 Tác động SAD & lộ trình P1 (R-04, R-05)

| Hạng mục SAD | Thay đổi | Giữ nguyên |
|---|---|---|
| Kênh & quyền (§46/47) | Zalo cá nhân zca-js QR (unofficial), sidecar IPC, profile connection, SecretStore credentials, pause/revoke/logout, cảnh báo rủi ro + đồng ý | M01 quyền, SessionKey/lane, không tin payload, audit; webhook chỉ kênh khác |
| Dữ liệu | Workspace 0002: `inbound_message`, `work_job`, `outbound_action`; control 0002: connection/setup_token/session | `migrations 0001` khớp byte SAD; tách DB từng workspace; outbox/change_log |
| Gửi & đối soát | Outbound `action_id` bền, lane park/reconcile, `unknown` chặn lane; sidecar không tự quyết định gửi | Receipt Accepted/Failed/Unknown; không thu hồi tin đã gửi; idempotency |
| API & vận hành | API QR/trạng thái/logout, queue/ops, `/healthz`; metrics/CLI queue | Cookie/CSRF/Origin/rate limit; WSS change lọc quyền; no-store |

- **R-04 Queue schema + worker SQLite:** `domain/messaging.rs`, `ports/queue.rs`, `sqlite/{queue,worker}.rs`, `usecases/channel_worker.rs`. Tiêu chí xong: duplicate webhook/zca-js msgId = 1 tin; claim 1 job/lane; crash lease phục hồi; `Unknown` chặn lane; DLQ + audit; test tải giả lập.
- **R-05 Zalo cá nhân (zca-js sidecar):** `sidecars/zalo`, `channels/zalo_personal.rs`, `usecases/zalo_connect.rs`, `http/channels.rs`, connection tables. Tiêu chí xong: QR hiển thị web + quét thành công; credentials chỉ SecretStore; listener đẩy event vào inbox bền vững; nhiều người nhắn giữ thứ tự lane; QR hết hạn/401 → pause + re-login; logout/revoke xóa credentials; cảnh báo rủi ro hiển thị trước khi bật.
- **Test P1:** 100 hội thoại đồng thời × 10 tin/khách giữ thứ tự lane; trùng `msgId` ⇒ 1 tin; kill worker/sidecar giữa xử lý ⇒ resume; `Unknown` chặn lane + reconcile; DLQ có audit; hai workspace không lẫn dữ liệu.
- **Nguyên tắc:** không mô tả Zalo OA/webhook; không lưu credentials ngoài SecretStore; không ack trước commit; không gửi lại khi `Unknown`; không drop tin im lặng.

## 3. Vấn đề 3 — Dữ liệu: SQLite trước, PostgreSQL khi cần

### 3.1 Câu hỏi & ràng buộc SAD

- **Hiện trạng:** `control.sqlite` cấp máy (`host_bootstrap`, `registry`, `hostname`; sau này `setup_token/session` + `connection` route) và `workspaces/<id>/main.sqlite` mỗi doanh nghiệp một DB (`member`, `lead`, `change_log`, `crm_inbox`…). Mỗi workspace một DB riêng để cô lập dữ liệu, dễ backup/khôi phục/xóa; **không dùng chung SQLite nhiều tenant**.
- **Ràng buộc:** `migrations 0001` khớp byte SAD; mọi ghi nghiệp vụ + audit + outbox trong một transaction; không giữ transaction khi gọi model/HTTP/Zalo; cài một lệnh không kéo theo PostgreSQL; nhưng phải có đường nâng cấp khi nhiều worker/máy cùng ghi, cần HA/PITR hoặc analytics lớn.
- **Câu hỏi cần chốt:** một DB cho mọi nơi hay tách SQLite local + PostgreSQL cloud? Ranh giới “đủ dùng SQLite” và “phải chuyển PostgreSQL”? SQLite có chịu được nhiều người nhắn Zalo cùng lúc không? Nâng cấp lên PostgreSQL giữ nguyên mã workspace/store ports thế nào? Backup/restore/HA/PITR/test tương đương ra sao?

### 3.2 Bằng chứng OpenClaw

- **SQLite mặc định** cho state/session/transcript (WAL), worker DB; phù hợp cài đặt local, một tiến trình/một máy, không cần cài thêm DB server.
- **PostgreSQL 16–19 tùy chọn** cho 5 nhóm store: `state`, `agent`, `workboard`, `logbook`, `team-reports`. Có thể **trộn engine** (một số store SQLite, một số PostgreSQL).
- **Không tự fallback** SQLite↔PostgreSQL; không thêm failover/replication/several active gateways.
- **Anchor SQLite, cache, file local vẫn ở máy** dù bật PostgreSQL — giảm phụ thuộc mạng.
- **Connection budget ~40 cho ≤13 agent**; pooler ở **session mode**, không transaction mode (giữ session state).
- Kết luận: SQLite cho single-user/embedded/offline; PostgreSQL cho multi-writer/HA/cloud.

### 3.3 Bằng chứng Orca

- **PostgreSQL production ở cloud** cho cloud relay/push gateway; SQLite cho test/local relay.
- **Local desktop dùng `node:sqlite`** (`DatabaseSync`) với WAL, checkpoint, harden — state cục bộ trên máy, không phụ thuộc cloud để chạy.
- **Relay edge dùng Durable Objects SQLite** cho socket/state ngắn hạn + **Hyperdrive** tới PostgreSQL — tách state ngắn hạn khỏi dữ liệu bền vững.
- **Connector cloud-first:** máy chủ động kéo việc ra ngoài, không mở cổng vào máy; máy tắt/ngủ yêu cầu chờ tới ~1 ngày rồi chạy khi máy trở lại.
- Cùng kết luận với OpenClaw: DB chọn theo “chỗ đứng” (máy cá nhân / cloud / edge), không theo cảm tính; đường nâng cấp tường minh, không tự động trộn dữ liệu hai engine.

### 3.4 Ma trận quyết định SQLite vs PostgreSQL

| Tiêu chí | SQLite | PostgreSQL |
|---|---|---|
| Vị trí triển khai | Embedded trong tiến trình, một máy, một file DB/workspace; không cài server | DB server hoặc managed service; nhiều máy/worker kết nối qua mạng |
| Đồng thời / ghi | Một writer tuần tự (WAL cho đọc song song); write tx phải ngắn, `BEGIN IMMEDIATE` + `busy_timeout` | Nhiều writer song song (MVCC, row lock); phù hợp nhiều worker/máy cùng ghi |
| HA / PITR / scale | Không HA sẵn; backup/khôi phục bằng file/backup API/checkpoint; phù hợp một máy + backup định kỳ | Streaming replication, PITR, managed HA, scale đọc; cần vận hành chuyên nghiệp |
| Dữ liệu lớn / analytics | Tốt cho dữ liệu vừa/nhỏ theo workspace; analytics nặng, quét lớn kém hơn | Dữ liệu lớn, index/partition/analytics tốt; nhiều công cụ BI/ETL |
| Vận hành & backup | Zero-admin: file DB + checkpoint/backup, ACL file; không cần cài thêm gì | Cần cài/nâng cấp, monitor, backup, TLS, user/quyền, connection pool |
| Độ trễ & đơn giản | Rất thấp (local); đơn giản, dễ test, cài một lệnh | Phụ thuộc mạng nhưng ổn định; tách được DB khỏi app, hợp server/VPS |
| Phù hợp 9BIZ | Mặc định cho bản local: từng workspace một DB, cài một lệnh, sửa được bằng backup/restore | Đường nâng cấp khi nhiều worker/máy cùng ghi, cần HA/PITR, analytics lớn hay vận hành tập trung |

### 3.5 Quyết định D4 cho 9BIZ.AI

1. **SQLite mặc định:** mỗi workspace một `main.sqlite` + `control.sqlite` cấp máy; WAL, `busy_timeout`, `BEGIN IMMEDIATE`; backup = file/checkpoint; cài một lệnh không cần DB server; đủ cho một máy, một Owner/đội nhỏ.
2. **PostgreSQL khi trigger đo được:** nhiều worker/máy cùng ghi một workspace; cần HA/PITR/backup tập trung; dữ liệu lớn/analytics; vận hành nhiều workspace trên server. Bật tường minh, không nằm trong installer mặc định.
3. **Không làm:** không dùng chung một SQLite cho nhiều tenant/workspace; không bắt máy local cài PostgreSQL; không tự fallback hay đồng bộ hai engine; không để SQL dialect rò vào domain/usecases (chỉ adapters biết).

> Tiêu chí chọn: “Một máy, một lệnh, dữ liệu theo workspace” → SQLite. “Nhiều writer/máy, HA/PITR, analytics, vận hành tập trung” → PostgreSQL. Có trigger đo được mới chuyển.

### 3.6 Vận hành SQLite đúng cách

- **Cấu hình:** mỗi workspace một `main.sqlite`; `control.sqlite` riêng cấp máy; WAL mode; `foreign_keys = ON`; `synchronous = NORMAL/FULL`; `busy_timeout` hợp lý (ví dụ 5s); `BEGIN IMMEDIATE` cho ghi; file ACL hạn chế; **không đặt DB trên network FS (SMB/NFS)**; checkpoint định kỳ; theo dõi kích thước WAL; không mở DB bằng nhiều tiến trình ghi đồng thời ngoài thiết kế.
- **Giao dịch:** write tx ngắn (< ~50ms), chỉ chạm vài dòng, commit rồi mới ack; không giữ transaction khi gọi model/LLM/HTTP/Zalo; không để webhook handler/sidecar chờ worker giữ khóa lâu.
- **Backup:** dùng SQLite backup API hoặc checkpoint + copy an toàn khi không có writer; backup theo workspace; diễn tập restore định kỳ; kiểm tra migration version sau restore.
- **Điều tối kỵ:** write transaction dài, gọi mạng trong transaction, đặt DB trên network FS, copy file backup khi đang ghi, dùng chung một SQLite cho nhiều tenant.

### 3.7 Đường nâng cấp PostgreSQL

1. **Store ports:** giữ nguyên trait `Store`/`QueueStore`; domain + usecases không đổi.
2. **Adapter PostgreSQL:** hiện thực cùng trait; SQL dialect nằm trong adapter.
3. **Migration parity:** cùng logic schema cho SQLite/PostgreSQL; giữ `0001` cho bản hiện có; migration mới cho PG tương ứng.
4. **Cùng bộ test:** queue/cursor/idempotency/`Unknown` chạy xanh trên cả hai engine.
5. **Vận hành & HA:** backup/PITR, pooler session mode nếu cần session state, connection budget theo số worker, monitor lock/wal/`pg_stat`, diễn tập restore; bật tường minh, không tự fallback.
6. **Cô lập:** mỗi workspace một database/schema theo SAD; không dùng chung bảng trộn tenant; backup/restore theo workspace.
7. **Không cross-DB transaction:** không giả định transaction xuyên `control.sqlite` và workspace DB; giữ outbox/queue trong từng workspace; retry/idempotency xử lý phần ngoài.

### 3.8 Tác động SAD & contracts khi đổi DB

| Hạng mục | Thay đổi gì | Giữ nguyên |
|---|---|---|
| SAD · dữ liệu/lưu trữ | Bổ sung D4: SQLite mặc định local; PostgreSQL khi multi-writer/HA/PITR/analytics; không chung SQLite nhiều tenant | Mỗi workspace một DB; control vs workspace; không cross-DB tx; ACL file/bí mật |
| Contracts & migration | Thêm migration `0002` cho queue/setup/connection; DDL PostgreSQL tương ứng; cập nhật contract test | `migrations 0001` khớp byte SAD; schema logic tương đương; versioning rõ ràng |
| Ports / adapters | Thêm adapter PostgreSQL hiện thực cùng Store/QueueStore; SQL dialect trong adapter | Domain/usecases không biết SQL; ports là hợp đồng; outbox/queue pattern giữ nguyên |
| API & UI | Không đổi API hiện có; thêm `/healthz`, queue/ops, setup; OpenAPI cập nhật | Cookie/CSRF/Origin/rate limit; WSS change lọc quyền; no-store |
| Vận hành & QA | Backup/restore, PITR/HA (khi bật PG), metrics, diễn tập restore; test cùng bộ trên 2 engine | Idempotency, `Unknown` chặn lane, hai workspace không lẫn, không log secret/PII |

### 3.9 Rủi ro dữ liệu & giảm thiểu

| Rủi ro | Giảm thiểu |
|---|---|
| SQLite write contention (nhiều writer cùng lúc) | Write tx ngắn < ~50ms, WAL, `busy_timeout`, `BEGIN IMMEDIATE`; giới hạn worker pool; tách background pool; trigger chuyển PostgreSQL |
| Đặt file DB trên network FS (SMB/NFS) | Cấm trong hướng dẫn vận hành; chỉ dùng ổ local/block storage; kiểm tra khi khởi động |
| Backup không nhất quán / chưa từng restore | SQLite backup API hoặc checkpoint + copy an toàn; backup theo workspace; diễn tập restore định kỳ và kiểm migration version |
| File DB bị lộ / quyền file rộng | ACL hạn chế theo user chạy service; mã hóa ổ đĩa khi cần; không chứa secret trong DB (chỉ `secret_ref`) |
| Dữ liệu lớn / analytics làm chậm local | Đo ngưỡng trước; tách báo cáo/embedding/background; trigger nâng cấp PostgreSQL + công cụ analytics |
| PostgreSQL vận hành phức tạp / chi phí | Chỉ bật theo trigger; managed service hoặc runbook backup/PITR/monitor; không nằm trong installer mặc định |
| Dialect drift SQLite ↔ PostgreSQL | SQL chỉ trong adapters; cùng bộ test queue/cursor/`Unknown` chạy cả hai engine; migration parity được review |
| Rò dữ liệu giữa workspace / cross-DB tx | Mỗi workspace DB/schema riêng; kiểm quyền ở usecase; không giả định transaction xuyên DB; outbox xử lý ngoài |
| Connection storm khi bật PostgreSQL | Pooling session mode, connection budget theo số worker/agent; monitor và alert; không mở kết nối tùy ý |

### 3.10 Lộ trình P2 · R-07 & bằng chứng

- **R-07 Adapter PostgreSQL:** cùng trait `Store/QueueStore`; SQL dialect trong adapter; migration parity; không đổi domain/usecases.
- **Backup/restore:** SQLite backup API + checkpoint; PostgreSQL PITR/backup; diễn tập restore; kiểm migration version.
- **Metrics / CLI queue:** độ sâu queue, tuổi job, lane, DLQ, `unknown_send`; `9bizd queue status/dlq/unknown`.
- **Nâng cấp không mất dữ liệu:** hướng dẫn từng bước, backup trước, rollback binary; không sửa `0001`.
- **Bằng chứng P2 bắt buộc:**
  - Cùng bộ test queue/cursor/idempotency/`Unknown` chạy xanh trên cả SQLite và PostgreSQL.
  - Backup → restore khôi phục đúng dữ liệu, giữ migration version; diễn tập định kỳ có biên bản.
  - Metrics queue hiển thị: độ sâu, tuổi job cũ nhất, lane, retries, DLQ, `unknown_send`.
  - Nâng cấp không mất dữ liệu; rollback binary; không sửa migrations `0001` đã khóa.
  - Tài liệu trigger chuyển PostgreSQL + runbook vận hành (pool, backup, monitor).
- P2 không chặn P0/P1: SQLite chạy trước cho bản local; PostgreSQL và backup/metrics hoàn thiện khi có nhu cầu đo được.

---

## 4. Hiện trạng, đối chiếu OpenClaw/Orca & lộ trình

### 4.1 Đối chiếu OpenClaw · Orca · 9BIZ

| Khía cạnh | OpenClaw | Orca | 9BIZ.AI |
|---|---|---|---|
| Mô hình repo | Monorepo TS khổng lồ; `extensions/<id>` cho kênh/provider (189 thư mục plugin) | Monorepo Electron + cloud + mobile; `src/main/plugins/*`, docs schema, examples | Rust workspace 4 crate + 3 app; `plugins/*.json`, `agents/*.json` |
| Manifest | `openclaw.plugin.json` + package.json; activation/setup; kiểm schema trước khi chạy | `orca-plugin.json` v2 strict; `execution`, `engines`, `pluginApi`, capability, contribution caps | `PluginSpec`/`AgentSpec` nhỏ, đã `deny_unknown_fields`; chưa có `engines`, profile, JSON Schema công khai |
| Thực thi plugin | Native in-process, đăng ký central registry; tài liệu tự nhận không sandbox | `data`/`declarative` (không code) · `sandboxed-ui` guest cách ly · `trusted-worker` process riêng | Manifest biên dịch sẵn + adapter Rust tin cậy; chưa plugin bên thứ ba/sandbox |
| Quyền & consent | `plugins.enabled/allow/deny/entries`, hook access flags, capability registration | Capability enum + consent fingerprint + duyệt lại khi cập nhật xin thêm quyền + kill list | `Agent.grants ∩ spec.tools ∩ plugin.capabilities`; chưa UI consent/duyệt revision |
| Hook | Typed plugin hooks + internal `HOOK.md` (fire-and-forget) + HTTP webhooks | Worker hooks (`onError pass/deny`, ≤2s), worker events, host API; webhook là connector | Luật domain cố định + `EventSink`; đề xuất hook engine/outbox trong integration chưa hiện thực |
| Kênh / connector | Kênh trong `extensions/` (Discord, Telegram, Slack, Zalo, zalouser, ...), provider AI | Connectors cloud/local; OAuth & token do cloud/Orca giữ; bot/workspace account scope | `FakeChannel`/`FakeModel`/`CatalogTool`; MCP server đọc giá; Zalo cá nhân zca-js là thiết kế mới |
| Webhook vào | `/hooks/wake`, `/hooks/agent`, `/hooks/mapped`; token riêng; idempotency nhớ 5 phút RAM; mapping/fan-out; cảnh báo prompt injection | Cloud route riêng; envelope scrub + limit; hook live/paused; secret rotate; call start grant; local kéo outbound | Chưa mở `/hooks`; chỉ `Store::ingest` idempotent nội bộ; Zalo cá nhân không dùng webhook |
| Webhook ra / relay | Automation delivery (tài liệu delivery/webhook results) | Signing secret + rotate; xử lý ở cloud relay; envelope chuẩn hóa | Chưa có; đề xuất HMAC + outbox + DLQ + relay outbound |
| MCP | `mcp-relay` outbound WS tới relay, pairing code, grant read-write/full | Inventory theo host, sign-in một lần, bật theo agent/workspace, secret do Orca giữ, plugin đóng góp MCP server | `9bizd mcp-catalog` stdio, một tool đọc giá; chưa tiêu thụ MCP ngoài |
| Kiểm thử / kiểm soát | Contract test kênh, QA scenario, scripts audit, doctor | Schema validate, e2e, tests plugin, content hash, runtime verification | 28 test Rust + 5 test web + 147 check cấu trúc; migration khớp byte SAD |
| Zalo cá nhân | `extensions/zalouser` dùng `zca-js` 2.2.0: QR login, listener, ingress queue, no resend offline | Không phải trọng tâm (desktop/cloud connectors) | Thiết kế mới: sidecar zca-js, QR web, SecretStore, queue lane; chưa hiện thực |
| Phù hợp 9BIZ | Học registry/capability/activation/channel/MCP relay; **không** copy in-process plugin hay hook fire-and-forget | Học manifest/consent/execution profile, isolated worker, envelope, outbound relay; **không** copy toàn bộ hạ tầng desktop/cloud | Cần bổ sung dần theo lộ trình, giữ ưu tiên đa tenant, DB riêng từng workspace |

### 4.2 Học gì — không nên sao chép gì

**Nên đưa vào thiết kế:**

1. **Manifest strict + version + JSON Schema, CLI validate** (Orca `engines`/`pluginApi`/unknown key deny + OpenClaw activation metadata): thêm `schemas/{plugin,agent,hook,webhook}.schema.json`, `engines`, `apiVersion`, `execution`; giữ `deny_unknown_fields` phía Rust.
2. **Execution profile + consent theo capability:** plugin ngoài chạy WASM/tiến trình riêng, không native in-process; duyệt capability, `consent_fingerprint`, nâng revision xin thêm quyền phải duyệt lại; kill list/rollback + content hash.
3. **Central registry + capability ownership + lazy activation:** core giữ shared draft/approval/delivery; plugin kênh chỉ verify/normalize/target/send/reconcile; plugin khai báo `activation` (`channel`, `eventType`, `provider`) để chỉ nạp khi cần.
4. **Hook chain có kiểm soát lỗi:** `onError pass/deny`, timeout (pre-action ≤20ms fail-closed; worker hook ≤2s), `observeOnly`, thứ tự `(priority, plugin_id)`, capability từng hook.
5. **Relay outbound cho Local sau NAT:** máy chủ động kết nối ra relay/cloud, không mở cổng vào máy; pairing code một lần, grant có hạn, thu hồi đóng phiên.
6. **Webhook envelope & scrub:** body ≤ 1 MiB, header ≤1024, kind `json/form/text`, scrub cookie/auth/signature trước khi lưu/chuyển, cờ `truncated`, route quản trị `/v1/webhooks/*` tách khỏi ingress `/hooks/*`, `operationId`, start grant theo call/run.
7. **Idempotency bền vững trong DB** (không nhớ 5 phút trong RAM như OpenClaw); dedupe qua restart; hết hạn theo chính sách.
8. **Webhook mapping/fan-out có biên:** bảng mapping tường minh (không JS transform tùy ý), giới hạn item/call, session key do server suy ra/prefix allowlist, tách `202 accepted` khỏi kết quả thực thi.
9. **MCP có vòng đời & phân quyền theo ngữ cảnh:** inventory theo workspace/host, grant theo agent/connection, secret_ref server-side, import tool sau duyệt capability, tool ghi cần approval, thu hồi ẩn tool + hủy phiên.
10. **DevEx & kiểm soát chất lượng:** `examples/plugins`, `schemas/`, CLI validate/create, contract test kit cho Channel/Hook/WebhookVerifier, `doctor` kiểm cấu hình/kết nối/tồn đọng.
11. **Queue kênh bền vững + Zalo cá nhân zca-js:** sidecar Node đóng gói SEA/bundle ↔ IPC; `inbound_message + work_job` theo lane; `outbound_action` + đối soát `Unknown`; QR hiển thị web qua SSE/WSS; credentials SecretStore; cảnh báo rủi ro khóa/ban.

**Không nên sao chép nguyên:**

- Plugin bên thứ ba chạy native/in-process như OpenClaw; hook JS/TS toàn quyền kiểu `HOOK.md`.
- Idempotency/queue chỉ trong RAM (mất khi restart) thay cho DB bền vững.
- Mô hình “một người dùng sở hữu cả máy” của Orca làm chuẩn phân quyền đa doanh nghiệp.
- Dựng ngay hệ sinh thái panel/theme/marketplace/auto-update/cloud worker phức tạp ở Sprint 0.
- Bắt buộc Orca Cloud/relay hoặc biến relay thành điểm chết khi không có mạng/cloud.
- Tin tuyệt đối payload/timestamp client hay dùng chung DB/secret giữa workspace.

### 4.3 Bảng hiện trạng mã nguồn & khoảng trống

(Xem §0.5; tóm tắt một dòng: mã hiện có là nền tảng tốt cho M01–M02 + cấu trúc + test; phần lớn thiết kế queue/Zalo/web-first/PostgreSQL/tích hợp mở rộng **chưa hiện thực**.)

### 4.4 Công thức mở rộng nhanh

- **Module nghiệp vụ M08:** `domain/src/<module>.rs` luật thuần + test; thêm port trait nếu cần I/O; usecase + adapter SQLite; cập nhật `check-structure`.
- **Agent mới:** `agents/<id>.json` đúng `AgentSpec`; thêm `Agent { spec, enabled: true, grants, budget_units, policy_revision }`; grant tường minh; test quyền.
- **Plugin mới:** `plugins/<id>.json` 4 khóa `id/kind/revision/capabilities`; `include_str!` vào `BUILTIN`; adapter cùng capability; test `PluginRegistry::authorize`.
- **Kênh mới:** `adapters/src/channels/<id>.rs` hiện thực `Channel` (receive/online/send/reconcile); kênh webhook xác minh trước khi receive; Zalo cá nhân dùng sidecar IPC; test `Unknown`/`Failed`.
- **MCP tool mới:** thêm method vào `impl CatalogMcp` hiện có (không tạo impl thứ hai cùng router); input `deny_unknown_fields`; read-only hoặc duyệt ghi.
- **Migration mới:** `migrations/{control,workspace}/000N_*.sql` tuần tự; không sửa `0001`; test nâng cấp từ bản cũ.
- **Màn hình web:** `apps/web/src/*.tsx` + client; route tương ứng ở server; test Node; không nhận secret/role từ client.
- **Test/ADR:** unit trong module, integration `tests/`, `npm run test:ci`; ADR ghi quyết định + lý do + phương án bỏ; cập nhật SAD/contracts/README.

### 4.5 Bản đồ tác động SAD hợp nhất

| Phần SAD | Trước đây | Sau thay đổi | Bất biến giữ nguyên |
|---|---|---|---|
| Cài đặt & gói | MSI/WebView2, desktop service, UI trong desktop | Một lệnh install-only, `9bizd` binary ký + service nền + web nhúng | Không cần Node/Rust/DB server trên máy đích |
| Setup & Owner | Onboarding desktop tạo Owner | `/setup#<token>` + usecase setup Rust; tùy chọn AI/kênh sau | M01 quyền, Argon2id, audit, setup khóa sau khi xong |
| API & bảo mật | 12 route `/v1` + WSS `/v1/events` | Thêm `/setup/*`, `/healthz`, queue/ops, API kênh/QR; OpenAPI cập nhật | Cookie/CSRF/Origin/rate limit; không endpoint Owner ẩn danh |
| Dữ liệu | SQLite workspace; chưa có queue/PG | SQLite mặc định local; PostgreSQL nâng cấp theo trigger; bảng queue/setup/connection `0002` | `migrations 0001` khớp byte; mỗi workspace một DB; outbox/change_log |
| Kênh Zalo | Giả định Zalo OA/webhook | Zalo cá nhân zca-js QR, sidecar IPC, SecretStore; không webhook/OA token | SessionKey/lane, audit, không tin payload, cảnh báo rủi ro + đồng ý |
| Queue/outbox | Inbox xử lý trong RAM | `inbound_message → work_job (lane) → outbound_action`; lease/retry/DLQ; `Unknown` chặn lane | Receipt Accepted/Failed/Unknown; idempotency; không tx khi gọi ngoài |
| QA / evidence | Test Desktop/4G | VM sạch cài một lệnh, reboot, setup web browser/phone, token 410, queue 100 hội thoại, trùng msgId, crash, DLQ, 2 workspace | Không log secret/PII; hai workspace không lẫn |

**Tài liệu cần cập nhật khi triển khai:** `docs/sad/*`, `contracts/openapi.json`, `SPRINT-0.md`, `QA-EVIDENCE.md` — giữ migrations `0001` khớp byte SAD; R-08 chạy song song từ P0.

### 4.6 Lộ trình hợp nhất R-01…R-08

| Giai đoạn | Hạng mục | Việc chính | Bằng chứng nghiệm thu |
|---|---|---|---|
| **P0 · Web-first install** | **R-01** Nhúng web vào binary | `apps/server/build.rs`, `assets.rs`; build `npm run build:web`; hash asset trong CI | Chạy binary trên máy không repo/dist vẫn mở web; web setup từ browser; điện thoại qua Tunnel |
| | **R-06** Desktop optional | `apps/desktop` sau cờ optional, không `default-members`, CI không phụ thuộc | Build/CI không cần desktop; tài liệu ghi rõ không bắt buộc |
| | **R-02** Installer POSIX/PowerShell + release manifest/ký/checksum | `scripts/install`, `scripts/release`, `packaging/` | VM sạch cài một lệnh; checksum/sig sai bị chặn; re-run giữ dữ liệu; service reboot tự lên |
| | **R-03** Web setup wizard + setup token một lần | `migrations/control/0002`, `usecases/setup.rs`, `http.rs`, `apps/web/src/SetupWizard.tsx` | Chưa có Owner: mở `/setup` được; token hết hạn/dùng lại 410; tạo đúng 1 Owner + workspace; setup khóa sau xong |
| **P1 · Queue & Zalo cá nhân** | **R-04** Queue schema + worker SQLite | `domain/messaging.rs`, `ports/queue.rs`, `sqlite/{queue,worker}.rs`, `usecases/channel_worker.rs` | Duplicate webhook/zca-js msgId 1 tin; claim 1 job/lane; crash lease phục hồi; `Unknown` chặn lane; DLQ + test tải |
| | **R-05** Zalo cá nhân zca-js sidecar | `sidecars/zalo`, `channels/zalo_personal.rs`, `usecases/zalo_connect.rs`, `http/channels.rs`, connection tables | QR trên web + quét OK; credentials chỉ SecretStore; listener → inbox bền vững; 100 hội thoại giữ thứ tự lane; QR hết hạn/401 → pause + re-login; logout xóa credentials; cảnh báo rủi ro |
| **P2 · DB & vận hành** | **R-07** PostgreSQL portability + backup/restore + metrics/CLI queue | Adapter PostgreSQL cùng ports; migration parity; backup/restore; metrics/CLI | Cùng bộ test queue/cursor/`Unknown` xanh trên SQLite + PostgreSQL; backup → restore đúng; nâng cấp không mất dữ liệu |
| **P3 · Kênh & tích hợp** | Messenger/website chatbox, OAuth/SecretStore, hook/plugin/webhook outbound, MCP ngoài, plugin consent/sandbox | `adapters/connectors/*`, `webhooks/*`, `hooks/*`, plugin lifecycle | Webhook verify/sign/retry/DLQ/SSRF; plugin consent/revoke; MCP capability/approval; nhiều kênh không lẫn dữ liệu |
| **Xuyên suốt** | **R-08** Cập nhật SAD/OpenAPI/contracts/SPRINT-0/QA-EVIDENCE | Chạy song song từ P0 | `migrations 0001` khớp byte; contracts cập nhật; mỗi hạng mục có test + biên bản nghiệm thu |

**Thứ tự làm thật:** R-01 nhúng web → R-06 desktop optional → R-02 installer → R-03 setup → R-04 queue → R-05 Zalo cá nhân. P2/P3 mở dần khi có nhu cầu đo được.

### 4.7 Quyết định còn mở & rủi ro cần PO chốt

**Quyết định cần PO xác nhận:**

1. Dùng Zalo cá nhân unofficial `zca-js`: tài khoản nào, chấp nhận rủi ro khóa/ban?
2. Bỏ desktop-first; `apps/desktop` thành optional/legacy?
3. Setup token: hạn 30 phút, một lần, fragment URL, loopback/Tunnel?
4. Queue defaults: pool `min(8, CPU×2)`, cap 20/lane, debounce 500–800ms, lease 30s/10s?
5. Trigger cụ thể để bật PostgreSQL (số worker/máy, HA/PITR, analytics)?
6. Phạm vi Zalo R-05: một tài khoản hay nhiều profile; SEA bundle hay tải riêng?
7. Mức đầu tư P3 (hook/plugin/webhook/MCP, sandbox) và kênh ưu tiên sau Zalo?

**Rủi ro & giảm thiểu:**

| Rủi ro | Giảm thiểu |
|---|---|
| Zalo khóa/ban, đổi API unofficial | Cảnh báo + consent, pause/revoke, sidecar cô lập, không hứa SLA |
| Zalo không gửi lại tin khi offline | Giữ service chạy, reconnect backoff, ghi gap, cảnh báo |
| SQLite write contention / backup lỗi | WAL, tx ngắn <50ms, backup API + diễn tập restore, trigger PG |
| Webhook lộ URL / SSRF / replay | HMAC, timestamp+nonce, allowlist HTTPS, chặn IP private, rate limit |
| Plugin/hook tin cậy | Manifest strict, consent, WASM/process, kill switch/rollback, audit |
| Scope creep / thiếu bằng chứng | Lộ trình nhỏ P0→P3, mỗi mục có test + biên bản nghiệm thu |

**Khuyến nghị:** chốt D1–D4 + chính sách tài khoản Zalo trước khi bắt đầu P0/P1; P2/P3 có thể để mở và quyết định khi có số liệu vận hành.

### 4.8 Nguồn & truy vết

- **Nội bộ:** `docs/sad/9BIZ-Local-SAD.vi.md`; `docs/sad/contracts/{openapi.json, control.sql, workspace.sql, schemas}`; `migrations/{control,workspace}/0001_initial.sql`; `docs/sad/{QA-EVIDENCE.md, SPRINT-0.md, KICKOFF.md}`; `docs/architecture/{9biz-architecture, 9biz-source-architecture, 9biz-source-tree, 9biz-integration, 9biz-openclaw-orca-analysis}.vi.md`; `docs/rd/9BIZ-RD.vi.md` + `.pptx`.
- **OpenClaw** (`https://github.com/openclaw/openclaw`, tree `10f87ed7dccaa302fafb1527ca973e573ff1af94`, 25/12/2026, tree bị GitHub cắt `truncated: true`): `docs/plugins/architecture.md`, `docs/plugins/architecture-internals/{load-pipeline,channel-surfaces}.md`, `docs/plugins/{hooks,manifest,manage-plugins,mcp-relay}.md`, `docs/automation/hooks.md`, `docs/gateway/{config-hooks,postgresql}.md`, `docs/automation/cron-jobs/webhooks.md`, `docs/cli/webhooks.md`, `docs/channels/{channel-routing,zalouser}.md`; source `src/plugins/`, `src/plugin-sdk/`, `src/channels/plugins/`, `src/channels/message/ingress-queue*`, `src/auto-reply/inbound-debounce*`, `src/hooks/`, `extensions/zalouser/{package.json,src/*}` (`zca-js` 2.2.0), `extensions/zalo/src/monitor.webhook.ts` (mẫu kênh Bot API/webhook), `extensions/*`, `crates/*`.
- **Orca** (`https://github.com/stablyai/orca`, tree `1aca67dffac8f6099c1c1cf10548c8421decfac2`, 25/12/2026): `docs/reference/{plugin-manifest,plugin-host-api,plugin-isolated-frames,plugin-listing-policy}.md`, `docs/site/content/docs/{plugins/overview,agents/mcp-servers,bots/connectors,agents/hooks-memory}.mdx`, `cloud/packages/connector-contract/src/{webhook-envelope,webhook-routes,webhook-messages}.ts`, `cloud/apps/connector-wake/`, `src/main/plugins/*`, `src/shared/plugins/*`, `src/cli/plugins/*`, `resources/plugins/*`, `examples/plugins/*`, `docs/schemas/plugins/*`.
- **`zca-js`** (`https://github.com/RFS-ADRENO/zca-js`): README — `zalo.loginQR()`, `api.listener.on("message")` + `start()`, `api.sendMessage(...)`, một web listener/tài khoản, cảnh báo unofficial/ban.
- **Giới hạn phân tích:** tree OpenClaw bị cắt nên số file/extension có thể còn lớn hơn; tài liệu/mã hai repo thay đổi nhanh, số liệu gắn với tree SHA đã ghi; phân tích cấu trúc/cơ chế, chưa chạy benchmark hay mã hai repo; mọi cơ chế học được phải qua bộ lọc cô lập workspace, quyền, DB riêng, outbox bền vững.

## Phụ lục A — Kịch bản từng slide (PPTX 69 slide)

Phụ lục này là bản chữ của deck: tiêu đề, phần và speaker notes của từng slide, dùng để agent/người đọc theo dõi khi trình bày hoặc tra cứu nhanh. Chi tiết kỹ thuật đầy đủ nằm ở §0–§4 phía trên.

### Slide 01 — Bìa: 9BIZ.AI — Kiến trúc hợp nhất
**Phần:** 0 · Mở đầu

Bìa bộ tài liệu hợp nhất: gom toàn bộ tài liệu kiến trúc và RD v1.1 thành một cặp PPTX (deck đầy đủ, không giới hạn số slide) + MD chi tiết, tổ chức theo 3 vấn đề trọng tâm: Webapp-first & cài đặt một lệnh; Queue bền vững & Zalo cá nhân zca-js (không Zalo OA/webhook); SQLite mặc định → PostgreSQL khi cần; giữ bất biến SAD Local và lộ trình R-01…R-08.

### Slide 02 — Bộ tài liệu này hợp nhất những gì
**Phần:** 0 · Mở đầu

Slide này là bản đồ nguồn. Toàn bộ nội dung của 6 tài liệu kiến trúc (thiết kế gốc, cấu trúc mã nguồn, source tree, cơ chế tích hợp, đối chiếu OpenClaw/Orca, README) và bản RD v1.1 được gom vào một cặp tài liệu duy nhất, sắp xếp theo 3 vấn đề: (1) webapp-first & cài một lệnh; (2) queue bền vững & Zalo cá nhân zca-js; (3) SQLite → PostgreSQL. Phần mở đầu giữ bất biến SAD và hiện trạng; phần cuối giữ đối chiếu, lộ trình, quyết định mở và nguồn.

### Slide 03 — Ba vấn đề trọng tâm & 6 quyết định
**Phần:** 0 · Mở đầu

Ba vấn đề lớn của bộ tài liệu: (1) Webapp-first, cài bằng một lệnh và setup trên web, thay cho desktop-first; (2) Queue worker bền vững theo hội thoại, kèm kênh Zalo cá nhân dùng zca-js QR login (không Zalo OA); (3) chiến lược dữ liệu: SQLite mặc định từng workspace, PostgreSQL khi nhiều writer/HA/analytics. Các quyết định D1, D2 thuộc vấn đề 1; D3 thuộc vấn đề 2; D4 thuộc vấn đề 3; D5 (tác động SAD) và D6 (định dạng tài liệu) là xuyên suốt.

### Slide 04 — Bất biến SAD Local không được phá
**Phần:** 0 · Mở đầu

Các bất biến SAD Local: (1) lõi domain M01–M07, mỗi workspace một DB riêng; (2) quyền do server quyết định, không tin role/workspace từ payload; (3) mọi ghi nghiệp vụ + audit + change_log + outbox trong cùng giao dịch; (4) không giữ transaction DB khi gọi model/HTTP/LLM; (5) at-least-once + idempotency, biên nhận Accepted/Failed/Unknown và Unknown chặn lane đến khi reconcile; (6) bí mật chỉ là secret_ref trong SecretStore; không log PII/secret; migrations 0001 khớp byte SAD. Webapp-first, queue và PostgreSQL chỉ thay cơ chế triển khai/vận hành, không thay các bất biến này.

### Slide 05 — Kiến trúc hiện có: modular monolith Rust
**Phần:** 0 · Mở đầu

Mã hiện tại là modular monolith Rust: apps/server, apps/web, apps/desktop (vỏ mở browser), apps/tunnel (mới validate config); 4 crate lõi: domain (luật thuần, không SQL/HTTP/IO), ports (hợp đồng biên: Store, Channel, Model, SecretStore...), usecases (điều phối), adapters (SQLite, security, channels, models, plugins, MCP). Luật phụ thuộc: domain không phụ thuộc gì ngoài serde/thiserror; ports chỉ phụ thuộc domain; usecases phụ thuộc domain+ports; adapters phụ thuộc domain+ports; apps/server lắp ráp tất cả. unsafe_code = forbid. Test hiện có: 28 test Rust, 5 test web, 147 check cấu trúc.

### Slide 06 — M01–M07 trong mã hiện tại
**Phần:** 0 · Mở đầu

M01 Workspace & quyền: 5 vai trò, phiên cookie, CSRF HMAC, mời/khóa có hạn, epoch, khóa thu hồi phiên, giao lead mẫu cùng giao dịch. M02 CRM: lead, Visibility (toàn nhóm/được giao/được cấp), phân trang, change_log, cursor HMAC, ingest chống trùng. M03 Agent/kênh/model: agent manifest, binding, route hội thoại, FakeChannel/FakeModel, chưa lưu hội thoại SQLite. M04 Chăm sóc & duyệt: state machine chủ ca, revision, duyệt một lần, gửi/đối soát, còn trong bộ nhớ. M05 Công cụ/plugin/MCP: registry plugin + capability intersection, Delivery/Receipt, MCP đọc giá catalog_price. M06 Team chat: luật thành viên phòng, chưa có bảng/HTTP. M07 Tri thức & giá: Rule/History, chính sách phiên bản, không cộng dồn ưu đãi, khôi phục bản cũ, chưa lưu DB.

### Slide 07 — Hiện có vs đề xuất — đọc đúng trạng thái
**Phần:** 0 · Mở đầu

Cột trái là những gì mã nguồn đang có: Rust core + server + web + desktop/tunnel vỏ, SQLite store + migrations 0001, FakeChannel/FakeModel/CatalogMcp, 28 test Rust + 5 test web + 147 check cấu trúc; inbox/duyệt còn trong RAM. Cột phải là các năng lực đề xuất trong RD/kiến trúc: web asset nhúng, /setup/*, queue worker, Zalo cá nhân zca-js sidecar, PostgreSQL, SecretStore, installer một lệnh, webapp-first, hook/plugin/webhook/integration/MCP mở rộng. Không được mô tả các mục bên phải như đã xong.

### Slide 08 — Webapp-first & cài đặt một lệnh
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Phần 1 giải quyết vấn đề thứ nhất: sản phẩm chính là webapp chạy trên daemon nội bộ, cài bằng một lệnh, setup qua web wizard; desktop chỉ còn là vỏ tùy chọn. Nội dung tổng hợp từ RD §3–§4, §7–§9; 9biz-architecture (ranh giới module, M01–M07); 9biz-source-architecture và 9biz-source-tree (cây hiện có, cây đích, quy ước mở rộng); bằng chứng OpenClaw/Ollama/9Router. Điểm mấu chốt: installer chỉ cài, logic tạo Owner nằm ở usecase Rust, token setup một lần nằm ở fragment URL.

### Slide 09 — Vì sao đổi từ desktop-first sang webapp-first
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Mô hình cũ: SAD xoay quanh Desktop Owner/MSI/WebView2, desktop mở và tạo Owner, onboarding nằm trong desktop, service desktop, cập nhật riêng. Mô hình mới: một lệnh cài daemon 9bizd (web assets nhúng + API/WSS + worker), service nền, in URL; người dùng mở browser hoặc điện thoại, setup Owner/Workspace qua web wizard; desktop chỉ còn là vỏ tùy chọn/legacy, không nằm trong đường cài đặt mặc định. Lý do: giảm ma sát, đa nền tảng, dễ vận hành từ xa qua Tunnel, tách cài đặt khỏi cấu hình.

### Slide 10 — Mẫu cài đặt: OpenClaw · Ollama · 9Router
**Phần:** 01 · Webapp-first & cài đặt một lệnh

So sánh 3 mẫu: OpenClaw cài Node/git rồi cài package, mặc định chạy onboarding CLI/browser và có cờ --no-onboard; có service gateway. Ollama install.sh phát hiện OS/arch, tải binary, tạo user + service nền, không có wizard. 9Router cài npm global và mở dashboard localhost:20128 để cấu hình provider. 9BIZ chọn: một lệnh chỉ cài (tinh thần Ollama) + in link web setup (như 9Router) + verify hash/chữ ký + service tự quản như dịch vụ nền.

### Slide 11 — Kiến trúc triển khai một máy
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Sơ đồ triển khai một máy: người dùng mở browser hoặc điện thoại, đi qua loopback hoặc Tunnel/reverse proxy HTTPS/WSS tới 9bizd. 9bizd bind 127.0.0.1:8787 mặc định, phục vụ web nhúng + API /v1 + WSS /v1/events + /setup + /healthz; bên trong có usecases M01–M05, worker queue và adapters. Dữ liệu nằm ở control.sqlite (cấp máy: host, registry, setup) và workspaces/<id>/main.sqlite (mỗi doanh nghiệp một DB). SecretStore là DPAPI/Keychain/file ACL/Vault. Sidecar zca-js tùy chọn chỉ bật khi Owner kết nối Zalo cá nhân: giữ QR login + listener + send, không truy cập DB. Messenger/CRM/webhook khác đi qua Tunnel + HTTP ingress.

### Slide 12 — Một binary 9bizd phục vụ tất cả
**Phần:** 01 · Webapp-first & cài đặt một lệnh

9bizd là một binary Rust tự chứa: (1) asset web build sẵn được nhúng vào binary qua build.rs/rust-embed, không phụ thuộc đọc đĩa runtime; (2) HTTP/WS server với /v1, /v1/events, /setup/*, /healthz, cookie/CSRF/Origin/rate limit; (3) worker queue chạy in-process (hoặc tách tiến trình qua lệnh 9bizd worker); (4) CLI run/setup-url/status/worker/demo/mcp-catalog; (5) service nền systemd/launchd/Windows Task. Mặc định bind loopback 127.0.0.1:8787; muốn remote thì dùng Tunnel/reverse proxy TLS hoặc cấu hình listen nội bộ tường minh, không tự mở 0.0.0.0. apps/desktop nếu còn chỉ mở URL web và nằm sau cờ optional.

### Slide 13 — Build & phát hành một artifact
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Pipeline: npm run build:web tạo dist; build.rs/rust-embed nhúng asset; cargo build --release --locked -p ninebiz-server tạo 9bizd; scripts/release/build.mjs đóng gói tar.gz/zip theo OS/arch kèm SHA256SUMS, .sig Ed25519 và manifest.json (version, channel, hash, sig, URL). Sidecar Zalo được build thành gói ký riêng (Node SEA/bundle, pin zca-js 2.x) chỉ tải khi Owner bật kênh Zalo, nên core không cần Node. CI kiểm asset hash, test Rust/web, check cấu trúc, verify manifest; release có thể rollback theo phiên bản.

### Slide 14 — Lệnh cài một dòng — chỉ cài, không onboarding
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Lệnh cài đề xuất (chưa phát hành): POSIX `curl -fsSL https://get.9biz.ai | sh`; Windows PowerShell `irm https://get.9biz.ai/install.ps1 | iex`. Script phát hiện OS/arch, tải manifest, xác minh SHA-256 + chữ ký Ed25519, cài vào ~/.9biz (hoặc LOCALAPPDATA), tạo service nền, chờ /healthz, in URL `http://127.0.0.1:8787/` và nếu chưa có Owner in setup link `/setup#<token>`. Không hỏi cấu hình, không chạy onboarding CLI, không tự mở browser, không tự tạo dữ liệu nghiệp vụ; chạy lại là idempotent và giữ dữ liệu.

### Slide 15 — Installer làm gì — và không làm gì
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Installer chỉ nên: phát hiện OS/arch/kênh phát hành; tải manifest + artifact; xác minh checksum/chữ ký; cài vào thư mục phiên bản, chuyển current; tạo thư mục dữ liệu/log với ACL hạn chế; tạo/refresh service nền; khởi động, chờ /healthz; in URL web và setup link nếu chưa có Owner. Installer không được: hỏi cấu hình, chạy onboarding, tự mở browser, tạo Owner bằng shell, cài Node/Postgres, mở cổng 0.0.0.0, ghi đè dữ liệu khi cài lại, xóa dữ liệu khi uninstall mặc định. Đây là lý do logic setup nằm ở usecases/setup.rs.

### Slide 16 — 8 bước cài an toàn & idempotent
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Tám bước: (1) phát hiện OS/arch + kênh; (2) tải manifest/artifact/SHA/sig; (3) xác minh trước khi giải nén; (4) ghi vào releases/<version> và chuyển current atomic; (5) tạo data/log dir + ACL, không ghi đè; (6) cài/refresh service systemd user/LaunchAgent/Windows Task; (7) khởi động, chờ /healthz, lỗi thì rollback/báo lỗi; (8) nếu chưa có Owner sinh setup token một lần, in URL fragment, thoát 0. Cài lại idempotent; uninstall mặc định giữ dữ liệu. --dry-run xem trước.

### Slide 17 — Setup web: Owner & Workspace trong trình duyệt
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Bốn bước setup: mở /setup#<token>; server kiểm digest/hạn/trạng thái token, tạo setup session ngắn hạn (không phải phiên nhân viên); nhập tên workspace + múi giờ; tạo Owner email + mật khẩu ≥ 15 ký tự băm Argon2id; bước tùy chọn cấu hình AI/kênh (Zalo cá nhân qua QR zca-js hoặc Messenger) có thể bỏ qua; hoàn tất tạo workspace + Owner trong transaction, vô hiệu token, chuyển /login. Không có endpoint tạo Owner ẩn danh; mọi bước có Origin + rate limit.

### Slide 18 — Luồng setup token: claim → complete
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Sequence: Owner mở /setup#<token>; web gửi POST /setup/claim {token} kèm Origin; 9bizd kiểm digest/hạn/trạng thái trong control.sqlite, tạo setup_session ngắn hạn và trả cookie setup-only (không phải phiên nhân viên). Web gọi POST /setup/complete {workspaceName, ownerEmail, password, timezone}; 9bizd mở transaction tạo workspace + Owner (Argon2id) + audit, vô hiệu setup token, trả 201; web chuyển /login; Owner vào Dashboard và có thể cấu hình AI/kênh sau. Mọi bước có Origin + rate limit theo IP/token.

### Slide 19 — Setup — bảo mật & bảng lỗi
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Bảng lỗi setup: token thiếu/sai → thông báo chung, không lộ chi tiết, rate limit IP+token; token hết hạn/đã dùng → 410; hai tab claim đồng thời → chỉ một giao dịch thắng, tab sau 409/410; Origin lạ/thiếu CSRF → 403; setup đã hoàn tất → /setup bị khóa; mật khẩu yếu → từ chối theo policy ≥15 ký tự; lỗi DB giữa complete → rollback, token chưa bị consume hoặc retry an toàn; không log token/mật khẩu. Thiết kế bảo đảm không có endpoint tạo Owner ẩn danh và setup token không rò qua log/Referer.

### Slide 20 — Webapp là giao diện chính
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Màn hình chính: SetupWizard (/setup), Login, Dashboard lead/lời mời/khóa/agent, ZaloConnect (hiển thị QR, trạng thái phiên, logout), Queue/Ops (độ sâu queue, DLQ, resend, sidecar state), JoinScreen /join cho lời mời. Dữ liệu realtime qua WSS /v1/events phát Change đã lọc quyền; client tải bù /v1/changes khi sync.required. Mobile browser dùng qua Tunnel/reverse proxy HTTPS; không cần cài desktop. apps/desktop chỉ còn vỏ mở URL và nằm sau cờ optional/legacy, không nằm trong default-members/CI bắt buộc.

### Slide 21 — Cây nguồn đích webapp-first
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Cây đích: apps/server có main.rs (CLI run/setup-url/status/worker/demo/mcp-catalog), http.rs (/v1/*, /v1/events, /setup/*, /healthz), setup.rs (mới), channels.rs (mới: QR Zalo/trạng thái/logout), assets.rs (mới: serve asset nhúng + fallback SPA); apps/web/src thêm SetupWizard, ZaloConnect, Dashboard, client; apps/desktop optional/legacy; sidecars/zalo (Node + zca-js, package.json pin version, build SEA, src/bridge.ts QR/listener/send + IPC NDJSON); crates/domain/messaging.rs; ports/queue.rs; usecases/channel_worker.rs, zalo_connect.rs, setup.rs; adapters/sqlite/queue.rs, worker.rs, setup.rs; adapters/channels/zalo_personal + messenger/website/fake; scripts/install, scripts/release, packaging; plugins/zalo-personal-v1.json; migrations/control/0002, workspace/0002. Chi tiết từng thư mục trong MD §1.7.

### Slide 22 — Luật phụ thuộc & nơi đặt code
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Cây mẫu mở rộng: (1) thêm module nghiệp vụ M08: crates/domain/src/<module>.rs (luật thuần) + ports trait nếu cần I/O + usecases điều phối + adapters SQLite/http + test; (2) thêm agent: file JSON trong agents/ đúng AgentSpec, thêm grant/binding; (3) thêm plugin: plugins/<id>.json chỉ 4 khóa + include_str/BUILTIN + adapter cùng capability; (4) thêm kênh: crates/adapters/src/channels/<id>.rs hiện thực Channel + test biên nhận; (5) thêm MCP tool: thêm method vào impl CatalogMcp hiện có; (6) migration mới: đánh số tuần tự, không sửa 0001; (7) màn hình web: apps/web/src + client typed; (8) test: unit trong module, integration ở tests/, check-structure. Luật phụ thuộc: domain không I/O; ports chỉ domain; usecases domain+ports; adapters domain+ports; app lắp ráp; unsafe bị cấm.

### Slide 23 — Tác động SAD — Webapp-first & lộ trình P0
**Phần:** 01 · Webapp-first & cài đặt một lệnh

Tác động SAD phần webapp-first: (1) cài đặt & đóng gói: MSI/WebView2/desktop service → installer một lệnh, binary ký, service nền, 9bizd tự chứa web; (2) setup/Owner: onboarding desktop → /setup wizard + token một lần, usecase setup Rust; (3) API/bảo mật: giữ 12 endpoint /v1, thêm /setup/*, /healthz, cập nhật OpenAPI, Origin+CSRF+rate limit; (4) web/UI: webapp là chính, desktop optional; (5) QA/evidence: thay test Desktop/4G bằng VM sạch cài một lệnh, reboot tự lên, setup web từ browser/điện thoại qua Tunnel, token hết hạn/dùng lại 410. Lộ trình P0: R-01 nhúng web, R-06 desktop optional, R-02 installer/signing, R-03 setup wizard; R-08 cập nhật SAD/OpenAPI/contracts song song.

### Slide 24 — Queue bền vững & Zalo cá nhân zca-js
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Phần 2 giải quyết vấn đề trọng tâm: nhiều người nhắn Zalo cùng lúc nhưng vẫn đúng thứ tự trong từng hội thoại, song song giữa các khách, không mất tin khi crash, không gửi trùng, xử lý Unknown đúng SAD. Bằng chứng từ OpenClaw (session queue, durable ingress, extensions/zalouser dùng zca-js 2.2.0) và Orca (connector outbound wake, durable push queue, local reply queue). Kênh Zalo là Zalo cá nhân dùng zca-js unofficial + QR login + sidecar Node đóng gói kèm; không có Zalo OA/webhook/OA token. Kèm cơ chế tích hợp Hook/Plugin/Webhook/Integration/MCP cho các kênh khác và mở rộng về sau.

### Slide 25 — Bài toán: nhiều khách Zalo nhắn cùng lúc
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Yêu cầu: (1) nhận nhanh, lưu trước khi ack nội bộ: sidecar zca-js chuyển event vào inbox bền vững trước khi worker xử lý, chỉ ack nội bộ sau commit; (2) đúng thứ tự trong một hội thoại theo lane_key, song song giữa các hội thoại khác; (3) bền vững khi crash/restart: lease hết hạn được thu hồi, kết quả idempotent; (4) không giữ transaction DB khi gọi model/HTTP/LLM, mọi lần gửi ra ngoài qua trạng thái sending đã commit; (5) at-least-once + dedupe theo msgId/webhook key, retry không tạo tin thứ hai; (6) Unknown chặn lane đến khi đối soát. Lưu ý Zalo cá nhân: listener offline thì Zalo không gửi lại tin, nên phải giữ dịch vụ chạy liên tục, reconnect có backoff và ghi nhận gap.

### Slide 26 — Bằng chứng OpenClaw & Orca cho queue
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

OpenClaw: session queue tuần tự trong một hội thoại, song song giữa các session; durable ingress queue (nhận event, append retry [0,100,300ms], poll 1s, ack sau khi lưu); outbound debounce 500–800ms cho cùng người/lane, followup tuần tự, collect tùy chọn; tách background/cron pool để không chặn trả lời khách; có cơ chế queue zalouser với msgId/laneKey. Orca: mô hình cloud-first cho connector, máy chủ động kéo việc ra ngoài (không mở inbound port), request chờ ~1 ngày khi máy offline; durable push queue; local reply queue; relay edge dùng Durable Objects SQLite cho state ngắn hạn + Hyperdrive tới PostgreSQL. Bài học: durable inbox + lane per conversation + outbound action với receipt và đối soát.

### Slide 27 — Bằng chứng Zalo cá nhân: OpenClaw zalouser + zca-js
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Bằng chứng từ docs/channels/zalouser.md, extensions/zalouser/{package.json,src/*} và zca-js README: zca-js 2.2.0 là unofficial, mô phỏng Zalo Web qua trình duyệt; loginQR callback type 0 QR image, 1 đã quét, 2 thông tin tài khoản, 3 mã, 4 credentials cookie/imei/userAgent; credentials lưu keyed store, refresh khi đổi; api.listener.on("message") + start({retryOnClose}); chỉ một web listener mỗi tài khoản, mở Zalo Web trên trình duyệt sẽ dừng listener; lỗi 401/403 non-retryable; durable ingress eventId=data.msgId, lane direct/group, retry [0,100,300ms], poll 1s; Zalo không gửi lại tin khi Gateway offline; DM policy pairing/allowlist/open/disabled mặc định pairing; group allowlist + mention gating; text chunk 2000 ký tự; cảnh báo unofficial có thể khóa/ban tài khoản.

### Slide 28 — Quyết định kênh Zalo: Zalo cá nhân zca-js
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Đính chính quan trọng: 9BIZ không dùng Zalo OA. Kênh Zalo là tài khoản Zalo cá nhân kết nối qua thư viện unofficial zca-js (mô phỏng Zalo Web) và đăng nhập bằng QR. Vì vậy không có webhook, không có OA access token, không có connection_ref công khai cho Zalo, không có getUpdates polling; thay vào đó là sidecar Node giữ listener. Zalo có thể khóa/ban tài khoản; chỉ dùng tài khoản doanh nghiệp/cá nhân được phép, bắt buộc hiển thị cảnh báo rủi ro + xác nhận trước khi bật. Webhook chỉ dùng cho kênh khác như Messenger/CRM/chatbox/payment.

### Slide 29 — QR login & phiên Zalo cá nhân
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Luồng QR login: Owner vào Dashboard → Kết nối Zalo → core khởi động sidecar profile → zalo.loginQR() phát callback: type 0 QR code + image data URL, type 1 đã quét, type 2 thông tin tài khoản, type 3 mã, type 4 credentials cookie/imei/userAgent. Core chuyển QR image cho web qua SSE/WSS ngắn hạn (không log, không ghi đĩa công khai); người dùng quét bằng app Zalo; QR hết hạn → tạo lại/abort; thành công → lưu credentials vào SecretStore dưới secret_ref, không lưu trong DB/log/manifest; hiển thị tên tài khoản + cảnh báo rủi ro. Duy trì phiên: zca-js refresh cookie/imei/userAgent, core/sidecar cập nhật credentials đã mã hóa có khóa; lỗi 401/403 hoặc listener đóng do hết phiên → pause connection, báo Owner quét QR lại, job chưa gửi superseded, không retry vô hạn. Nhiều tài khoản = nhiều profile/connection độc lập, không dùng chung cookie. Logout/revoke: gọi logout/stop listener, xóa credentials khỏi SecretStore, hủy job chờ.

### Slide 30 — Kiến trúc sidecar Zalo (zca-js)
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Kiến trúc: core 9bizd (Rust) gồm usecases/zalo_connect.rs quản lý QR login + vòng đời sidecar; adapter channels/zalo_personal.rs giao tiếp IPC; queue DB và SecretStore nằm trong core. Sidecar 9biz-zalo-sidecar (Node + zca-js pin version, đóng gói SEA/bundle) chạy tiến trình con do 9bizd giám sát; giao tiếp stdio NDJSON/JSON-RPC hoặc loopback có token phiên ngắn hạn. Sidecar chỉ thực hiện QR login, listener message và sendMessage; không truy cập DB, không tự quyết định gửi khách — chỉ nghe lệnh core. Khi sidecar crash → supervisor restart có backoff; lỗi xác thực 401/403 → pause connection, yêu cầu Owner quét QR lại. Mapping: msgId, ThreadType.User/Group, uidFrom/idTo, isSelf; lane direct:<uidFrom> | group:<idTo>; IP sidecar là loopback/local.

### Slide 31 — Một tin Zalo đi qua đâu?
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Trình bày 7 bước cho Zalo cá nhân dùng zca-js: (1) sidecar Node đăng nhập QR và giữ listener api.listener.on("message") — không có webhook/OA; (2) sidecar gửi event qua IPC nội bộ (NDJSON có token phiên local) cho adapter Rust; (3) core ghi inbound_message (UNIQUE connection+msgId, payload_digest) + work_job trong một transaction rồi mới ack nội bộ sidecar; (4) worker claim job theo lane_key = direct:<uidFrom> hoặc group:<idTo>, lease 30s, heartbeat 10s; (5) chạy usecase M03-M05 ngoài transaction (model, policy, duyệt, handoff), chờ duyệt thì park lane; (6) ghi outbound_action READY->SENDING trước khi gửi lệnh send cho sidecar; sidecar gọi zca-js sendMessage, text tối đa 2000 ký tự, rate limit theo tài khoản; (7) nhận Accepted/Failed/Unknown; Accepted -> done, Unknown -> lane unknown chờ reconcile, không gửi lại mù. Nhấn mạnh: không có webhook từ Zalo; ack nội bộ không có nghĩa đã trả lời khách.

### Slide 32 — Sequence: inbound → model → outbound
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Sequence chi tiết: Khách nhắn tin trên Zalo app/Web; Zalo đẩy event listener tới sidecar zca-js (api.listener.on("message") + start); sidecar gửi event qua IPC (NDJSON) cho adapter Rust; adapter + core ghi inbound_message + work_job trong một transaction (UNIQUE connection+msgId) rồi mới ack nội bộ sidecar; worker claim job due theo lane (lease 30s, heartbeat 10s); worker chạy usecase M03–M05 ngoài transaction (model, policy, duyệt, handoff), nếu cần duyệt thì park lane và nhả lease; khi có câu trả lời ghi outbound_action READY→SENDING (action_id ổn định) trước khi gửi lệnh send cho sidecar; sidecar gọi zca-js sendMessage, text chunk 2000; trả msgId hoặc lỗi → adapter/sidecar trả receipt Accepted/Failed/Unknown; worker cập nhật: Accepted→done, Failed→retry/DLQ, Unknown→chặn lane chờ reconcile.

### Slide 33 — Ba bảng cốt lõi của queue
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Mô tả 3 bảng: inbound_message giữ sự kiện nhận, unique (connection_id, provider_event_id) + payload_digest để phát hiện trùng cùng/khác nội dung; work_job là đơn vị thực thi theo lane_key với state, priority, available_at, lease, attempts, dedupe_key; partial unique index đảm bảo 1 job chủ động mỗi lane. outbound_action là lệnh gửi ra kênh với action_id ổn định, revisions_json, state ready/sending/accepted/failed/unknown/superseded, provider_message_id. DLQ/state dead + audit, resubmit thủ công. Tất cả bảng trong main.sqlite từng workspace, viết cùng transaction với nghiệp vụ.

### Slide 34 — Enqueue & giao dịch: commit trước, xử lý sau
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Enqueue: BEGIN IMMEDIATE; INSERT INTO inbound_message (connection_id, provider_event_id, payload_digest...) — unique (connection_id, provider_event_id) chống trùng; nếu trùng cùng digest thì bỏ qua/idempotent, khác digest thì quarantine + audit; INSERT INTO work_job (id, lane_key, kind, state=queued, priority, available_at, dedupe_key...); COMMIT. Chỉ sau commit mới ack nội bộ sidecar (hoặc trả 2xx cho webhook). Transaction chỉ chạm vài dòng, giữ dưới ~50ms, bật busy_timeout, BEGIN IMMEDIATE; không gọi model/Zalo/HTTP trong transaction. Worker chạy usecase ngoài transaction; mọi lần gửi ghi outbound_action trạng thái SENDING đã commit trước khi gọi sidecar.

### Slide 35 — Claim, lease & phục hồi sau crash
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Thuật toán: enqueue trong transaction nhận event (webhook hoặc sidecar zca-js); claim job due trong BEGIN IMMEDIATE, kiểm lane chưa có job claimed/running, ưu tiên already priority; SET state=claimed, lease_token, lease_until=now+30s, attempts+1; commit. Worker chạy usecase ngoài transaction, heartbeat renew mỗi 10s. Hoàn tất cập nhật kèm điều kiện lease_token (fencing); nếu worker mất lease, update khớp 0 dòng, kết quả bỏ. Recovery quét stale claims: nếu chưa gọi nhà cung cấp thì đưa về queued; nếu đã commit SENDING thì chuyển Unknown/reconcile, không tự gửi lại. Backoff+jitter khi lỗi tạm thời; max_attempts -> dead/DLQ. Không giữ transaction khi gọi model/Zalo.

### Slide 36 — Công bằng, debounce & chống nghẽn
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Công bằng: mỗi lane tối đa 1 job chủ động; worker pool đề xuất min(8, CPU*2) có thể cấu hình; mỗi workspace và mỗi connection Zalo cá nhân có giới hạn riêng; ưu tiên duyệt/receipt/tin khách trước background; round-robin/aging để một lane không chiếm worker liên tục. Debounce 500–800ms cho cùng người/lane/quyền, giữ danh sách tin gốc, mặc định followup tuần tự, collect tùy chọn; không steer giữa nhiều người. Cap 20/lane; vượt ngưỡng: webhook trả 429/503 cho provider retry, sidecar backpressure + alert hoặc báo người, không drop im lặng. Background (báo cáo, embedding, đồng bộ CRM) dùng pool riêng.

### Slide 37 — Unknown — không gửi lại mù
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Quy tắc Unknown: worker ghi outbound_action trạng thái SENDING (action_id ổn định) và commit trước khi gửi lệnh send cho sidecar. Sidecar gọi zca-js sendMessage; nếu timeout, mất IPC hoặc không rõ đã gửi hay chưa thì adapter trả Unknown. Core đánh dấu outbound_action unknown và chặn lane (không nhận job mới cho hội thoại đó) cho đến khi reconcile: kiểm tra msgId/provider_message_id hoặc hỏi lại trạng thái hội thoại. Chỉ khi Accepted → done; Failed (chắc chắn chưa gửi) → retry với cùng action_id; Unknown không bao giờ tự retry mù vì có thể tạo tin trùng cho khách. Gửi đã ra ngoài theo SAD không thu hồi được.

### Slide 38 — Bảng lỗi & phục hồi queue
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Bảng lỗi: trùng cùng connection+provider_event_id+digest → bỏ qua/idempotent, không tạo job mới; trùng khóa khác digest → giữ bản gốc, quarantine + audit; crash sau commit inbox trước khi worker claim → worker tiếp tục thấy queued; crash khi claimed/running trước khi gửi → hết lease recovery đưa lại queued hoặc DLQ; crash sau commit SENDING → không tự gửi lại, chuyển unknown chờ reconcile; zca-js lỗi tạm thời/429/5xx → backoff+jitter, giữ thứ tự lane, hết lượt DLQ+alert; phiên Zalo hết hạn 401/403 hoặc QR hết hạn → pause connection, quét QR lại, job chưa gửi superseded; listener đóng (mở Zalo Web/mất mạng/sidecar crash) → supervisor restart + reconnect backoff, ghi nhận gap vì Zalo không gửi lại tin; tài khoản bị khóa/ban → pause/revoke, báo Owner; worker mất lease → update khớp 0 dòng, bỏ kết quả; hàng đợi đầy → webhook 429/503, sidecar backpressure + alert, không drop; revoke giữa chừng → job superseded; poison message → DLQ + resubmit có audit.

### Slide 39 — Zalo cá nhân: kiểm soát truy cập & an toàn
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Kiểm soát truy cập Zalo cá nhân: DM policy pairing | allowlist | open | disabled (mặc định pairing/allowlist), group policy allowlist + mention gating; dùng ID số uidFrom/group id, không dùng tên hiển thị (tên có thể đổi); map người gửi/nhóm → SessionKey/lane_key; phân quyền workspace vẫn do M01 quyết định; không dùng tài khoản Zalo cá nhân của nhân viên khi chưa được phép; audit kết nối/ngắt kết nối. Nội dung: text chunk tối đa 2000 ký tự; media theo giới hạn kích thước/loại, tải qua job riêng; rate limit theo tài khoản + jitter/backoff; không thu hồi được tin đã gửi; hiển thị cảnh báo unofficial + rủi ro khóa/ban và yêu cầu xác nhận trước khi bật; bị khóa/ban → pause/revoke, báo Owner, không tự tạo tài khoản mới.

### Slide 40 — Quan sát vận hành queue & Zalo
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Metrics/health: độ sâu queue theo trạng thái, tuổi job cũ nhất, số lane đang chạy, tỷ lệ claim/giây, p95 thời gian chờ (tách thời gian chờ người), retries, DLQ, unknown_send, lỗi kênh, độ trễ event → inbox commit (webhook/listener); trạng thái sidecar Zalo: sidecar_connected, qr_pending, session_invalid, listener_closed, reconnect_count, tuổi event chờ ghi inbox. CLI: 9bizd status, 9bizd queue status --json, 9bizd queue dlq list, 9bizd queue dlq resubmit <id> (audit), 9bizd queue unknown list/reconcile, 9bizd channels status. Alert: queue lag/tuổi job vượt ngưỡng, DLQ tăng, unknown_send > 0, listener_closed/session_invalid, sidecar restart nhiều lần, 429 liên tục.

### Slide 41 — Tích hợp: Hook · Plugin · Webhook · Integration · MCP
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Định nghĩa: Hook = điểm móc vào vòng đời xử lý: trước hành động (policy) hoặc sau khi giao dịch đã commit (sự kiện, thường đi qua outbox). Plugin = gói năng lực có manifest, phiên bản, capability; cài vào workspace và được cấp quyền tường minh; adapter biên dịch sẵn hiện tại, WASM/tiến trình riêng tương lai. Webhook = kênh HTTP giữa hệ thống ngoài và 9BIZ: inbound nhận sự kiện có xác minh, outbound gửi sự kiện có chữ ký; dùng cho Messenger/CRM/chatbox/thanh toán, KHÔNG dùng cho Zalo cá nhân. Integration = một kết nối đã cấu hình giữa plugin và hệ thống ngoài: secret_ref, scopes, ánh xạ sự kiện/trường, cursor đồng bộ. MCP = giao thức tool/resource; 9BIZ vừa là MCP server (catalog_price) vừa tiêu thụ MCP server ngoài có kiểm duyệt capability. SecretStore chỉ lưu tham chiếu secret_ref. Quan hệ: Integration dùng Plugin để nói chuyện với dịch vụ ngoài; Webhook là transport của Integration/Kênh; Hook là điểm gọi vào Plugin/adapter hoặc phát sự kiện ra Webhook.

### Slide 42 — Hook: pre-action & after-commit/outbox
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Hook được chia ba bề mặt: (1) pre-action policy hook: chạy trước hành động (ví dụ trước khi gửi/ghi), là guard bảo mật nên fail-closed; timeout ≤20ms, onError: pass hoặc deny (guard đặt deny); observeOnly cho hook chỉ quan sát; thứ tự (priority, plugin_id); chỉ gọi handler biên dịch sẵn/WASM có capability. (2) after-commit event hook: ghi cùng transaction nghiệp vụ vào outbox; worker đọc sau commit, retry/DLQ, không giữ transaction khi gọi ngoài; không rollback giao dịch đã commit, không gọi DB trong lúc giữ transaction khác, không tự ghi đè bảng nghiệp vụ. (3) webhook HTTP công khai: ingress /hooks/{provider}/{connection_ref} hoặc outbound subscription. Hook binding dữ liệu: hook_binding(priority, filter, enabled, onError, timeoutMs, observeOnly, capability); hook không được miễn kiểm quyền. Không cho internal hook chạy mã JS/TS toàn quyền như OpenClaw.

### Slide 43 — Plugin & kênh: manifest, vòng đời, mức tin cậy
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Plugin theo mô hình strict: manifest JSON chỉ 4 khóa hiện tại (id, kind, revision, capabilities) với deny_unknown_fields; tương lai thêm apiVersion/engines, execution profile (data/declarative/sandboxed-ui/trusted-worker hoặc built-in/WASM/process), activation (channel/provider/event), consent fingerprint; unknown key bị từ chối; JSON Schema + CLI validate. Vòng đời: cài cần grant, capability intersection; nâng revision xin thêm quyền phải duyệt lại, giữ bản cũ chạy đến khi duyệt; rollback; kill switch; content hash/artifact verification; gỡ plugin → ngừng phân phát, chặn gọi mới, delivery liên quan superseded, xóa secret_ref theo chính sách, giữ audit. Channel plugin: receive/online/send/reconcile + resolveTarget/describeCapabilities/messageSchema (đề xuất); core sở hữu shared draft/approval/delivery; plugin kênh không tự tạo tool gửi riêng. Kênh Zalo cá nhân là plugin zalo-personal-v1 gọi sidecar qua IPC, QR do zalo_connect quản lý.

### Slide 44 — Webhook inbound/outbound & SecretStore (kênh khác)
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Webhook inbound (đề xuất): route POST /hooks/{provider}/{connection_ref}; connection_ref là mã mờ, không chứa secret/workspace_id; tra sổ route ra workspace + connection + trạng thái; lấy secret_ref từ SecretStore; xác minh HMAC/chữ ký/timestamp/nonce, body ≤1 MiB, JSON; ghi webhook_inbox (connection_id, provider_event_id, payload_digest) trong transaction; cùng khóa cùng digest → 200 idempotent; khác digest → quarantine + audit 409/202; chỉ trả 2xx sau commit, lỗi DB → 503 để provider retry; worker normalize → Channel/Ingest; không tin workspace/role/agent trong payload; rate limit theo connection_ref + IP. Outbound: subscription qua API quản trị (session+CSRF), envelope JSON có eventId/type/occurredAt/data, header X-9Biz-Event/Event-Id/Timestamp/Signature HMAC-SHA256; retry backoff+jitter, 429/5xx retry, 4xx DLQ, SSRF guard (HTTPS, chặn IP private/metadata, không redirect), lease chống gửi trùng, revoke → superseded. SecretStore: DB chỉ secret_ref; DPAPI/Keychain/file ACL/Vault; rotate/delete khi revoke; không log/echo.

### Slide 45 — Integration, MCP & relay outbound
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Bảng tích hợp: Zalo cá nhân dùng sidecar zca-js (IPC), không webhook; Messenger dùng webhook Page + Send API; chatbox website nhận event bằng mã website + phiên khách riêng; Google Sheets/CRM ngoài đồng bộ poll/webhook, chống lặp external_id + cursor; thanh toán/đơn dùng webhook inbound xác minh chữ ký, không bao giờ đánh dấu đã thanh toán từ LLM; automation ra ngoài dùng hook + webhook outbound ký HMAC; MCP: 9BIZ phơi catalog_price stdio, tiêu thụ MCP ngoài sau duyệt capability. Relay outbound (bổ sung sau đối chiếu Orca/OpenClaw): máy chủ động kết nối ra relay, không mở cổng vào máy; relay nhận webhook (có thể verify ở biên), xếp hàng envelope đã scrub + grant theo call/run; local kéo về qua kênh xác thực; pairing code một lần, grant có hạn, thu hồi đóng phiên. Phù hợp 9BIZ Local sau NAT, song song topology direct /hooks sau Tunnel.

### Slide 46 — Tác động SAD & lộ trình P1 (R-04, R-05)
**Phần:** 02 · Queue bền vững & Zalo cá nhân zca-js

Tác động SAD: (1) Kênh/quyền §46/47: thay giả định Zalo OA/webhook bằng Zalo cá nhân zca-js QR + sidecar IPC, profile connection, SecretStore credentials (cookie/imei/userAgent), pause/revoke/logout xóa credentials, cảnh báo rủi ro + đồng ý; webhook chỉ cho kênh khác. (2) Dữ liệu: thêm bảng inbound_message/work_job/outbound_action/connection vào workspace 0002, connection/setup ở control 0002, giữ 0001 khớp byte. (3) Delivery/Unknown: giữ mô hình Receipt Accepted/Failed/Unknown, bổ sung lane park/reconcile, outbound_action action_id. (4) API: thêm API kết nối kênh QR/trạng thái/logout, queue/ops; cập nhật OpenAPI. (5) QA: bổ sung test tải 100 hội thoại, 10 tin/khách, trùng msgId, crash worker/sidecar, QR hết hạn/401, DLQ, hai workspace không lẫn. Lộ trình P1: R-04 queue schema + worker; R-05 Zalo cá nhân zca-js sidecar (QR/login/listener/send/session/rate limit/receipt); acceptance: QR hiển thị web + quét thành công, credentials chỉ SecretStore, listener đẩy event vào inbox bền vững, nhiều người nhắn giữ thứ tự lane, logout/revoke xóa credentials, cảnh báo rủi ro trước khi bật.

### Slide 47 — Dữ liệu: SQLite trước, PostgreSQL khi cần
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Phần 3: bằng chứng từ hai repo. OpenClaw mặc định SQLite cho hầu hết cài đặt, PostgreSQL 16–19 là lựa chọn tùy chọn cho 5 nhóm store và có thể trộn engine, không tự fallback, không thêm HA/multi-active; Orca local dùng node:sqlite, cloud relay/push dùng PostgreSQL production và SQLite cho test/local, edge dùng Durable Objects SQLite + Hyperdrive tới Postgres. 9BIZ chọn SQLite trước vì cài một lệnh; PostgreSQL khi nhiều worker/máy cùng ghi hoặc cần HA/PITR/analytics.

### Slide 48 — Câu hỏi & ràng buộc dữ liệu SAD
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

SAD hiện có: control.sqlite cấp máy (host_bootstrap, registry, hostname, setup_token/session mới) và workspaces/<id>/main.sqlite cho từng doanh nghiệp (member, lead, change_log, crm_inbox...). Mỗi workspace một DB riêng để cô lập dữ liệu và dễ backup/khôi phục/xóa; không dùng chung SQLite nhiều tenant. Ràng buộc: migrations 0001 khớp byte SAD; mọi ghi nghiệp vụ + audit + outbox trong một transaction; không giữ transaction khi gọi model/HTTP/Zalo; cài bằng một lệnh không cần cài PostgreSQL; nhưng phải có đường nâng cấp khi nhiều worker/máy cùng ghi, cần HA/PITR hoặc analytics lớn. Câu hỏi: có nên chọn một DB cho mọi nơi? Không — chọn theo vị trí triển khai.

### Slide 49 — Bằng chứng OpenClaw: SQLite mặc định, PostgreSQL tùy chọn
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

OpenClaw: docs/gateway/postgresql.md nói SQLite mặc định cho state/session/transcript (WAL), worker DB; phù hợp cài đặt local. PostgreSQL 16–19 tùy chọn cho 5 nhóm store: state, agent, workboard, logbook, team-reports; trộn engine được (một số store SQLite, một số Postgres); không tự fallback; không thêm failover/replication/several active gateways; anchor SQLite, cache, file local vẫn ở máy; connection budget ~40 cho ≤13 agent; pooler session mode, không transaction mode. Kết luận: SQLite cho single-user/embedded/offline; PostgreSQL cho multi-writer/HA/cloud.

### Slide 50 — Bằng chứng Orca: SQLite local + PostgreSQL cloud
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Orca: cloud/README nói PostgreSQL production cho cloud relay/push gateway; SQLite cho test/local relay. Local desktop dùng node:sqlite DatabaseSync với WAL, checkpoint, harden. Relay edge dùng Durable Objects SQLite cho socket/state ngắn hạn + Hyperdrive tới PostgreSQL. Connector cloud-first: máy chủ động nối ra cloud nhận việc, không mở cổng vào máy; yêu cầu chờ tới ~1 ngày khi máy offline. Kết luận: SQLite hợp local/embedded/offline; PostgreSQL hợp multi-writer/HA/cloud.

### Slide 51 — Ma trận quyết định SQLite vs PostgreSQL
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Ma trận: triển khai (SQLite: embedded, một tiến trình/máy, không server; PG: DB server hoặc managed, nhiều máy); đồng thời/ghi (SQLite một writer tuần tự, WAL đọc song song, write tx ngắn + busy_timeout; PG nhiều writer song song, MVCC, row lock); HA/PITR (SQLite backup/restore/checkpoint, không HA sẵn; PG streaming replication, PITR, managed HA); dữ liệu/analytics (SQLite vài GB/vài chục GB tùy ổ, phân tích nặng kém; PG lớn, index/partition/analytics tốt); vận hành (SQLite zero-admin, file DB + backup; PG cần cài/nâng cấp, monitor, backup, security); độ trễ (SQLite local rất thấp; PG phụ thuộc mạng nhưng ổn định); phù hợp 9BIZ (SQLite mặc định local một lệnh; PG khi nhiều worker/máy, HA/PITR, analytics).

### Slide 52 — Quyết định D4 cho 9BIZ.AI
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Quyết định D4: (1) SQLite mặc định: mỗi workspace một main.sqlite + control.sqlite cấp máy, WAL, backup dễ, zero-admin, nằm trong một lệnh cài; (2) PostgreSQL khi trigger đo được: nhiều worker/máy cùng ghi một workspace, cần HA/PITR, dữ liệu/analytics lớn, vận hành tập trung nhiều workspace trên một server; (3) Không làm: không dùng chung một SQLite cho nhiều tenant/workspace; không bắt local cài Postgres; không đặt PostgreSQL trong installer mặc định; không tự fallback/đồng bộ hai engine; không rò SQL dialect vào domain/usecases — chỉ adapters biết. Đường nâng cấp giữ nguyên ports/store contracts và migrations tương ứng.

### Slide 53 — Vận hành SQLite đúng cách
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Cấu hình SQLite: WAL mode; foreign_keys ON; busy_timeout (ví dụ 5s); synchronous NORMAL (hoặc FULL nếu cần bền tối đa); temp_store/mmap tùy chọn; file DB có ACL hạn chế, không đặt trên network FS (SMB/NFS) vì khóa file không đáng tin; checkpoint định kỳ; mỗi workspace một file DB. Quy tắc giao dịch: BEGIN IMMEDIATE cho ghi; write tx chỉ chạm vài dòng, giữ dưới ~50ms; không gọi model/HTTP/Zalo trong transaction; không để worker giữ khóa lâu. Backup: dùng SQLite backup API hoặc `.backup`/checkpoint + copy file khi không có writer, kiểm tra restore định kỳ; giữ migration version. Control DB và workspace DB tách biệt; backup theo workspace để khôi phục/cô lập/xóa dễ.

### Slide 54 — Đường nâng cấp PostgreSQL
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Đường nâng cấp: (1) giữ store ports/domain/usecases không đổi; (2) thêm adapter PostgreSQL hiện thực cùng trait Store/QueueStore, SQL dialect nằm trong adapter; (3) migration parity: cùng schema logic cho SQLite/PostgreSQL, giữ migrations 0001 cho bản hiện có và bổ sung migration mới; (4) chạy cùng bộ test queue/cursor/idempotency trên cả hai engine; (5) cấu hình deployment: mỗi workspace một schema/database trên PostgreSQL (hoặc DB chung có cột workspace nếu SAD cho phép, nhưng vẫn cô lập logic); (6) pooling session mode (nếu cần session state), backup/PITR, HA, monitoring; (7) trigger chuyển đổi tường minh, không tự fallback. Không có cross-DB transaction giữa control/workspace — giữ mô hình transaction trong từng workspace.

### Slide 55 — Tác động SAD & contracts khi đổi DB
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Tác động SAD khi đổi DB: SAD mục dữ liệu/lưu trữ bổ sung quyết định D4 (SQLite mặc định local, PostgreSQL nâng cấp theo trigger); contracts thêm migration/DDL cho queue/setup (control/workspace 0002); store ports giữ nguyên, thêm adapter PostgreSQL; API không đổi (trừ khi thêm endpoint queue/ops); backup/restore/HA thành phần vận hành; QA thêm test trên cả hai engine. Giữ nguyên: migrations 0001 khớp byte SAD; mỗi workspace một DB/cô lập; permissions M01; outbox/change_log; idempotency/Unknown; không lưu secret plaintext.

### Slide 56 — Rủi ro dữ liệu & giảm thiểu
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

Rủi ro SQLite: write contention khi quá nhiều writer → tx ngắn, WAL, busy_timeout, worker pool giới hạn, tách background pool; đặt DB trên network FS → cấm, chỉ ổ local; backup không nhất quán/copy file khi đang ghi → backup API/checkpoint, diễn tập restore; file DB bị lộ → ACL, mã hóa ổ đĩa/DPAPI cho secret; DB lớn/analytics chậm → trigger chuyển PostgreSQL. Rủi ro PostgreSQL: vận hành phức tạp, chi phí hạ tầng → chỉ bật khi cần, managed service hoặc kế hoạch vận hành; dialect drift giữa hai engine → SQL trong adapter, cùng bộ test; cross-workspace leak → mỗi workspace DB/schema, kiểm quyền ở usecase; connection storm → pooling/budget; PITR không được diễn tập → restore drill định kỳ; khóa/mất dữ liệu khi migrate → backup trước, migration có rollback.

### Slide 57 — Lộ trình P2 · R-07 & bằng chứng nghiệm thu
**Phần:** 03 · Dữ liệu: SQLite → PostgreSQL

P2: R-07 PostgreSQL portability (adapter PostgreSQL hiện thực cùng ports; migration parity; SQL dialect trong adapters), backup/restore script + diễn tập, metrics/CLI queue, nâng cấp có rollback. Bằng chứng: cùng bộ test queue/cursor/idempotency/Unknown chạy trên SQLite và PostgreSQL; backup/restore khôi phục đúng dữ liệu; dashboard/metrics queue; hướng dẫn nâng cấp không mất dữ liệu; restore drill định kỳ; tài liệu trigger chuyển đổi rõ ràng. R-08 cập nhật SAD/OpenAPI/contracts song song từ P0.

### Slide 58 — Hiện trạng, đối chiếu & lộ trình
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Phần 4 khép lại bộ tài liệu hợp nhất: so sánh trực tiếp OpenClaw – Orca – 9BIZ, bài học nên học/không copy, bảng hiện trạng mã nguồn so với thiết kế, công thức mở rộng, bản đồ tác động SAD hợp nhất, lộ trình P0–P3 với R-01…R-08 và bằng chứng nghiệm thu, các quyết định còn mở cần PO/team chốt, nguồn tham chiếu và điểm bắt đầu triển khai.

### Slide 59 — Đối chiếu OpenClaw · Orca · 9BIZ (1/2)
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

So sánh: mô hình repo (OpenClaw monorepo TS 67k entry, extensions/ 189 plugin; Orca monorepo Electron+cloud+mobile; 9BIZ Rust workspace 4 crate + 3 app); manifest (OpenClaw openclaw.plugin.json + package.json activation/setup; Orca orca-plugin.json v2 strict, engines, pluginApi, execution, capability, contribution caps; 9BIZ PluginSpec/AgentSpec nhỏ deny_unknown_fields, chưa engines/profile/schema); thực thi plugin (OpenClaw native in-process, không sandbox; Orca data/declarative/sandboxed-ui/trusted-worker; 9BIZ manifest biên dịch sẵn + adapter Rust tin cậy, chưa plugin bên thứ ba); quyền (OpenClaw plugins.enabled/allow/deny/entries + hook access flags; Orca capability enum + consent fingerprint + duyệt lại khi nâng quyền + kill list; 9BIZ Agent.grants ∩ spec.tools ∩ plugin.capabilities, chưa UI consent); hook (OpenClaw typed hooks + internal HOOK.md fire-and-forget + HTTP webhooks; Orca worker hooks onError pass/deny ≤2s + events + host API; 9BIZ luật domain cố định + EventSink báo thức, đề xuất trong integration chưa hiện thực); connector (OpenClaw extensions kênh/provider; Orca connectors cloud/local + OAuth; 9BIZ FakeChannel/FakeModel/CatalogTool).

### Slide 60 — Đối chiếu OpenClaw · Orca · 9BIZ (2/2)
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

So sánh tiếp: webhook vào (OpenClaw /hooks/wake, /hooks/agent, /hooks/mapped token riêng, idempotency 5 phút RAM, mapping/fan-out, cảnh báo prompt injection; Orca cloud route riêng envelope scrub+limit, hook live/paused, rotate secret, call start grant, local kéo outbound; 9BIZ chưa mở /hooks, chỉ Store::ingest idempotent nội bộ); webhook ra (OpenClaw automation delivery; Orca signing secret + rotate + cloud relay; 9BIZ chưa có, đề xuất HMAC+outbox+DLQ); MCP (OpenClaw mcp-relay outbound WS pairing, grant read-write/full; Orca inventory theo host, sign-in một lần, per agent/workspace, secret server-side; 9BIZ 9bizd mcp-catalog stdio một tool đọc giá); kiểm thử (OpenClaw contract test kênh/QA scenario/doctor; Orca schema validate/e2e/content hash/verification; 9BIZ 28 test Rust + 5 web + 147 check cấu trúc, migration khớp byte SAD); phù hợp 9BIZ: học registry/capability/activation/channel/mcp relay, không copy in-process hook fire-and-forget; học manifest/consent/execution profile/isolated worker/envelope/outbound relay, không copy hạ tầng desktop/cloud; phải bổ sung dần theo lộ trình, giữ đa tenant DB riêng.

### Slide 61 — Học gì — và không nên sao chép gì
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Nên học: (1) manifest strict + version + schema công khai (Orca engines/pluginApi/unknown key deny + OpenClaw activation metadata) → thêm schemas, engines, apiVersion, execution; (2) execution profile + consent theo capability (Orca data/declarative/sandboxed-ui/trusted-worker; plugin ngoài WASM/process, duyệt capability, consent fingerprint, duyệt lại nâng quyền, kill list/rollback/content hash); (3) central registry + capability ownership + lazy activation (OpenClaw register(api), activation planning; core giữ shared draft/approval/delivery, channel plugin chỉ verify/normalize/target/send/reconcile); (4) hook chain kiểm soát lỗi (Orca onError pass/deny, timeout ≤2s, ordering; guard pre-action ≤20ms fail-closed); (5) outbound relay cho Local sau NAT (Orca connectors kéo việc + OpenClaw mcp-relay); (6) webhook envelope & scrub (body ≤1MiB, header ≤1024, kind json/form/text, scrub cookie/auth/signature, truncated, route quản trị/calls riêng, operationId, grant); (7) idempotency bền vững trong DB; (8) webhook mapping/fan-out có biên; (9) MCP vòng đời & phân quyền; (10) DevEx/QC (examples, CLI validate, contract test kit, doctor); (11) queue kênh bền vững + Zalo cá nhân zca-js. Không copy: plugin native in-process/hook JS toàn quyền; idempotency RAM; mô hình một người dùng sở hữu cả máy; hệ sinh thái panel/marketplace/auto-update/cloud phức tạp; bắt buộc Orca Cloud/relay hoặc biến relay thành điểm chết.

### Slide 62 — Hiện trạng mã nguồn & khoảng trống
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Bảng hiện trạng: Lõi Rust (domain, ports, usecases workspace+inbox, adapters SQLite/security/fake channel/model/plugin/MCP; 28 test) → còn thiết kế queue schema+worker, SecretStore, Zalo cá nhân sidecar. Server (12 route /v1, WSS /v1/events, host routing, cookie/CSRF/Origin/rate limit, phục vụ web dist từ đĩa, CLI demo/serve/agent-demo/mcp-catalog) → còn asset nhúng R-01, /setup/* + /healthz, worker nền, installer/service, API kết nối kênh/QR Zalo. Web (React login, /join, dashboard lead/lời mời/khóa, WSS sync; 5 test Node) → còn Setup wizard, cấu hình kết nối/Zalo QR, queue/ops UI. Desktop/Tunnel (desktop vỏ mở browser; tunnel mới validate config) → desktop optional; tunnel thật ngoài phạm vi. DB (migrations 0001 khớp byte SAD; SQLite workspace tách 2 tenant demo) → có 0002 queue/setup; PostgreSQL chưa có; backup/khôi phục tự động. Install (chưa có installer; chạy npm run dev/cargo run) → một lệnh cài, artifact ký, service, setup link. Hạ tầng kênh (FakeChannel verify binding/idempotent/[unknown], FakeModel, CatalogMcp stdio) → webhook công khai /hooks cho Messenger/CRM, sidecar Zalo zca-js QR, rate limit/session, delivery worker.

### Slide 63 — Mở rộng nhanh: thêm gì, đặt ở đâu, kiểm gì
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Công thức mở rộng: thêm module nghiệp vụ M08 → khai báo kiểu/luật thuần trong domain/src/<module>.rs, test unit; thêm trait port nếu cần I/O; usecases điều phối; adapter SQLite; đăng ký check-structure. Thêm agent → file JSON trong agents/ đúng AgentSpec, thêm vào nơi cấu hình Agent { spec, enabled, grants, budget_units, policy_revision }, grant tường minh, test quyền. Thêm plugin → plugins/<id>.json chỉ 4 khóa id/kind/revision/capabilities (không trường thừa/bí mật), include_str! vào BUILTIN, hiện thực adapter cùng capability, cập nhật agent manifest/demo grant, test PluginRegistry::authorize. Thêm kênh → tách channels/ khi có ≥2 kênh thật; adapter hiện thực Channel receive/online/send/reconcile; kênh webhook xác minh trước khi receive; Zalo cá nhân dùng sidecar IPC; test biên nhận Unknown/Failed. Thêm MCP tool → method vào impl CatalogMcp đang có (không tạo impl thứ hai cùng router), input deny_unknown_fields, read-only/ghi cần duyệt. Thêm migration → đánh số tuần tự, không sửa 0001, test nâng cấp. Thêm màn hình web → apps/web/src + client; typecheck/test. Thêm test/ADR → unit trong module, integration tests/, check-structure; ADR ghi quyết định.

### Slide 64 — Bản đồ tác động SAD hợp nhất
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Bản đồ tác động SAD: (1) Cài đặt & đóng gói: MSI/WebView2/desktop → installer một lệnh + binary ký + service, giữ không cần Node/Rust/DB server; (2) Setup/Owner: onboarding desktop → /setup#<token> + usecase setup Rust, giữ M01/Argon2id/audit/setup khóa; (3) API/bảo mật: thêm /setup/*, /healthz, queue/ops, cập nhật OpenAPI, giữ cookie/CSRF/Origin/rate limit/no anonymous Owner; (4) Dữ liệu: SQLite default local + PostgreSQL nâng cấp theo trigger, thêm bảng queue/setup/connection 0002, giữ 0001 byte-identical + tách DB workspace; (5) Kênh/quyền: Zalo cá nhân zca-js QR + sidecar IPC thay Zalo OA/webhook, thêm 1 web listener/tài khoản, credentials SecretStore, cảnh báo rủi ro + consent, giữ SessionKey/lane/audit/không tin payload; (6) Queue/outbox: thêm inbound_message/work_job/outbound_action, lease 30s/heartbeat 10s, retry/DLQ, Unknown chặn lane, giữ outbox/Receipt/idempotency/no tx during external call; (7) QA/evidence: thay test Desktop/4G bằng VM sạch cài một lệnh, reboot tự lên, setup web browser/phone, token 410, queue tests 100 hội thoại, trùng msgId, crash worker/sidecar, DLQ, hai workspace không lẫn; (8) Contracts: cập nhật SAD/OpenAPI/Sprint-0/QA-EVIDENCE, giữ 0001 khớp byte; R-08 chạy song song.

### Slide 65 — Lộ trình hợp nhất R-01…R-08
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Lộ trình: P0 Web-first install: R-01 nhúng web vào binary + asset hash, R-06 desktop optional/không nằm default-members, R-02 installer POSIX/PowerShell + manifest/SHA/sig, R-03 web setup wizard + token một lần; bằng chứng VM sạch không Node/Rust/Postgres, một lệnh, setup web, reboot vẫn chạy, đóng browser không ảnh hưởng. P1 Queue & Zalo cá nhân: R-04 schema/worker SQLite (domain/messaging, ports/queue, sqlite queue/worker, usecases/channel_worker), R-05 Zalo cá nhân zca-js sidecar (QR/login/listener/send/session/rate limit/receipt/SecretStore); test 100 hội thoại, trùng msgId 1 tin, kill worker/sidecar resume, QR hết hạn/401 pause, Unknown chặn lane, DLQ, hai workspace không lẫn. P2 DB & vận hành: R-07 PostgreSQL portability + cùng contract/test SQLite/Postgres, backup/restore, metrics/CLI queue. P3 Kênh & tích hợp: Messenger/website, OAuth/SecretStore, hook/plugin/webhook outbound, MCP ngoài, plugin consent. R-08 cập nhật SAD/OpenAPI/contracts/QA evidence song song từ P0.

### Slide 66 — Bằng chứng nghiệm thu theo giai đoạn
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Bằng chứng: P0 VM sạch không Node/Rust/Postgres chạy một lệnh → in URL; web setup từ browser; setup từ điện thoại qua Tunnel; token hết hạn/dùng lại 410; setup khóa sau hoàn tất; reboot service tự lên; đóng browser không ảnh hưởng; artifact checksum/sig verify; cài lại giữ dữ liệu. P1 queue/Zalo: 100 hội thoại đồng thời, 10 tin/khách giữ thứ tự từng lane; trùng msgId ⇒ 1 tin; kill worker/sidecar giữa xử lý ⇒ resume; QR hết hạn/401 ⇒ pause + re-login; credentials chỉ SecretStore; Unknown chặn lane; DLQ có audit; hai workspace không lẫn; logout xóa credentials. P2: cùng bộ test SQLite/PostgreSQL xanh; backup/restore khôi phục đúng + diễn tập; metrics/CLI queue; nâng cấp không mất dữ liệu. P3: webhook verify/sign/retry/SSRF; plugin consent/revoke; MCP capability/approval; nhiều kênh không lẫn dữ liệu. R-08: SAD/OpenAPI/contracts cập nhật, migrations 0001 khớp byte.

### Slide 67 — Quyết định còn mở & rủi ro cần PO chốt
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Quyết định còn mở: (1) chấp nhận Zalo cá nhân unofficial zca-js + rủi ro khóa/ban, tài khoản nào được dùng; (2) bỏ desktop-first/đặt apps/desktop optional; (3) setup token 30 phút, một lần, fragment URL, chỉ loopback/Tunnel; (4) queue defaults: worker pool min(8, CPU*2), cap 20/lane, debounce 500–800ms, lease 30s/heartbeat 10s; (5) trigger PostgreSQL cụ thể; (6) phạm vi R-05 (một tài khoản hay nhiều profile), đóng gói sidecar SEA hay tải riêng; (7) mức đầu tư hook/plugin/webhook/MCP (P3) và sandbox plugin; (8) kênh ưu tiên sau Zalo (Messenger/website). Rủi ro: Zalo ban/lock/không resend offline; SQLite write contention/backup; webhook URL lộ/SSRF; plugin tin cậy; scope creep; không có bằng chứng QA. Giảm thiểu: cảnh báo/consent, kill switch/pause, WAL/tx ngắn/backup test, HMAC/TTL/SSRF guard, manifest/consent/sandbox, lộ trình nhỏ có bằng chứng.

### Slide 68 — Nguồn & truy vết
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Nguồn nội bộ: SAD Local docs/sad/9BIZ-Local-SAD.vi.md + contracts + migrations 0001; 9biz-architecture.vi.md; 9biz-source-architecture.vi.md; 9biz-source-tree.vi.md; 9biz-integration.vi.md; 9biz-openclaw-orca-analysis.vi.md; RD v1.1 9BIZ-RD.vi.md + pptx. Nguồn ngoài: OpenClaw github.com/openclaw/openclaw (tree SHA 10f87ed…, docs plugins/architecture, plugin-sdk, hooks, webhooks, mcp-relay, channels/zalouser, extensions/zalouser, extensions/zalo, source src/plugins, src/channels/message/ingress-queue, src/auto-reply/inbound-debounce, crates); Orca github.com/stablyai/orca (tree SHA 1aca67d…, docs reference plugin-manifest/host-api/isolated-frames, bots/connectors, mcp-servers, hooks-memory, cloud connector-contract, connector-wake, src/main/plugins, docs/schemas/plugins, examples/plugins); zca-js github.com/RFS-ADRENO/zca-js README + zca-js 2.2.0 trong extensions/zalouser/package.json. Độ tin cậy: tree OpenClaw bị GitHub cắt (truncated), số liệu là phần trả về; tài liệu thay đổi nhanh, ghi ngày khảo sát; đây là phân tích cấu trúc/cơ chế, chưa chạy benchmark hay mã hai repo.

### Slide 69 — Chốt lại & bắt đầu từ đâu
**Phần:** 04 · Hiện trạng, đối chiếu & lộ trình

Chốt: (1) Webapp-first: một lệnh chỉ cài + web setup token một lần; 9bizd một binary Rust phục vụ web/API/WSS/worker. (2) Queue bền vững theo lane + Zalo cá nhân dùng zca-js QR login sidecar (không Zalo OA/webhook); Unknown chặn lane, credentials chỉ SecretStore. (3) SQLite mặc định local từng workspace; PostgreSQL khi nhiều writer/HA/PITR/analytics. Giữ bất biến SAD M01–M07, quyền, tách DB, outbox, idempotency/Unknown, migrations 0001 khớp byte. Bộ tài liệu gồm 2 file: 9BIZ-Architecture-Full.vi.pptx (deck đầy đủ, không giới hạn slide) + 9BIZ-Architecture-Full.vi.md (chi tiết cho agent/người đọc). Bước tiếp theo: PO chốt D1–D4 + chính sách tài khoản Zalo; triển khai R-01 → R-06 → R-02 → R-03 → R-04 → R-05; R-08 cập nhật SAD/contracts/QA song song. Code hiện tại giữ 28 test Rust + 5 test web + 147 check cấu trúc.


