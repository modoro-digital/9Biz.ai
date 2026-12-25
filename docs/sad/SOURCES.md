# Danh mục căn cứ, 9BIZ Local

Ngày đối chiếu 25/12/2026. Đọc từ bản sao được cung cấp. Phân biệt dữ liệu tại thời điểm xuất với bảng đang hoạt động. Không đưa tệp lưu lịch sử, mật khẩu, tệp gốc hay nội dung người dùng vào gói bàn giao.

## Tài liệu dự án

- 9BIZ.AI-EVETO-Session-2026-12-24.zip. SHA-256 `138d0a3427a5b6ff8a4d05ba12119d02edb16408bac154d110540efbe12a623b`. Kiểm tra CRC của 79 mục và so khớp SHA-256 của 74 mục được kê trong DANH-MUC-TEP.csv.
- 00-BAT-DAU.md và DOI-CHIEU-TEP-TRONG-SESSION.csv xác định phạm vi. Tệp EVETO-Homepage.zip không có bản gốc theo danh mục.
- 01-Desktop-Local-first/9BIZ-Local-2027-Drive.pdf, bản 04 ngày 23/12. SHA-256 `ce26d69b020f88900cfd8856f869e1dc9bd9a315a853216ba2cb9bf0e0b7bdd5`. Đối chiếu được văn bản cả 28 trang với bản 9BIZ-Local-2027.pdf. Dùng trang 2–7 cho host và quyền, 8–17 cho kiến trúc, 18–20 cho mô hình vận hành và 21–28 cho nhân lực và điều kiện kiểm.
- 01-Desktop-Local-first/9BIZ-Local-Sprint-0.xlsx. SHA-256 `8007e02b80511fac92d31dc61e413986e2bc7e11cc53e00173d2111d6f144ee7`. Đọc cả sáu tab. Chỉ đạo thiết kế nằm ở Kiến trúc B7:F13 và 7 module B7:H13.
- 08-Lich-su-trao-doi/messages.jsonl. Các dòng 237–253 củng cố quyết định tự cài, Tunnel thuộc doanh nghiệp, nhân viên dùng link mời, không dùng Cloudflare Access và cách chia quỹ giờ. Không trích lại lịch sử riêng.
- 02-Chien-luoc-Team-MVP/9BIZCLAW-Project-Tech-MVP.md và .xlsx dùng tra cứu lịch sử. Cách đặt số module đã thay đổi. 03-Kien-truc-DevOps-Data/9BIZCLAW-DevOps.drawio là phương án cloud trước Local. Bản phác thảo trong docs/architecture ngày 24/12 cũng dựa trên hướng cũ. Không dùng để ghi đè SAD Local.
- 06-Ho-so-goc-da-dong-goi/EVETO-Product-Hub-Bundle.zip chứa sources/EVETO-Panel-v4.1-Onboarding-Workspace-Spec.md, EVETO-App-Panel-v4Plus-Page-Spec.md và EVETO-EVE-Core-Technical-Architecture-MVP-v1.0.md. Chỉ xem xét mẫu giao diện, phạm vi dữ liệu và ca lỗi.
- EVETO-Ho-so-du-an-2026-12-21.zip chứa AETHER và mã App Panel. Kiểm kê tĩnh, không chạy, không đưa mã hoặc tài nguyên của bản cũ vào sản phẩm.
- 9BizAi tại 07cafb13f0eae27c52928ea56ef6ef6bdf37c2de. Rà soát local README, LICENSE, NOTICE, COMMERCIAL và SDK and Templates License. Orca cục bộ phiên bản 1.4.314.
- Nhận diện ở mẫu tương tác dùng tên 9BIZ.AI và dòng ghi nhận MODORO CORP. Repo tại mốc đọc chưa có tệp logo chính thức. Trước khi phát hành phần mềm, đối chiếu `NOTICE.md`, `TRADEMARK.md` và tài nguyên do chủ sở hữu cung cấp cho trang đăng nhập và chân trang.

## Tham chiếu theo trang PDF

Các liên kết Drive cần quyền đọc. Nguồn công khai mô tả cơ chế hoặc khả năng được công bố. Cách áp dụng vào 9BIZ là quyết định đề xuất.

- [README 07cafb1](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/README.md) — trang 1, 3.
- [Hồ sơ 9BIZ Local](https://drive.google.com/drive/folders/1p0uiXhRWf6TIQCSSvsdvdUs3p7gOXZSW) — trang 3.
- [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit) — trang 1, 3, 37, 38, 39, 43.
- [MDN WebSocket](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API) — trang 4.
- [Windows Service](https://learn.microsoft.com/en-us/windows/win32/services/about-services) — trang 5, 8, 44.
- [Named Tunnel](https://developers.cloudflare.com/tunnel/get-started/) — trang 5, 10.
- [Tauri Capabilities](https://v2.tauri.app/security/capabilities/) — trang 5, 11.
- [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/) — trang 8.
- [Tauri Windows](https://v2.tauri.app/distribute/windows-installer/) — trang 8, 9.
- [Quick Tunnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/trycloudflare/) — trang 10, 34.
- [Token](https://developers.cloudflare.com/tunnel/reference/tunnel-tokens/) — trang 10.
- [Tham số cloudflared](https://developers.cloudflare.com/tunnel/reference/run-parameters/) — trang 10, 44.
- [WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) — trang 8, 44.
- [Danh tính IPC](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient) — trang 44.
- [Zalo OA OpenAPI](https://oa.zalo.me/home/documents/guides/Khoi-tao-ung-dung-va-cap-quyen_117071366476220195) — trang 23, 47.
- [Meta Page Webhooks](https://developers.facebook.com/docs/graph-api/webhooks/getting-started/webhooks-for-pages) — trang 23, 47.
- [Named Pipe ACL](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) — trang 11, 16, 44.
- [OWASP Authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) — trang 12, 18.
- [OWASP AI Agent](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html) — trang 12, 24, 33.
- [Argon2id](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) — trang 13.
- [Session](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) — trang 13, 18.
- [OWASP Reset](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html) — trang 13, 17.
- [CSRF](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html) — trang 13.
- [Authentication](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html) — trang 13.
- [SQLite FK](https://www.sqlite.org/foreignkeys.html) — trang 14.
- [Giao dịch SQLite](https://www.sqlite.org/lang_transaction.html) — trang 14, 20, 45.
- [Windows DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) — trang 15, 44.
- [SQLite Backup](https://www.sqlite.org/backup.html) — trang 15, 32.
- [SQLite WAL](https://www.sqlite.org/wal.html) — trang 32, 34, 45.
- [OWASP WebSocket](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html) — trang 21, 33, 45.
- [Cloudflare WebSocket](https://developers.cloudflare.com/network/websockets/) — trang 21.
- [Orca](https://orca.dev/docs/cli/orchestration) — trang 22.
- [OpenClaw](https://docs.openclaw.ai/channels/channel-routing) — trang 22, 23, 47.
- [Session tools](https://docs.openclaw.ai/concepts/session-tool) — trang 22.
- [Codex](https://developers.openai.com/codex/app-server/) — trang 22, 24, 47.
- [Claude Code](https://code.claude.com/docs/en/channels-reference) — trang 22, 24, 47.
- [Agent Teams](https://code.claude.com/docs/en/agent-teams) — trang 22.
- [A2A](https://a2a-protocol.org/latest/specification/) — trang 22.
- [Outbound](https://docs.openclaw.ai/plugins/sdk-channel-outbound) — trang 23, 27.
- [Zalo Personal](https://docs.openclaw.ai/channels/zalouser) — trang 23.
- [Zalo Help](https://help.zalo.me/huong-dan/chuyen-muc/quan-ly-tai-khoan-zalo/loi-thuong-gap/tai-khoan-zalo-bi-tam-thoi-vo-hieu-hoa/) — trang 23.
- [Chatwoot](https://www.chatwoot.com/open-source) — trang 35.
- [Subiz](https://subiz.com.vn/bot/) — trang 35.
- [respond.io](https://respond.io/help/ai-skills/ai-skill-assign-to-agent-or-team) — trang 35.
- [Pancake](https://partners.pancake.vn/Meta) — trang 35.
- [Core ELv2](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/LICENSE.md) — trang 36, 43.
- [NOTICE](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/NOTICE.md) — trang 36.
- [Elastic](https://www.elastic.co/licensing/elastic-license) — trang 36.
- [Orca runtime](https://github.com/stablyai/orca/blob/v1.4.314/src/main/backend/backend-runtime-host.ts#L230-L285) — trang 36.
- [Orca Item](https://github.com/stablyai/orca/blob/v1.4.314/src/main/bots/bot-items-tables.ts#L41-L74) — trang 36.
- [SQLite](https://www.sqlite.org/copyright.html) — trang 36.
