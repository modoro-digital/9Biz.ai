# 9BIZ.AI — Tài liệu RD (Research & Design) v1.1

**Ngày:** 25/12/2026 · **Trạng thái:** đề xuất cập nhật SAD Local · **Cặp tài liệu RD:** [9BIZ-RD.vi.pptx](9BIZ-RD.vi.pptx) (20 slide, kèm hình minh họa + speaker notes) và tệp MD này.

> **Đính chính kênh Zalo (25/12/2026):** 9BIZ **không dùng Zalo OA**. Kênh Zalo là **Zalo cá nhân qua `zca-js` + đăng nhập QR** (unofficial, có rủi ro khóa/ban tài khoản). Vì vậy Zalo cá nhân **không có webhook/OA token**: dùng **sidecar zca-js** giữ listener, đẩy event vào inbox bền vững; webhook chỉ dùng cho kênh khác (Messenger, CRM, chatbox...). Chi tiết tại §5.6.

> **Quy ước cho agent/người đọc**
> - `MUST` = bắt buộc; `SHOULD` = nên làm, có thể hoãn nếu ghi lý do; `MAY` = tùy chọn.
> - “Hiện có” = đã có trong mã nguồn tại thời điểm 25/12/2026; “Đề xuất” = thiết kế chưa hiện thực, **không được mô tả như đã xong**.
> - Mã quyết định: `D1…D6`; hạng mục triển khai: `R-01…`; nguồn ngoài ghi tại §12.
> - Khi xung đột với tài liệu cũ: tệp RD này thay thế định hướng **desktop-first** trong `docs/sad/` và bổ sung cho [9biz-integration.vi.md](../architecture/9biz-integration.vi.md); các hợp đồng SQL/OpenAPI đã khóa vẫn là nguồn chuẩn cho API hiện có.

---

## 1. Tóm tắt điều hành — 6 quyết định

| Mã | Quyết định | Hệ quả chính |
|---|---|---|
| **D1** | **Webapp-first.** Sản phẩm chính là webapp chạy trên daemon nội bộ; **một lệnh chỉ cài đặt** (giống Ollama/9Router/OpenClaw ở ý tưởng one-liner), **không hỏi cấu hình trong terminal**, không tự chạy onboarding CLI. Sau khi cài, lệnh in URL; người dùng **mở link webapp** để setup. | Bỏ desktop khỏi đường cài đặt mặc định; web là giao diện chính (desktop và mobile là vỏ tùy chọn/PWA sau này). |
| **D2** | **Một binary `9bizd` phục vụ web + API/WSS + worker nền.** Asset web được build rồi nhúng vào binary; không cần Node/Rust/DB server trên máy người dùng. Kênh Zalo cá nhân dùng **sidecar zca-js đóng gói kèm** (SEA/bundle, không bắt cài Node). | Bản phát hành theo OS/arch; service chạy nền; loopback `127.0.0.1:8787`; Tunnel là tùy chọn truy cập từ xa. |
| **D3** | **Queue worker bền vững trong SQLite workspace**: `inbound_message` (nhận, khử trùng) → `work_job` theo `lane_key` (mỗi hội thoại một job chủ động) → model/policy/duyệt → `outbound_action` (gửi có `action_id`, biên nhận `Accepted/Failed/Unknown`). | Chịu được nhiều người nhắn Zalo cá nhân (zca-js); thứ tự trong một hội thoại; song song giữa các hội thoại; crash vẫn tiếp tục; không giữ transaction khi gọi Zalo/model. |
| **D4** | **SQLite mặc định cho bản local/self-host mỗi Workspace một DB**; giữ cổng `Store` + migration để chuyển **PostgreSQL** cho cloud/đa workspace/tải ghi cao. Không dùng chung một SQLite cho nhiều doanh nghiệp. | Không cần cài PostgreSQL khi cài một lệnh; có đường nâng cấp rõ ràng khi scale; test hợp đồng hai dialect. |
| **D5** | **Cập nhật SAD Local**: thay tiêu chí “đóng Desktop / 4G mở Desktop” bằng “cài một lệnh trên máy chủ, mở webapp từ browser (kể cả điện thoại)”; giữ nguyên lõi M01–M02, quyền, tách DB, lời mời, outbox. | Sửa KT01/DO01–DO04/QA-EVIDENCE/OpenAPI; thêm hợp đồng setup token + queue; không phá vỡ 12 API hiện có. |
| **D6** | **Mọi tài liệu RD phát hành theo cặp**: 1 file slide 15–20 trang có hình minh họa + 1 file MD chi tiết cho agent; đặt tại `docs/rd/`. | Bản này là cặp đầu tiên: `9BIZ-RD.vi.md` + `9BIZ-RD.vi.pptx`. |

**Kết luận ngắn:** 9BIZ.AI không phải “desktop app có web kèm”, mà là **webapp tự cài như một dịch vụ nền**; phần khó nhất để chịu tải là **queue nhận/gửi tin theo hội thoại**, và phần dữ liệu nên đi theo mô hình **SQLite-local trước, PostgreSQL khi lên cloud** — đúng như cả OpenClaw và Orca đang làm.

---

## 2. Căn cứ nghiên cứu (tóm tắt có dẫn nguồn)

### 2.1 Mẫu lệnh cài & setup

| Sản phẩm | Lệnh cài một dòng | Sau khi cài | Bài học cho 9BIZ |
|---|---|---|---|
| **OpenClaw** | `curl -fsSL https://openclaw.ai/install.sh \| bash`; Windows `iwr .../install.ps1 \| iex` | Tự cài Node/Git, cài package; mặc định **chạy onboarding** (CLI/browser); có `--no-onboard` để chỉ cài; có update/doctor/daemon (`gateway install`) | Có một lệnh + kiểm nền tảng + service; nhưng 9BIZ **không chạy onboarding CLI**: cài xong in URL, setup trên web. |
| **Ollama** | `curl -fsSL https://ollama.com/install.sh \| sh` | Script `set -eu`, phát hiện OS/arch, tải artifact, cài binary, tạo user/group + **service nền**; không có wizard setup; người dùng chạy tiếp lệnh/UI khác | Mẫu “install-only” rất gần D1: cài service xong là hết; không hỏi gì. 9BIZ bổ sung kiểm SHA-256/chữ ký và in link web. |
| **9Router** | `npm install -g 9router` (hoặc Docker/self-host) | Dashboard mở ở `http://localhost:20128`; API OpenAI-compatible `/v1`; cấu hình provider trong web | Mẫu “một cổng + web dashboard”; 9BIZ không phụ thuộc Node runtime trên máy người dùng nếu phát hành binary Rust. |
| **Orca** | App desktop cài theo gói (không phải one-liner CLI) | Desktop + cloud relay; web/phone kết nối qua relay | Không copy mô hình cài desktop; chỉ học **relay outbound, consent, SQLite local + PostgreSQL cloud**. |

**Chốt D1:** lệnh cài của 9BIZ **chỉ cài + chạy dịch vụ + in link**; không có hỏi email/mật khẩu/model/channel trong terminal. Setup là **web wizard**.

### 2.2 Cơ chế queue/worker (bằng chứng)

**OpenClaw**
- `docs/concepts/queue.md`: **mỗi session một agent turn tại một thời điểm**; nhiều session chạy song song đến `maxConcurrent`. Chế độ xếp hàng: `steer` (mặc định, chèn vào turn đang chạy ở bước kế), `followup` (turn riêng sau khi xong), `collect` (gộp tin tương thích sau debounce), `interrupt` (hủy turn). `cap` mặc định 20, `drop: summarize|old|new`, debounce mặc định 500ms, có override theo kênh/session.
- **Bền vững:** tin gửi qua `chat.send` được lưu trước khi ack; kênh có **durable intake** giữ bản ghi tới khi turn nhận; restart/crash có resume một turn bị ngắt, tin trong transcript không chạy lại; tin lỗi trước khi bắt đầu chỉ bị gạt sau **8 lần lỗi + 24 giờ**.
- **Tách nguồn lực:** cron/background có sức chứa riêng để không chặn trả lời; foreground có thể vượt background giới hạn 15–30 giây; **không ngắt turn đang chạy** vì ưu tiên.
- **Ingress queue bền vững (`src/channels/message/ingress-queue*`):** hàng đợi theo `(channelId, accountId)` lưu SQLite/PostgreSQL; có `enqueue`, `enqueueBatch`, `enqueueAndClaim`, `claim`, `claimNext`, `renew/refresh`, `complete`, `release`, `fail`, `resubmit`, `prune`; bản ghi có `id, payload, metadata, receivedAt, laneKey, attempts, lastError`, claim có `token/ownerId/claimedAt`; có dead-letter, chống trùng (accepted/pending/claimed/completed/failed) và TTL/giới hạn số mục. Worker chạy thao tác DB trong worker operation có snapshot/transaction.
- **Kênh webhook (`extensions/zalo/src/monitor.webhook.ts` — Zalo Bot API; tương tự Messenger/CRM):** fixed-window rate limit theo đường dẫn+IP, anomaly tracker, xác thực header `x-bot-api-secret-token` bằng so sánh an toàn, yêu cầu JSON, body tối đa 1 MiB, timeout 30s; chấp nhận vào **spool bền vững** rồi mới trả `200 ok` kèm `x-openclaw-delivery-accepted: durable`; lỗi nhận trả 500 để nhà cung cấp thử lại. Ngoài webhook còn `getUpdates` polling. **Đây là mẫu cho kênh có webhook, không phải Zalo cá nhân.**
- **Zalo cá nhân (`extensions/zalouser`, `zca-js` 2.2.0):** đăng nhập QR bằng `zalo.loginQR()` (callback type 0 = QR code/image, 1 = đã quét, 2 = thông tin tài khoản, 3 = mã, 4 = credentials `cookie/imei/userAgent`); credentials được lưu keyed store và refresh khi đổi; listener `api.listener.on("message")` + `start({retryOnClose})`; **chỉ một web listener mỗi tài khoản** (mở Zalo Web sẽ dừng listener); durable ingress queue nhận message với `eventId = data.msgId`, `laneKey = direct:<uidFrom> | group:<idTo>`, poll 1s, append retry `[0,100,300ms]`, lỗi 401/403 là non-retryable; tài liệu ghi rõ **Zalo không gửi lại tin đến khi Gateway offline**; DM policy `pairing|allowlist|open|disabled`, group allowlist + mention gating; text chunk 2000 ký tự; cảnh báo **unofficial, có thể bị khóa/ban tài khoản**.
- Debounce (`src/auto-reply/inbound-debounce.ts`): gom tin theo khoảng thời gian, có lifecycle admission/deferred/heartbeat/abandoned/dropped.

**Orca**
- Không phải nền tảng CSKH đa tenant; nhưng có các mẫu queue đáng học:
  - `cloud/apps/push/src/database/durable-push-schema.ts`: bảng `push_delivery_batches` có `state, due_at, expires_at, lease_token, lease_until, attempts`, worker quét `due_at`; `DurablePushWorker` chạy drain có giới hạn (`WORKER_DRAINS`), heartbeat gia hạn lease mỗi 10 giây, retry backoff `min(30s, 1s * 2^attempts)`, kiểm `expiresAt` trước khi gửi; per-host quota; provider outcome `sent/error/retryable`.
  - `src/main/connector-cloud/connector-wake-channel.ts`: máy chủ động mở **outbound socket/long-poll** tới relay; backoff có jitter/retry floor, sys-resume, token renew; khi mất socket vẫn long-poll; cloud giữ socket, không buộc mở cổng vào máy.
  - `src/main/external-conversations/local-turn-reply-queue.ts`: **queue cục bộ bền vững** cho reply cuối turn (key theo `account + deliveryId`, chống trùng, retry 1s→30s, lưu journal trước khi gửi).
  - `cloud/apps/connector-wake` là Durable Object **chỉ giữ socket/không ghi storage lâu dài**; contract webhook có route quản trị, envelope scrub, call/run grant (§4 analysis).

**Kết luận cho 9BIZ:** dùng **durable inbox + lane per conversation + outbound delivery**, không dùng queue chỉ trong RAM. Mỗi hội thoại một job; các hội thoại khác nhau chạy song song; không giữ transaction khi gọi model/Zalo; `Unknown` phải đối soát trước khi thử lại.

### 2.3 Cơ sở dữ liệu: OpenClaw và Orca dùng gì, vì sao?

| Sản phẩm | Local / mặc định | Cloud / quy mô lớn | Lý do & điều kiện |
|---|---|---|---|
| **OpenClaw** | **SQLite mặc định** (state DB, session/transcript SQLite, WAL, worker DB...) | **PostgreSQL 16–19 là lựa chọn tùy chọn** cho 5 nhóm store: `state`, `agent`, `workboard`, `logbook`, `team-reports`; có thể trộn engine theo nhóm | `docs/gateway/postgresql.md`: SQLite cho hầu hết cài đặt; PostgreSQL khi muốn DB riêng được quản lý, backup/availability bên ngoài, memory/transcript search với `pg_trgm`/`unaccent`/`vector`; **không tự fallback**; không thêm failover/replication/multi-active Gateway; vẫn giữ anchor SQLite + cache/file local; cần ~40 connection cho ≤13 agent; pooler chỉ session mode |
| **Orca** | **SQLite** qua `node:sqlite` (`DatabaseSync`, WAL/checkpoint, row cache, harden files); test local dùng SQLite | **PostgreSQL ở production** cho `relay` và `push` (`ORCA_RELAY_TEST_POSTGRES_URL` cho test PG); Cloudflare `relay-edge`/`connector-wake` dùng **Durable Objects (SQLite-backed)** giữ socket/ngắn hạn + **Hyperdrive → PostgreSQL** cho dữ liệu bền | `cloud/README.md`: “PostgreSQL in production, SQLite for tests and local development”; cloud cần nhiều host/người dùng, lease/transaction/quota mang tính đồng thời cao; desktop single-user dùng SQLite vì nhúng sẵn, 0 vận hành, file đơn giản |

**Vì sao không “một DB cho tất cả”:**
- SQLite thắng ở **nhúng, offline, một người dùng/một workspace, sao lưu bằng tệp, ACID + WAL, không cần cài dịch vụ**; phù hợp lệnh cài một dòng D1. Giới hạn: **một writer** mỗi DB tại một thời điểm, `busy` khi ghi nóng, không phù hợp nhiều worker/máy cùng ghi hoặc analytics/scan lớn; **không đặt trên network filesystem**.
- PostgreSQL thắng khi **nhiều tiến trình/máy cùng ghi**, cần isolation/role per tenant, HADR/backup chuyên nghiệp, connection pool, `FOR UPDATE SKIP LOCKED` cho queue, extension tìm kiếm; đổi lại cần cài đặt, vận hành, connection budget, TLS/secret, migration riêng.

**Chốt D4 cho 9BIZ:** xem §7.

---

## 3. Kiến trúc mục tiêu webapp-first

### 3.1 Sơ đồ triển khai một máy

```mermaid
flowchart LR
  subgraph User["Người dùng"]
    B["Trình duyệt web (máy/điện thoại)"]
  end
  subgraph Host["Máy chủ nội bộ (máy Owner / VPS / mini PC)"]
    I["Lệnh cài một lần (install.sh / install.ps1)"] --> S["Dịch vụ nền 9bizd"]
    S --> W["Web app nhúng (SPA + /setup + /v1 + /v1/events)"]
    S --> K["Worker nền (queue nhận/gửi tin)"]
    S --> C[("control.sqlite")]
    S --> D[("workspaces/<id>/main.sqlite")]
    S --> SEC["SecretStore (DPAPI / Keychain / file ACL)"]
    S --> ZS["Sidecar Zalo (zca-js, tùy chọn)"]
    T["9biz-tunnel (tùy chọn)"] -.-> S
  end
  TUN["Cloudflare Tunnel / Reverse proxy (tùy chọn)"] --> T
  B -->|"loopback hoặc HTTPS/WSS qua Tunnel"| W
  ZS <-->|"QR login + listener/send (outbound)"| ZALO["Zalo cá nhân"]
  K -->|"HTTPS API"| EXT["Messenger / CRM / ..."]
  EXT -->|"webhook (qua Tunnel)"| W
```

- **Không cần Desktop** để cài, chạy hay setup. `apps/desktop` chỉ còn là vỏ tùy chọn/không nằm trong bản cài mặc định (xem §4).
- `9bizd` bind loopback `127.0.0.1:8787` mặc định. Muốn remote: dùng Tunnel/reverse proxy có TLS; hoặc cấu hình listen nội bộ tường minh (không tự mở `0.0.0.0`).
- Một binary gồm: HTTP/WS server, asset web nhúng, usecases, adapters SQLite/security/fake hoặc thật, worker process in-process. Có thể chạy worker riêng (`9bizd worker`) khi cần cô lập.
- **Zalo cá nhân không có webhook/OA:** core giao tiếp với **sidecar zca-js** qua IPC nội bộ; sidecar giữ QR login + listener + gửi tin, không truy cập DB. Sidecar là gói ký tùy chọn tải khi Owner bật kênh Zalo (hoặc bundle sẵn trong bản phát hành nếu chấp nhận kích thước).
- **Setup luôn qua web**: `http://127.0.0.1:8787/` (hoặc link Tunnel) mở wizard nếu chưa có Owner.

### 3.2 Luồng build & phát hành (single artifact)

| Bước | Lệnh/đầu ra đề xuất | Ghi chú |
|---|---|---|
| Build web | `npm run build:web` → `apps/web/dist/` | React/Vite hiện có |
| Nhúng web | `build.rs` của `apps/server` hoặc crate `rust-embed`/`include_dir` đọc `apps/web/dist` | **Đề xuất** (hiện server đang đọc đĩa `apps/web/dist` runtime) |
| Build binary release | `cargo build --release --locked -p ninebiz-server` → `target/release/9bizd` | Không cần Node khi chạy core |
| Sidecar Zalo (tùy chọn) | `sidecars/zalo` (Node + `zca-js` bundle/SEA) → `9biz-zalo-sidecar-<os>-<arch>` + hash + ký | Chỉ tải khi Owner bật kênh Zalo; không cần cài Node trên máy đích |
| Đóng gói | `scripts/release/build.mjs` → `9bizd-<version>-<os>-<arch>.tar.gz/.zip` + `SHA256SUMS` + `.sig` (Ed25519) + `manifest.json` | Đề xuất; `manifest.json` có version, channel, hash, sig, URL |
| Cài đặt | `install.sh`/`install.ps1` tải manifest + artifact | Một lệnh; không cần compiler/Node/Postgres |

**Không build desktop trong pipeline mặc định.** Nếu giữ `apps/desktop`, nó phải nằm ngoài `default-members`/script `install`, tài liệu ghi rõ “legacy/optional”.

### 3.3 Lệnh cài một dòng (đề xuất)

```bash
# macOS / Linux / WSL (ví dụ, chưa phát hành)
curl -fsSL https://get.9biz.ai/install.sh | sh

# Windows PowerShell
irm https://get.9biz.ai/install.ps1 | iex
```

Cờ hỗ trợ tối thiểu (không có cờ setup/onboarding): `--version <x>`/`-Version`, `--channel stable|beta`, `--data-dir <path>`, `--port <n>`, `--dry-run`, `--no-service`, `--help`. Mặc định: cài vào thư mục người dùng (`~/.9biz/bin` / `%LOCALAPPDATA%\9biz\bin`), dữ liệu `~/.9biz/data` / `%LOCALAPPDATA%\9biz\data`; có thể dùng `sudo`/UAC để đặt service hệ thống nếu chọn.

**Luồng thực thi MUST:**

1. Phát hiện OS/arch; kiểm TLS tới domain cài đặt; không tải từ URL do người dùng truyền tùy ý nếu không có cờ nội bộ.
2. Tải `manifest.json` của kênh; chọn artifact đúng OS/arch/version.
3. Tải artifact + `SHA256SUMS` + chữ ký; **xác minh hash và chữ ký** trước khi giải nén/chạy. Sai ⇒ dừng, không ghi đè bản đang chạy.
4. Giải nén vào thư mục phiên bản (`releases/<version>/`), kiểm quyền tệp; chuyển `current` atomically (symlink/junction hoặc đổi tên).
5. Tạo thư mục dữ liệu/log có ACL hạn chế; **không xóa/ghi đè dữ liệu người dùng** khi cài lại/ nâng cấp.
6. Cài/refresh service nền: systemd user unit (Linux/WSL), LaunchAgent (macOS), Scheduled Task/Service (Windows). Service chạy `9bizd run --bind 127.0.0.1:8787 --data <data-dir>`; tự restart khi lỗi; bật sau reboot. Nếu người dùng chọn foreground thì in hướng dẫn chạy tay.
7. Khởi động/khởi động lại service; chờ health check `GET /healthz` (tối đa ví dụ 30 s); nếu fail ⇒ in log đã lọc + gợi ý, thoát mã lỗi (có thể rollback bản cũ nếu nâng cấp).
8. Nếu chưa có Owner: sinh **setup token** một lần, lưu digest vào `control.sqlite` (hạn ví dụ 30 phút, dùng một lần), in URL setup dạng `http://127.0.0.1:8787/setup#<token>` (fragment không gửi lên server/log). Nếu đã setup: chỉ in URL web thường.
9. In thông tin ngắn: phiên bản, dữ liệu ở đâu, URL web, lệnh `9bizd status|logs|stop|update|uninstall`; **thoát 0**. Không mở browser, không hỏi câu hỏi, không gọi model/kênh.

**Ví dụ đầu ra (đề xuất):**

```text
9BIZ.AI v0.1.0 installed and running.
Web app:    http://127.0.0.1:8787/
Setup:      http://127.0.0.1:8787/setup#<one-time-token>
Data:       ~/.9biz/data (control.sqlite + workspaces/)
Service:    systemd --user 9bizd (running)
Next:       open the Setup URL in your browser to create the Owner account.
```

**Yêu cầu an toàn/cài đặt:**
- Setup token: sinh từ CSPRNG, chỉ lưu digest + hạn + trạng thái; so sánh hằng-thời-gian; dùng một lần; hết hạn/đã dùng trả 410; **chỉ chấp nhận từ loopback** (hoặc yêu cầu Tunnel + token hợp lệ, không mở setup công khai). Nếu phát hiện request ngoài loopback chưa có token ⇒ 403/404 gọn.
- Tuyệt đối không có endpoint tạo Owner/ Workspace ẩn danh; không nhận role/isLocal từ JSON; không expose `/workspaces` HTTP (SAD hiện tại giữ nguyên).
- Cài lại = update idempotent giữ dữ liệu; `--dry-run` không thay đổi gì; lỗi giữa chừng không để service trỏ binary dở dang.
- Gỡ cài (`uninstall`) mặc định chỉ gỡ service/binary, **không xóa dữ liệu**; xóa dữ liệu cần cờ rõ ràng + xác nhận.
- Không log token, cookie, nội dung chat; log kỹ thuật xoay vòng có giới hạn.

### 3.4 Setup web wizard (sau khi mở link)

```mermaid
sequenceDiagram
  actor O as Owner
  participant W as Webapp /setup
  participant S as 9bizd
  participant DB as control.sqlite + workspace
  O->>W: Mở /setup#<setup-token>
  W->>S: POST /setup/claim {token} (Origin + rate limit)
  S->>DB: kiểm digest, hạn, trạng thái; tạo setup_session ngắn hạn
  S-->>W: OK (cookie setup-only, không phải phiên nhân viên)
  W->>S: POST /setup/complete {workspaceName, ownerEmail, password, timezone}
  S->>DB: TX tạo workspace + owner (Argon2id) + audit; vô hiệu setup token
  S-->>W: 201; chuyển tới /login
  O->>W: Đăng nhập → Dashboard → có thể cấu hình AI/kênh sau
```

- Bước 1: token (nếu thiếu/sai: thông báo chung, không lộ chi tiết; rate limit theo IP/token). Có thể kiểm tra token bằng POST thay vì đưa vào query.
- Bước 2: tên doanh nghiệp/workspace, email Owner, mật khẩu ≥15 ký tự (theo `domain::identity::validate_new_password`), múi giờ; hiển thị điều khoản/độ tin cậy.
- Bước 3: tùy chọn cấu hình AI (có thể bỏ qua) và kênh (Zalo cá nhân qua QR zca-js, Messenger — có thể bỏ qua, vào Dashboard cấu hình sau).
- Bước 4: hoàn tất; tạo Owner + workspace trong transaction giống M01 (hoặc gọi usecase provisioning); chuyển login/dashboard. Không tạo phiên Owner trước khi commit.
- Sau setup, mọi thứ dùng phiên cookie hiện có (`__Host-9biz`) + CSRF; setup endpoint bị vô hiệu hóa.

### 3.5 Thay đổi so với định hướng cũ

| Hạng mục | Trước (SAD Local/desktop-first) | Sau (RD v1.1) |
|---|---|---|
| Giao diện chính | Desktop (Tauri/WebView2), Owner dùng Desktop; web cho nhân viên | **Webapp** cho mọi vai trò; desktop chỉ vỏ tùy chọn |
| Cài đặt | Bộ cài MSI/desktop; kiểm WebView2/SID/cài dịch vụ | **Một lệnh install** → service nền + binary nhúng web; không phụ thuộc WebView2/Node/Rust trên máy người dùng |
| Setup Owner | Onboarding/desktop hoặc script tạo workspace | **Web wizard** với setup token một lần; mở link sau khi cài |
| Dữ liệu | SQLite workspace + control DB (giữ) | Giữ SQLite mặc định; bổ sung queue tables + đường PostgreSQL sau |
| Kiểm thử chấp nhận | Cài MSI, tắt Desktop, 4G mở link | **Cài một lệnh trên VM sạch**, reboot service tự lên, setup web từ browser/điện thoại, queue chịu tải/khôi phục |
| Kênh/queue | Ghi nhận inbound/outbox ở mức thiết kế | Có schema `inbound_message/work_job/outbound_action` + worker; **Zalo cá nhân (zca-js QR)** là kênh tham chiếu chính; webhook dành cho Messenger/CRM |

---

## 4. Cấu trúc mã nguồn mục tiêu (webapp-first)

So với [9biz-source-tree.vi.md](../architecture/9biz-source-tree.vi.md), cây dưới đây là **đích cập nhật** (đánh dấu `(mới)` cho phần chưa có):

```text
9BizAi/
├─ apps/
│  ├─ server/                    # binary 9bizd: HTTP/WSS + worker + phục vụ/ nhúng SPA
│  │  ├─ build.rs               (mới) nhúng apps/web/dist vào binary khi release
│  │  └─ src/
│  │     ├─ main.rs             # CLI: run | setup-url | status | worker | demo | mcp-catalog
│  │     ├─ http.rs             # /v1/* + /v1/events + /setup/* + /healthz
│  │     ├─ setup.rs            (mới) setup token/wizard API
│  │     ├─ channels.rs         (mới) API kết nối kênh: QR Zalo, trạng thái, logout
│  │     └─ assets.rs           (mới) serve asset nhúng (fallback SPA)
│  ├─ web/                      # GIAO DIỆN CHÍNH (Owner + nhân viên, mobile browser)
│  │  └─ src/{App,JoinScreen,LoginScreen,SetupWizard,Dashboard,ZaloConnect,client}.tsx/ts
│  ├─ desktop/                  # TÙY CHỌN / legacy: không build/không cài mặc định
│  └─ tunnel/                   # tùy chọn truy cập từ xa
├─ sidecars/
│  └─ zalo/                     (mới) Node + zca-js đóng gói SEA/bundle
│     ├─ package.json           # zca-js 2.x (pin version), build SEA
│     └─ src/bridge.ts          # QR login, listener, send, IPC NDJSON với 9bizd
├─ crates/                      # giữ nguyên 4 tầng: domain, ports, usecases, adapters
│  ├─ domain/src/
│  │  ├─ messaging.rs           (mới) MessageEnvelope, JobState, DeliveryState, QueuePolicy
│  │  └─ ... identity, crm, agent, care, tools, team, knowledge
│  ├─ ports/src/
│  │  ├─ queue.rs               (mới) QueueStore: enqueue/claim/renew/complete/fail/release/resubmit
│  │  └─ ... store, integrations, secrets
│  ├─ usecases/src/
│  │  ├─ inbox.rs               # M03–M05 luồng hội thoại (giữ + nối queue)
│  │  ├─ channel_worker.rs      (mới) xử lý job inbound/outbound theo lane
│  │  ├─ zalo_connect.rs        (mới) quản lý QR login/sidecar lifecycle
│  │  └─ setup.rs               (mới) provisioning Owner/workspace qua web
│  └─ adapters/src/
│     ├─ sqlite/queue.rs        (mới) bảng inbox/job/outbound, claim lease, DLQ
│     ├─ sqlite/worker.rs       (mới) vòng lặp poll/claim/heartbeat + recovery
│     ├─ sqlite/setup.rs        (mới) setup_token/setup_session
│     └─ channels/              (mở rộng) zalo_personal (IPC sidecar), messenger, website, fake
├─ migrations/
│  ├─ control/0001_initial.sql  # giữ nguyên (khớp SAD)
│  ├─ workspace/0001_initial.sql# giữ nguyên
│  ├─ control/0002_setup.sql    (mới) setup_token/setup_session
│  └─ workspace/0002_messaging.sql (mới) inbound_message, work_job, outbound_action...
├─ scripts/
│  ├─ install/install.sh        (mới) one-liner POSIX
│  ├─ install/install.ps1       (mới) one-liner Windows
│  └─ release/build.mjs         (mới) artifact + hash + ký + manifest
├─ packaging/
│  ├─ systemd/9bizd.service     (mới)
│  ├─ launchd/ai.9biz.9bizd.plist (mới)
│  └─ windows/9bizd-task.xml    (mới)
├─ docs/rd/
│  ├─ 9BIZ-RD.vi.md             # tệp này (agent đọc)
│  └─ 9BIZ-RD.vi.pptx           # 20 slide trình bày (người đọc/nghe)
└─ ... (agents/, plugins/, docs/architecture/, tests/, package.json)
```

**Quy tắc cấu trúc MUST:**
- `apps/web` là client mặc định; `apps/server` không phụ thuộc `apps/desktop`/Tauri. `crates/domain` vẫn không SQL/HTTP/IO; `adapters` không phụ thuộc `usecases`.
- Build release một lệnh tạo `9bizd` **tự chứa web**; không yêu cầu Node trên máy đích. `npm run build:web` chỉ dành cho dev/CI. Sidecar Zalo (zca-js) là gói ký riêng, chỉ tải khi bật kênh; core không import Node.
- Installer/setup không thêm logic nghiệp vụ vào shell script; script chỉ tải/verify/cài service; logic tạo Owner nằm trong usecase/domain Rust (`R-03`).
- `apps/desktop` nếu giữ: đặt sau cờ optional, không nằm trong `default-members`, không được test/CI mặc định phụ thuộc; tài liệu ghi rõ “không bắt buộc”.

---

## 5. Queue worker nhận/gửi/lưu tin (chi tiết cho kênh như Zalo)

### 5.1 Mục tiêu và ràng buộc

1. **Nhận nhanh, lưu trước khi xử lý/ack nội bộ**: với webhook phải trả 2xx trong khoảng 1–2 giây sau khi xác minh + ghi DB; với **Zalo cá nhân (zca-js)** sidecar chuyển event vào inbox bền vững trước khi worker xử lý, chỉ ack nội bộ sau commit. Mọi xử lý AI/chậm diễn ra nền.
2. **Đúng thứ tự trong một hội thoại** (`lane_key`), **song song giữa các hội thoại/khách khác nhau**; không để một khách spam làm nghẽn cả doanh nghiệp.
3. **Bền vững khi crash/restart**: job đã nhận không mất; lease hết hạn được thu hồi; kết quả ghi nhận idempotent.
4. **Không giữ transaction DB** khi gọi model/HTTP/LLM; mọi điểm gửi ra ngoài đi qua trạng thái `sending` đã commit.
5. **At-least-once + dedupe**: webhook trùng, zca-js `msgId` trùng, worker chạy lại, retry gửi đều không tạo tin thứ hai hoặc cuộc gọi công cụ thứ hai.
6. **Không tự retry mù khi kết quả `Unknown`**: chặn lane/tin kế tiếp đến khi đối soát như SAD đã định.
7. **Cô lập đa doanh nghiệp**: mọi bảng queue nằm trong DB workspace; worker chỉ mở DB workspace đã cấu hình; không có `workspace_id` từ client quyết định.

### 5.2 Sơ đồ luồng một tin vào/ra

```mermaid
sequenceDiagram
  actor U as Khách Zalo
  participant Z as Zalo (app/Web)
  participant S as Sidecar zca-js (Node, IPC local)
  participant A as Channel adapter (Rust)
  participant Q as Queue DB (workspace SQLite)
  participant W as Worker (9bizd)
  participant M as Model/Policy/Approval (M03–M05)
  U->>Z: nhắn tin
  Z-->>S: listener event (type, threadId, data.msgId, uidFrom/idTo, content)
  S->>A: IPC event (NDJSON, token phiên local)
  A->>Q: TX insert inbound_message (connection+msgId UNIQUE) + work_job QUEUED
  Q-->>A: commit
  A-->>S: ack nội bộ (chỉ sau commit)
  W->>Q: claim job due (lease token, lane_key, max 1 active/lane)
  W->>M: chạy usecase (ngoài transaction DB)
  M-->>W: draft reply / NeedsApproval / Handoff
  alt Cần người duyệt
    W->>Q: job → WAITING_APPROVAL; lane parked (không giữ lease)
    Note over W,M: Người duyệt qua web → resume job cùng revision
  else Có câu trả lời
    W->>Q: TX lưu draft + outbound_action READY → SENDING
    W->>A: send(draft, action_id)
    A->>S: IPC send(threadId, threadType, content, action_id)
    S->>Z: zca-js sendMessage(...)
    Z-->>S: msgId hoặc lỗi
    S-->>A: Accepted / Failed / Unknown
    A-->>W: receipt; Accepted → DONE; Unknown → lane UNKNOWN, chờ reconcile
  end
```

> Kênh có webhook (Messenger/CRM/chatbox) dùng cùng mô hình sau bước ingress: verify → lưu `inbound_message` + `work_job` → trả 2xx sau commit → worker. Zalo cá nhân thay webhook bằng **sidecar zca-js listener**; không có HTTP callback từ Zalo.

### 5.3 Mô hình dữ liệu đề xuất

Tất cả bảng nằm trong **DB của workspace** (cùng `main.sqlite`; `PRAGMA foreign_keys=ON`, `journal_mode=WAL`), để ghi nghiệp vụ + inbox + job + outbox trong cùng giao dịch.

**`inbound_message`** — tin/sự kiện đã nhận, chưa/đang/đã xử lý:

| Cột | Kiểu | Ghi chú |
|---|---|---|
| `id` | TEXT PK | ID nội bộ |
| `connection_id` | TEXT NOT NULL | Kết nối kênh (Zalo cá nhân: profile QR) |
| `provider_event_id` | TEXT NOT NULL | Mã sự kiện nhà cung cấp (zca-js: `data.msgId`) |
| `payload_digest` | TEXT NOT NULL | Digest payload chuẩn hóa để phát hiện trùng khác nội dung |
| `session_key` | TEXT NOT NULL | Khóa hội thoại ổn định (workspace/channel/connection/peer/thread) |
| `lane_key` | TEXT NOT NULL | Khóa tuần tự: `direct:<uidFrom>` hoặc `group:<idTo>` (zca-js) |
| `body_ref` | TEXT | Tham chiếu payload/raw message đã lưu (không log PII) |
| `state` | TEXT CHECK | `received|queued|claimed|done|failed|quarantined` |
| `attempts` | INTEGER DEFAULT 0 | Số lần xử lý |
| `available_at` | INTEGER | Epoch giây; backoff |
| `lease_token`, `lease_owner`, `lease_until` | TEXT/INTEGER | Khi worker giữ |
| `received_at`, `updated_at` | INTEGER | UTC giây |
| UNIQUE | `(connection_id, provider_event_id)` | Chống trùng; trùng digest = idempotent, khác digest = conflict/quarantine |

**`work_job`** — đơn vị công việc cho worker (có thể gộp nhiều `inbound_message` khi collect/debounce):

| Cột | Ghi chú |
|---|---|
| `id`, `lane_key`, `kind` (`inbound_turn|resume_approval|delivery_retry|maintenance`) | Khóa và phân loại |
| `state` (`queued|claimed|running|waiting_approval|waiting_human|unknown_send|done|failed|dead`) | Trạng thái rõ ràng |
| `priority` INTEGER | 0 khẩn/cao → 100 thường → 200 nền (ví dụ) |
| `available_at`, `created_at`, `updated_at` | Lịch chạy |
| `lease_token`, `lease_owner`, `lease_until` | Lease heartbeat 10s, hạn 30s (đề xuất) |
| `attempts`, `max_attempts`, `last_error_code` | Không lưu stack/SQL thô |
| `dedupe_key` UNIQUE | Chống tạo 2 job cho cùng sự kiện/lần resume |
| `payload_ref`, `causation_id`, `correlation_id` | Tham chiếu audit |
| Partial unique index | `UNIQUE(lane_key) WHERE state IN ('claimed','running','unknown_send')` — bảo đảm tối đa một job chủ động/lane* |

\* Khi `waiting_approval/waiting_human`, job không giữ lease và lane được phép “parked”; tin mới cùng lane vẫn nhận vào `inbound_message` nhưng chỉ enqueue job kế tiếp khi case quay lại Agent/hoàn tất (hoặc policy xếp hàng followup).

**`outbound_action`** — lệnh gửi ra kênh (tách khỏi job):

| Cột | Ghi chú |
|---|---|
| `action_id` TEXT PK | Ổn định qua mọi lần retry; dùng làm Idempotency-Key với adapter/nhà cung cấp |
| `lane_key`, `connection_id`, `target_ref` | Đích đã resolve (`threadId` + `ThreadType`), không do model chọn |
| `revisions_json` | `owner/agent/binding/knowledge/policy` tại thời điểm duyệt |
| `content_ref`/`body` | Nội dung bất biến sau duyệt |
| `state` | `ready|sending|accepted|failed|unknown|superseded` |
| `attempts`, `available_at`, `lease_token`, `lease_owner`, `lease_until` | Retry/claim |
| `provider_message_id`, `receipt_ref`, `last_status`, `expires_at` | Đối soát (`msgId` trả về từ zca-js) |
| `created_at`, `updated_at` | |

**`dead_letter`** (hoặc job/outbound state `dead` + `last_error_code`): lưu tham chiếu job, lý do đã lọc, attempts; có thao tác `resubmit` thủ công có audit; TTL theo chính sách.

### 5.4 Thuật toán claim, lease và phục hồi (SQLite)

**Enqueue (trong cùng giao dịch nhận webhook hoặc event từ sidecar):**
```sql
BEGIN IMMEDIATE;
-- 1) chống trùng webhook / zca-js msgId
INSERT INTO inbound_message (...) VALUES (...);
-- 2) tạo job (nếu là tin mới, chưa bị chặn bởi lane/case)
INSERT INTO work_job (id, lane_key, kind, state, priority, available_at, dedupe_key, ...)
VALUES (?, ?, 'inbound_turn', 'queued', ?, ?, ?, ...);
COMMIT;
```

**Claim một job (worker):**
```sql
BEGIN IMMEDIATE;
-- chọn job đến hạn, lane không có job claimed/running, ưu tiên cao trước, rồi cũ trước
SELECT id FROM work_job j
WHERE j.state='queued' AND j.available_at <= :now
  AND NOT EXISTS (
    SELECT 1 FROM work_job a
    WHERE a.lane_key=j.lane_key AND a.state IN ('claimed','running','unknown_send')
  )
ORDER BY j.priority ASC, j.available_at ASC, j.id ASC LIMIT 1;
-- giành quyền bằng điều kiện trạng thái (tránh 2 worker cùng nhận)
UPDATE work_job
SET state='claimed', lease_token=:token, lease_owner=:owner,
    lease_until=:now + 30, attempts=attempts+1, updated_at=:now
WHERE id=:id AND state='queued';
COMMIT;
```
- Sau claim, worker chạy usecase **bên ngoài transaction**; mỗi 10 s (hoặc giữa các bước dài) renew lease nếu còn giữ: `UPDATE ... SET lease_until=:now+30 WHERE id=:id AND lease_token=:token`.
- Hoàn tất: `UPDATE ... SET state='done' WHERE id=? AND lease_token=?` (kiểm số dòng = 1). Lỗi tạm thời: `state='queued'`, `available_at = now + backoff(attempts)`, xóa lease; hết `max_attempts` ⇒ `dead` + audit.
- **Thu hồi lease quá hạn (recovery):** worker khởi động hoặc định kỳ quét `state IN ('claimed','running','sending') AND lease_until < now`:
  - Nếu lỗi xảy ra trước khi gọi nhà cung cấp ⇒ đưa lại `queued` (attempts đã tăng).
  - Nếu đang ở `sending`/gửi có thể đã ra ngoài ⇒ **không tự gửi lại**; đánh dấu `unknown`/chờ reconcile đúng SAD.
- **Heartbeat & fencing:** mọi cập nhật kết quả phải kèm `lease_token`; worker mất lease không được ghi đè kết quả (fencing).
- **Định dạng lease:** dùng integer giây UTC (`unix_now`) thống nhất schema SAD; token ngẫu nhiên CSPRNG lưu digest/nguyên token tùy mức (token lease không phải secret người dùng, nhưng không log).
- **Khóa ghi SQLite:** transaction chỉ chạm vài dòng, giữ dưới ~50 ms; bật `busy_timeout`, `BEGIN IMMEDIATE`; không để webhook handler/sidecar chờ worker giữ khóa lâu.

### 5.5 Công bằng, đồng thời và debounce/collect

| Tham số đề xuất | Mặc định | Ghi chú |
|---|---|---|
| Số worker chạy song song (global) | `min(8, CPU*2)` (cấu hình được) | Mỗi job là một async task/thread; ghi DB vẫn ngắn |
| Job chủ động / lane | **1** | Partial unique index + claim query |
| Song song / workspace | ví dụ 4–8 | Cấu hình theo gói; tách khỏi giới hạn kênh |
| Đồng thời / connection (Zalo cá nhân) | ví dụ 1–2 + rate limit theo tài khoản | Tránh spam/ban; tôn trọng giới hạn thực tế của Zalo |
| Debounce gộp tin cùng lane | 500–800 ms (theo kênh) | Chỉ gộp cùng người gửi/lane/quyền; giữ danh sách tin gốc |
| `cap` hàng chờ / lane | 20 | Vượt ngưỡng: **không drop im lặng**; webhook trả 429/503; listener/sidecar backpressure + alert hoặc đánh dấu cần người |
| Retry job nội bộ | tối đa 5–8 lần, backoff+jitter | Hết lượt ⇒ DLQ + alert |
| Retry outbound | tối đa 6–8 lần trong ~24h (ví dụ 10s, 1m, 5m, 30m, 2h, 6h, 24h) | 4xx cấu hình ⇒ DLQ ngay; 429/5xx ⇒ tôn trọng `Retry-After` có trần; `Unknown` ⇒ reconcile |
| Lease | 30 s, heartbeat 10 s | Đề xuất |

- **Chế độ queue cho 9BIZ:** mặc định **`followup` (tuần tự)** cho tin khách: mỗi tin/cụm tin được xử lý thành lượt riêng sau khi lượt trước xong; tùy chọn `collect` sau debounce cho cùng khách (gộp tin ngắn); **không dùng `steer` giữa nhiều người** hay sửa turn đang chạy của người khác (khác OpenClaw collaborative steering); `interrupt/stop` chỉ theo lệnh của người có quyền.
- **Công bằng:** ưu tiên `priority` (receipt/reconcile/duyệt > tin khách thường > tác vụ nền/báo cáo); worker không lấy quá N job liên tiếp của cùng một lane nếu còn lane khác đến hạn (round-robin/aging, ví dụ aging 1 bậc mỗi 30 s) để khách spam không bóp nghẹt khách khác.
- **Tách nguồn lực:** background (báo cáo, embedding, đồng bộ CRM, webhook outbound) dùng bảng/worker riêng hoặc loại `kind` + concurrency pool riêng để không chặn trả lời khách (bài học OpenClaw cron/background capacity).
- **Park khi chờ người:** `waiting_approval`/`waiting_human` giải phóng worker + lease; khi duyệt/handback, tạo job `resume_approval` với `dedupe_key` ổn định; revision/scope_epoch kiểm lại trước khi chạy (tránh draft cũ).
- **Thu hồi:** revoke kết nối/plugin hoặc khóa tài khoản ⇒ job chưa chạy trong lane/kết nối đó chuyển `superseded` (không gọi model/gửi), job đang gửi theo luật `Unknown`/reconcile.

### 5.6 Nhánh Zalo cá nhân (zca-js + QR login)

> **Không dùng Zalo OA.** Kênh Zalo của 9BIZ là **tài khoản Zalo cá nhân** kết nối qua thư viện unofficial **`zca-js`** (mô phỏng Zalo Web) và đăng nhập bằng **QR**. Zalo có thể khóa/ban tài khoản; chỉ dùng tài khoản doanh nghiệp/cá nhân được phép, bắt buộc hiển thị cảnh báo rủi ro + xác nhận trước khi bật. Không có webhook, không có OA access token, không có `connection_ref` công khai cho Zalo.

1. **Bản chất & giới hạn:** `zca-js` đăng nhập bằng QR (`zalo.loginQR()`), nhận tin qua **listener** (`api.listener.on("message")`, `start({retryOnClose:true})`) và gửi tin qua `api.sendMessage(...)`. Chỉ **một web listener mỗi tài khoản**; mở Zalo Web trên trình duyệt sẽ làm listener dừng. Tài liệu OpenClaw ghi rõ **Zalo không gửi lại tin đến khi Gateway offline** ⇒ 9BIZ phải giữ dịch vụ chạy liên tục, reconnect có backoff, ghi nhận khoảng mất kết nối và cảnh báo; không tuyên bố “không bao giờ mất tin” nếu không có nguồn bù từ Zalo.
2. **Kiến trúc sidecar:** core `9bizd` (Rust) không nhúng Node. Kênh Zalo dùng **sidecar `9biz-zalo-sidecar`** (Node + `zca-js` pin version, đóng gói SEA/bundle hoặc cài như gói ký tùy chọn khi Owner bật kênh). Sidecar chạy như tiến trình con do `9bizd` giám sát, giao tiếp **IPC nội bộ** (stdio NDJSON/JSON-RPC hoặc loopback có token phiên ngắn hạn); sidecar **không truy cập DB**, không tự quyết định gửi khách — chỉ thực hiện QR/login/listener/send theo lệnh core. Core giữ queue, quyền, duyệt, audit.
3. **Luồng QR login trên web:** Owner vào Dashboard → “Kết nối Zalo” → core khởi động sidecar profile → `zalo.loginQR()` phát callback: `type 0` (QR code + image data URL), `type 1` (đã quét), `type 2` (thông tin tài khoản), `type 3` (mã), `type 4` (credentials `cookie`, `imei`, `userAgent`). Core chuyển QR image cho web qua SSE/WSS ngắn hạn (không lưu log, không ghi đĩa công khai); người dùng quét bằng app Zalo; QR hết hạn → tạo lại/abort; thành công → lưu credentials vào **SecretStore** (DPAPI/Keychain/Vault) dưới `secret_ref`, không lưu cookie/imei/userAgent trong DB/log/manifest; hiển thị tên tài khoản + cảnh báo rủi ro. Đăng xuất/revoke: gọi logout/stop listener, xóa credentials khỏi SecretStore, hủy job chờ của connection.
4. **Duy trì phiên:** zca-js có thể refresh cookie/imei/userAgent trong lúc chạy; core/sidecar cập nhật credentials đã mã hóa khi thay đổi (có khóa chống ghi song song). Lỗi xác thực 401/403 hoặc listener đóng do phiên hết hạn ⇒ **pause connection**, không retry vô hạn, báo Owner quét QR lại; job chưa gửi chuyển `superseded`. Nhiều tài khoản = nhiều profile/connection độc lập (không dùng chung cookie).
5. **Listener & inbound:** sidecar nhận `message` từ zca-js, kiểm `isSelf`/echo, chuẩn hóa `type` (`ThreadType.User`/`Group`), `threadId`, `data.msgId`, `uidFrom`, `idTo`, `content`/media; gửi event qua IPC cho core. Core **ghi `inbound_message` + `work_job` trong một transaction** trước khi ack nội bộ sidecar; `provider_event_id = data.msgId`; `lane_key = direct:<uidFrom>` hoặc `group:<idTo>` (theo cách OpenClaw zalouser làm); dedupe theo `(connection_id, msgId)` + digest; nếu DB lỗi/bận ⇒ sidecar giữ/retry append (ví dụ `[0,100,300ms]`) rồi backpressure, không bỏ tin im lặng. Không có HTTP webhook từ Zalo.
6. **Outbound:** worker tạo `outbound_action` với `action_id` ổn định; core gửi lệnh `send` qua IPC (threadId, ThreadType, nội dung đã duyệt, `action_id`); sidecar gọi `api.sendMessage({msg, quote?}, threadId, type)` và trả `msgId` hoặc lỗi. Text chunk tối đa **2000 ký tự** (giới hạn Zalo); media theo giới hạn kích thước/loại, tải qua job riêng; **không thu hồi được tin đã gửi**; retry cùng `action_id` khi lỗi trước khi gửi; kết quả `Unknown` (timeout/mất IPC sau khi gửi) ⇒ chặn lane, đối soát bằng `msgId`/kiểm tra hội thoại trước khi thử lại. Rate limit theo tài khoản + jitter/backoff để tránh spam và giảm rủi ro khóa tài khoản.
7. **Kiểm soát truy cập:** DM policy `pairing | allowlist | open | disabled` (mặc định `pairing`/allowlist), group policy `allowlist` + mention gating; dùng **ID số** (`uidFrom`, group id) không dùng tên hiển thị (tên có thể đổi); map người gửi/nhóm → `SessionKey`/`lane_key`; phân quyền workspace vẫn do M01 quyết định; không dùng tài khoản Zalo cá nhân của nhân viên khi chưa được phép; audit kết nối/ngắt kết nối.
8. **Nhiều người nhắn cùng lúc:** mỗi khách/nhóm một `lane_key`; 10.000 khách = 10.000 lane chờ, worker chỉ chạy ≤ giới hạn; listener sidecar ghi event ngắn rồi trả quyền cho core; backpressure khi hàng đợi vượt ngưỡng (sidecar chậm/alert, không drop im lặng); một tài khoản Zalo chỉ một listener nên throughput bị giới hạn bởi tài khoản — cân nhắc nhiều profile nếu thật sự cần.
9. **Vận hành & rủi ro:** theo dõi `sidecar_connected`, `qr_pending`, `session_invalid`, `listener_closed`, `reconnect_count`, tuổi event chờ ghi inbox; khi sidecar crash → supervisor restart có backoff; khi tài khoản bị khóa/ban → pause connection, báo Owner, không tự tạo tài khoản mới; ghi rõ trong UI/terms đây là tích hợp unofficial, không có SLA từ Zalo.

### 5.7 Bảng lỗi & phục hồi queue

| Tình huống | Hành vi |
|---|---|
| Event trùng cùng `(connection, provider_event_id)` cùng digest (webhook hoặc zca-js `msgId`) | Bỏ qua/idempotent, không tạo inbox/job mới; với webhook trả 200 |
| Trùng khóa khác digest | Giữ bản gốc, quarantine bản mới + audit; webhook trả 409/202 theo chính sách; không ghi đè |
| Crash sau commit inbox trước khi worker claim | Worker khởi động tiếp tục thấy `queued`; xử lý bình thường |
| Crash khi đang `claimed/running` (trước khi gửi) | Hết lease ⇒ recovery đưa lại `queued` (nếu còn attempts) hoặc DLQ; job idempotent |
| Crash sau commit `sending` trước/trong khi gọi Zalo | Không tự gửi lại: lease hết hạn ⇒ state `unknown`, chờ reconcile theo `action_id`; chặn lane đến khi có kết quả |
| zca-js trả lỗi tạm thời / 429 / 5xx | Backoff+jitter, tôn trọng `Retry-After` có trần; giữ thứ tự lane; nếu hết lượt ⇒ DLQ + alert |
| Phiên Zalo hết hạn (401/403) hoặc QR hết hạn | Pause connection, yêu cầu Owner quét QR lại; cancel job chưa gửi/đánh dấu `superseded`; không retry vô hạn |
| Listener zca-js đóng (mở Zalo Web, mất mạng, sidecar crash) | Supervisor restart sidecar + reconnect backoff; ghi nhận khoảng mất kết nối; **Zalo không gửi lại tin khi offline** → cảnh báo gap, không giả vờ đã nhận |
| Tài khoản Zalo bị khóa/ban | Pause/revoke connection, báo Owner, không tự tạo tài khoản mới; audit |
| Worker bị mất lease nhưng vẫn chạy | Mọi update kèm token sẽ khớp 0 dòng; bỏ kết quả; không ghi đè |
| Hàng đợi đầy | Webhook: 429/503 cho provider retry; listener/sidecar: backpressure + alert hoặc policy xếp hàng có kiểm soát; **không drop im lặng** |
| Khóa tài khoản/revoke quyền giữa chừng | Kiểm lại quyền ở claim/trước gửi; job bị `superseded`; gửi đã ra ngoài theo SAD không thu hồi được |
| Poison message | Sau `max_attempts` ⇒ DLQ có `last_error_code` đã lọc; admin xem/resubmit có audit |

### 5.8 Quan sát vận hành & CLI

- Metrics/health: độ sâu queue theo trạng thái, tuổi job cũ nhất, số lane đang chạy, tỷ lệ claim/giây, p95 thời gian chờ (tách thời gian chờ người), retries, DLQ, `unknown_send`, lỗi kênh, độ trễ event → inbox commit (webhook/listener); trạng thái sidecar Zalo (`connected`, `qr_pending`, `session_invalid`, `listener_closed`, `reconnect_count`).
- CLI tối thiểu (đề xuất): `9bizd status`, `9bizd queue status`, `9bizd queue retry <id>`, `9bizd queue dlq list`, `9bizd logs --follow`; lệnh quản trị cần chạy tại máy/loopback hoặc qua phiên Owner.
- Log không chứa nội dung khách/secret/token; chỉ ID/mã lỗi/đếm/thời gian đã lọc.

---

## 6. Lựa chọn cơ sở dữ liệu cho 9BIZ.AI

### 6.1 So sánh quyết định

| Tiêu chí | SQLite (hiện tại, mặc định local) | PostgreSQL (đường nâng cấp cloud) |
|---|---|---|
| Cài đặt một lệnh | Rất tốt — file nhúng, không service DB | Cần cài/server riêng, cấu hình DSN/role/TLS |
| Cô lập Workspace | Tốt — mỗi workspace một file, backup/khôi phục độc lập | Tốt — mỗi workspace database/role riêng hoặc schema + RLS |
| Ghi đồng thời | Một writer; WAL giúp đọc song song, ghi ngắn tuần tự | Nhiều writer/connection, hàng đợi KV, MVCC, `SKIP LOCKED` |
| Queue worker | Đủ cho 1 tiến trình/ workspace, lease ngắn, transaction ngắn | Phù hợp nhiều worker/máy, tải ghi lớn, analytics |
| Sao lưu/HA | Copy file/snapshot WAL khi dừng hoặc online backup API | PITR, replica, quản lý bên ngoài (tùy hạ tầng) |
| Vận hành | Gần như 0 | Cần người vận hành/ngân sách |
| Phù hợp giai đoạn | Local/self-host pilot, 1 máy/doanh nghiệp | Cloud đa workspace, nhiều worker, tăng trưởng |

### 6.2 Quyết định D4 (đề xuất thay đổi SAD)

1. **Giai đoạn 1 (P0–P1):** giữ **SQLite** cho `control.sqlite` và từng DB workspace, bật WAL/foreign_keys/busy_timeout; queue sống cùng DB workspace để giao dịch nguyên tử với nghiệp vụ. Không đưa PostgreSQL vào installer mặc định.
2. **Giữ ranh giới:** mọi SQL nằm trong `crates/adapters/src/sqlite`; domain/ports/usecases không biết dialect. Thêm `migrations/postgres/` khi bắt đầu hỗ trợ, test cùng hợp đồng hành vi (giống OpenClaw PostgreSQL conformance/Orca cloud SQLite+Postgres).
3. **Điều kiện chuyển PostgreSQL (đề xuất, cần đo thực tế):** nhiều máy/worker cùng ghi vào một workspace; p95 ghi DB/khóa vượt ngưỡng chấp nhận hoặc `SQLITE_BUSY` kéo dài; cần HA/PITR/backup tập trung; báo cáo/tìm kiếm lớn (`pg_trgm`/vector nếu cần); đa workspace cloud với quota/leader lock. Khi đó dùng **PostgreSQL 16+**, mỗi workspace DB/role riêng hoặc schema+RLS, queue dùng transaction `FOR UPDATE SKIP LOCKED`/hàng đợi quản lý.
4. **Không làm:** không đặt SQLite trên NFS/SMB; không cho nhiều tiến trình/máy ghi trực tiếp cùng file; không gộp mọi workspace vào một SQLite; không tự chuyển engine khi lỗi (phải chọn cấu hình rõ ràng + migration/backup).
5. **Tương thích SAD:** `migrations/*/0001_initial.sql` hiện khớp byte với hợp đồng SAD; migration mới (0002) viết theo dialect SQLite, khi thêm Postgres phải có cặp migration tương đương và test khôi phục; schema `STRICT`/partial index của SQLite cần chuyển đổi tương ứng.

---

## 7. Phân tích tác động SAD và kế hoạch cập nhật

| Mục SAD / hạng mục | Tác động của D1–D4 | Đề xuất sửa/chấp nhận |
|---|---|---|
| **SAD §1 Phạm vi, KT01** | Từ “Local desktop + web” sang “webapp + daemon cài một lệnh”; hỗ trợ headless server | Thêm quyết định kiến trúc “webapp-first, one-command installer, setup web”; ghi rõ desktop không bắt buộc |
| **SAD §3/§5 (kiến trúc, môi trường)** | Thêm `worker`, asset nhúng, installer; desktop demote | Cập nhật sơ đồ C4: Browser → 9bizd (web/API/WSS/worker) → SQLite + SecretStore; Tunnel tùy chọn; cloud/Postgres ở lộ trình sau |
| **SAD §4 Hợp đồng API** | Giữ 12 endpoint `/v1`; thêm setup endpoints và health, quản trị queue | Soạn OpenAPI mới `POST /setup/claim`, `POST /setup/complete`, `GET /healthz`; bảo mật setup token; giữ no-store/Origin/rate limit |
| **SAD §4/§10 Outbox & queue** | Queue hiện thực hóa bằng bảng `inbound_message/work_job/outbound_action`; worker claim lease | Cập nhật DDL hợp đồng + test SQLite cho claim/recovery/unknown; thêm mục queue vào sơ đồ; giữ outbox transactional |
| **SAD §4/§6 DB** | SQLite vẫn mặc định; bổ sung đường PostgreSQL | Ghi rõ “SQLite local, PostgreSQL cloud khi đủ điều kiện”; test conformance 2 engine; migration `0002` |
| **SAD §4/§5 Tunnel & 4G** | “Đóng Desktop vẫn truy cập” thành “không cần Desktop”; service nền chạy khi không đăng Windows/không mở UI | Đổi Kịch bản DO03: tắt cửa sổ trình duyệt/đăng xuất máy vẫn chạy dịch vụ; mở web từ điện thoại 4G qua Tunnel |
| **SAD §7 Vận hành, bí mật** | Setup token, SecretStore, installer không chứa secret, log đã lọc | Thêm yêu cầu bảo mật setup token/secret_ref/service ACL/signed artifact; không auto-open `0.0.0.0` |
| **SAD §8 Lộ trình & Sprint/DO/QA** | Thay công việc desktop/MSI/WebView2 bằng installer binary/service/setup web/queue | Sửa `SPRINT-0.md`: DO01 = build artifact + install một lệnh; DO02 = VM sạch/reboot/tunnel; DO03/04 = browser 4G/setup/token; giữ lời mời/roles/DB isolation |
| **SAD QA-EVIDENCE** | Bằng chứng đóng gói cũ không còn phù hợp | Thêm bộ test: fresh install, checksum fail, port busy, setup token reuse/expiry, service restart/reboot, queue duplicate/crash/Unknown, hai workspace |
| **SAD §46/47 Kênh, quyền** | Nguyên tắc giữ nguyên; kênh Zalo là **Zalo cá nhân qua zca-js QR** (unofficial, rủi ro ban), không phải Zalo OA/webhook | Bổ sung tham chiếu §5.6 RD: `connection` profile QR, sidecar IPC, `SessionKey`/`lane_key`, SecretStore cho cookie/imei/userAgent, pause/revoke/logout xóa credentials, cảnh báo rủi ro + đồng ý; webhook chỉ cho kênh khác |
| **SAD Hiện trạng mã** | Repo hiện mới là skeleton + 12 API/WSS + SQLite 0001; web đọc `apps/web/dist` runtime; desktop vẫn có trong repo | Ghi rõ khoảng cách: R-01… phải làm; không tuyên bố installer/queue là đã xong |

**Các hạng mục triển khai đề xuất (R-xx):**

| Mã | Việc | Tầng/file chính | Tiêu chí xong |
|---|---|---|---|
| **R-01** | Nhúng web vào binary; bỏ phụ thuộc đọc đĩa runtime | `apps/server/build.rs`, `assets.rs`; build `npm run build:web` | Chạy binary trên máy không có repo/`dist` vẫn mở được web; CI kiểm hash |
| **R-02** | Installer POSIX/PowerShell + release manifest/ký/checksum | `scripts/install`, `scripts/release`, `packaging/` | VM sạch cài một lệnh; checksum sai bị chặn; re-run giữ dữ liệu; service reboot tự lên |
| **R-03** | Web setup wizard + setup token một lần | `migrations/control/0002`, `usecases/setup.rs`, `http.rs`, `apps/web/src/SetupWizard.tsx` | Chưa cài Owner: mở web setup được; token hết hạn/dùng lại 410; tạo đúng 1 Owner + workspace; setup bị khóa sau khi xong |
| **R-04** | Queue schema + worker SQLite | `domain/messaging.rs`, `ports/queue.rs`, `sqlite/queue.rs`, `sqlite/worker.rs`, `usecases/channel_worker.rs` | Duplicate webhook/zca-js msgId 1 tin; claim 1 job/lane; crash lease phục hồi; `Unknown` chặn lane; DLQ + test tải giả lập |
| **R-05** | Kênh **Zalo cá nhân (zca-js sidecar)**: QR login, listener, send, session refresh, rate limit, receipt | `sidecars/zalo`, `adapters/channels/zalo_personal.rs`, `usecases/zalo_connect.rs`, `http/channels.rs`, `connection` tables | QR hiển thị trên web + quét thành công; credentials chỉ trong SecretStore; listener đẩy event vào inbox bền vững; nhiều người nhắn giữ thứ tự từng lane; QR hết hạn/401 → pause + re-login; logout/revoke xóa credentials; cảnh báo rủi ro hiển thị trước khi bật |
| **R-06** | `apps/desktop` thành optional/legacy khỏi default | `Cargo.toml`, `package.json`, docs | CI mặc định không build desktop; không còn tài liệu nào bắt Owner dùng desktop để setup/duyệt |
| **R-07** | PostgreSQL portability (sau khi local ổn định) | `migrations/postgres`, adapter `postgres`, test conformance | Cùng bộ test queue/CRUD pass hai engine; lever: chọn engine cấu hình; migration/backup checklist |
| **R-08** | Cập nhật OpenAPI/SAD/contracts | `docs/sad/contracts/openapi.json`, `docs/sad/*.md`, QA-EVIDENCE | Hợp đồng mới pass `validate_spec` + review; không phá 12 API cũ |

**Ưu tiên:** R-01 → R-02 → R-03 → R-04 → R-05 → R-06 → R-07/R-08 (có thể song song tài liệu R-08). R-01/R-06 nhỏ, làm ngay để định hướng web-first; R-04 là hạng mục lớn nhất.

---

## 8. Hiện trạng mã nguồn & khoảng trống (đối chiếu trung thực)

| Thành phần | Hiện có (25/12/2026) | Còn thiếu so với RD v1.1 |
|---|---|---|
| Lõi Rust | `domain`, `ports`, `usecases` (workspace + inbox), `adapters` SQLite/security/fake channel/model/plugin/MCP; 28 test Rust | Messaging/queue schema + worker; `SecretStore`; Zalo cá nhân zca-js (sidecar) |
| Server | 12 route `/v1`, WSS `/v1/events`, host routing, cookie/CSRF/Origin/rate limit, phục vụ `apps/web/dist` từ đĩa, CLI `demo/serve/agent-demo/mcp-catalog` | Asset nhúng (R-01), `/setup/*` + `/healthz`, worker nền, installer/service, API kết nối kênh/QR Zalo |
| Web | React login, `/join`, dashboard lead/lời mời/khóa, WSS sync; 5 test Node | Setup wizard, cấu hình kết nối/Zalo QR, queue/ops UI |
| Desktop/Tunnel | `apps/desktop` vỏ mở browser; `apps/tunnel` mới validate config | Tùy chọn: desktop thành optional; tunnel thật ngoài phạm vi RD này |
| DB | `migrations/control|workspace/0001` khớp byte SAD; SQLite workspace tách 2 tenant demo | `0002` queue/setup; PostgreSQL chưa có; backup/khôi phục tự động |
| Install | Chưa có installer; chạy `npm run dev`/`cargo run` | Một lệnh cài, artifact ký, service, setup link |
| Hạ tầng kênh | `FakeChannel` (verify binding, idempotent, `[unknown]`), `models::FakeModel`, `CatalogMcp` stdio | Webhook công khai `/hooks` (Messenger/CRM), **sidecar Zalo zca-js QR**, rate limit/session, delivery worker |

---

## 9. Lộ trình và tiêu chí nghiệm thu

| Pha | Nội dung | Demo/bằng chứng |
|---|---|---|
| **P0 · Web-first install** | R-01, R-06, một phần R-02/R-03 | VM/container sạch không Node/Rust/Postgres: chạy một lệnh cài; service lên; mở link setup; tạo Owner + workspace; reboot vẫn chạy; đóng browser không ảnh hưởng |
| **P1 · Queue & Zalo cá nhân (zca-js)** | R-04, R-05, setup kênh | QR login trên web + listener sidecar (sandbox/tài khoản thử): 100 hội thoại đồng thời, 10 tin/khách; trùng `msgId` ⇒ 1 tin; kill worker/sidecar giữa xử lý ⇒ resume; `Unknown` chặn lane; hai workspace không lẫn; DLQ có audit; QR hết hạn/401 → pause + re-login; logout xóa credentials |
| **P2 · DB & vận hành** | R-07, backup/restore, metrics, CLI queue | Cùng bộ test queue chạy SQLite và PostgreSQL; backup/restore khôi phục đúng; dashboard/metrics queue; hướng dẫn nâng cấp không mất dữ liệu |
| **P3 · Kênh & tích hợp** | Messenger/website chatbox, OAuth/SecretStore, hook/plugin/webhook outbound | Nhiều tài khoản Zalo cá nhân độc lập (profile riêng); revoke/logout dừng gửi mới + xóa credentials; webhook ra ký HMAC/retry/DLQ; plugin consent (theo [9biz-integration.vi.md](../architecture/9biz-integration.vi.md)) |
| **P4 · Quy mô cloud** | Worker tách tiến trình, relay outbound, PostgreSQL cloud, MCP ngoài | Nhiều worker trên PostgreSQL; relay không mở cổng vào máy; test tải/khôi phục có số liệu |

---

## 10. Quyết định còn mở cần PO/team chốt

| Câu hỏi | Đề xuất mặc định |
|---|---|
| Cổng mặc định và xử lý trùng cổng | `127.0.0.1:8787`; nếu bận, installer báo và cho `--port` (không tự đổi im lặng) |
| Cài vào user dir hay system service? | User dir (`~/.9biz` / `%LOCALAPPDATA%\9biz`) + service user/system; không cần admin nếu có thể; system-wide là tùy chọn |
| Setup token in ra URL fragment / cách mở | In URL fragment một lần; yêu cầu loopback; hết hạn 30 phút; không log |
| Có tự mở browser sau cài? | **Không** (theo yêu cầu “chỉ install; user tự mở link”) — có thể có `--open` tùy chọn |
| Queue mặc định `followup` hay `collect`? | `followup` tuần tự an toàn; bật `collect` theo kênh sau khi đo; không `steer` liên người |
| Khi nào bật PostgreSQL? | Khi có nhiều worker/máy ghi cùng workspace hoặc số liệu busy/latency vượt ngưỡng đã đo; không mặc định ở bản local |
| Zalo cá nhân (zca-js): tài khoản nào & rủi ro? | Chỉ tài khoản doanh nghiệp/cá nhân được phép; hiển thị cảnh báo unofficial + rủi ro khóa/ban và yêu cầu xác nhận trước khi bật; QR login; sidecar pack ký tùy chọn; không dùng tài khoản cá nhân của nhân viên khi chưa được phép |
| Desktop còn không? | Giữ mã nguồn optional/ngủ; không nằm trong cài đặt/CI/tiêu chí nghiệm thu mặc định |

---

## 11. Thuật ngữ nhanh cho agent

- **Webapp-first**: giao diện chính chạy trong trình duyệt; server là daemon nội bộ; không cần desktop.
- **Setup token**: mã một lần chứng minh người đang mở web từ máy vừa cài được phép tạo Owner/workspace; không phải phiên đăng nhập.
- **Lane / lane_key**: khóa tuần tự của một hội thoại (thường theo khách + kênh + tài khoản); một job chủ động mỗi lane.
- **Inbound inbox**: bảng lưu webhook hoặc event từ sidecar (Zalo cá nhân) trước khi xử lý/ack nội bộ; chống trùng bằng `(connection_id, provider_event_id)` + digest.
- **Zalo cá nhân (zca-js)**: kênh unofficial dùng tài khoản Zalo cá nhân, đăng nhập QR, listener + send qua sidecar Node; không có webhook/OA; credentials (`cookie`, `imei`, `userAgent`) chỉ lưu trong SecretStore; có rủi ro khóa/ban tài khoản.
- **Outbound action**: lệnh gửi đã duyệt, có `action_id` ổn định; trạng thái `ready → sending → accepted/failed/unknown`; `Unknown` phải reconcile trước retry.
- **Lease**: quyền tạm thời của worker; có hạn, heartbeat gia hạn; hết hạn thì job có thể nhặt lại; cập nhật kết quả phải khớp lease token.
- **DLQ / dead letter**: hàng đợi lỗi hết lượt tự động; cần người xem/resubmit có audit, không tự retry vô hạn.
- **SQLite local / PostgreSQL cloud**: engine mặc định theo giai đoạn; cùng hợp đồng nghiệp vụ qua ports/adapters.

---

## 12. Nguồn tham chiếu

**Nội bộ 9BIZ**
- [9biz-source-architecture.vi.md](../architecture/9biz-source-architecture.vi.md) · [9biz-source-tree.vi.md](../architecture/9biz-source-tree.vi.md) · [9biz-integration.vi.md](../architecture/9biz-integration.vi.md) · [9biz-openclaw-orca-analysis.vi.md](../architecture/9biz-openclaw-orca-analysis.vi.md)
- [9BIZ-Local-SAD.vi.md](../sad/9BIZ-Local-SAD.vi.md) · [OpenAPI](../sad/contracts/openapi.json) · [control.sql](../sad/contracts/control.sql) · [workspace.sql](../sad/contracts/workspace.sql) · [SPRINT-0.md](../sad/SPRINT-0.md) · [QA-EVIDENCE.md](../sad/QA-EVIDENCE.md)
- Cặp slide: [9BIZ-RD.vi.pptx](9BIZ-RD.vi.pptx)

**OpenClaw (GitHub `openclaw/openclaw`, main tree `10f87ed7dccaa302fafb1527ca973e573ff1af94`, 25/12/2026; tree truncated)**
- `docs/gateway/postgresql.md` — SQLite mặc định, PostgreSQL 16–19 tùy chọn cho 5 store family; không fallback/không HA.
- `docs/concepts/queue.md`, `docs/concepts/queue-steering.md` — queue per-session, modes, cap/drop/debounce, durability/restart, background capacity.
- `docs/automation/hooks.md`, `docs/cli/webhooks.md`, `docs/automation/cron-jobs/webhooks.md`, `docs/gateway/config-hooks.md` — ba hệ hook/webhook, idempotency 5 phút RAM, mappings/fan-out.
- `docs/plugins/architecture.md`, `docs/plugins/architecture-internals/load-pipeline.md`, `docs/plugins/hooks.md`, `docs/plugins/mcp-relay.md` — plugin registry/capability, hook permissions, MCP relay.
- `docs/install/index.md`, `docs/install/installer.md`, `docs/cli/onboard.md`, `scripts/install.sh` — installer one-liner, `--no-onboard`, onboarding.
- `docs/channels/zalouser.md`, `extensions/zalouser/README.md`, `extensions/zalouser/package.json` (`zca-js` 2.2.0) — Zalo cá nhân QR login, listener, giới hạn, cảnh báo rủi ro, DM/group policy, offline không resend.
- Source: `src/channels/message/ingress-queue*`, `extensions/zalo/src/monitor.webhook.ts` (mẫu kênh webhook/Bot API), `extensions/zalouser/src/{zca-client,credential-persistence,ingress,session-state,monitor}.ts`, `src/auto-reply/inbound-debounce.ts`.
- `zca-js` README (`github.com/RFS-ADRENO/zca-js`): `zalo.loginQR()`, `api.listener.on("message")` + `start()`, `api.sendMessage(...)`, chỉ một web listener mỗi tài khoản, cảnh báo unofficial/ban.

**Orca (GitHub `stablyai/orca`, main tree `1aca67dffac8f6099c1c1cf10548c8421decfac2`, 25/12/2026)**
- `cloud/README.md` — relay/push: PostgreSQL production, SQLite tests/local; connector-wake.
- `cloud/apps/push/src/database/durable-push-schema.ts`, `cloud/apps/push/src/delivery/durable-push-worker.ts` — queue bền vững lease/heartbeat/backoff.
- `cloud/apps/relay-edge/wrangler.jsonc`, `cloud/apps/connector-wake/wrangler.jsonc` — Durable Objects SQLite, Hyperdrive → PostgreSQL.
- `src/main/connector-cloud/connector-wake-channel.ts`, `src/main/external-conversations/local-turn-reply-queue.ts` — outbound wake/long-poll, local reply queue.
- `docs/reference/plugin-manifest.md`, `docs/reference/plugin-host-api.md`, `docs/reference/plugin-isolated-frames.md`, `docs/site/content/docs/plugins/overview.mdx`, `docs/site/content/docs/agents/mcp-servers.mdx`, `docs/site/content/docs/bots/connectors.mdx` — manifest/execution profile, host API, MCP, connectors/webhook.
- Source/DB: `src/main/sqlite/*` (`node:sqlite`), `cloud/packages/postgres-schema/*`.

**Sản phẩm so sánh lệnh cài**
- Ollama `install.sh` (`https://ollama.com/install.sh`): OS/arch detect, binary + service nền, không wizard.
- 9Router `README` (`github.com/decolua/9router`): `npm install -g 9router`, dashboard `http://localhost:20128`.
