# Tài liệu kiến trúc

| Tệp | Nội dung |
|---|---|
| [9BIZ-Architecture-Full.vi.md](9BIZ-Architecture-Full.vi.md) + [9BIZ-Architecture-Full.vi.pptx](9BIZ-Architecture-Full.vi.pptx) | **Bộ tài liệu hợp nhất (cặp 2 tệp, 69 slide — không giới hạn slide)**: gom toàn bộ 6 tài liệu kiến trúc + RD v1.1, tổ chức theo 3 vấn đề trọng tâm (webapp-first & cài một lệnh; queue bền vững & Zalo cá nhân zca-js QR, không Zalo OA/webhook; SQLite → PostgreSQL), kèm kiến trúc hiện có M01–M07, tích hợp Hook/Plugin/Webhook/Integration/MCP, đối chiếu OpenClaw/Orca, tác động SAD, lộ trình R-01…R-08. MD chi tiết cho agent + phụ lục kịch bản từng slide; PPTX có hình minh họa + 69 speaker notes. |
| [9biz-source-architecture.vi.md](9biz-source-architecture.vi.md) | **Mô tả mã nguồn đang dựng**: cây thư mục, crate/component, agent, plugin, kênh, MCP, API/WSS, dữ liệu, cách chạy và giới hạn. Đọc tệp này khi cần hiểu hoặc mở rộng mã. |
| [9biz-source-tree.vi.md](9biz-source-tree.vi.md) | **Mô hình source tree**: cây thư mục có chú thích, mục đích từng nhóm thư mục, quy ước đặt tên và cấu trúc mẫu để thêm module, agent, plugin, kênh, MCP, migration, web, test. |
| [../vi/screens-and-menu.md](../vi/screens-and-menu.md) | **Danh sách màn hình và cây menu (đề xuất)**: 109 màn và 82 popup của web app, chức năng từng màn, thứ tự lập trình và đối chiếu với U01–U17 trong SAD. |
| [9biz-integration.vi.md](9biz-integration.vi.md) | **Thiết kế cơ chế tích hợp**: hooking pre-action/after-commit + outbox, vòng đời plugin, webhook inbound/outbound, integration/OAuth/secret_ref, MCP hai chiều, bảng dữ liệu/API/lộ trình đề xuất và đối chiếu hiện trạng. |
| [9biz-openclaw-orca-analysis.vi.md](9biz-openclaw-orca-analysis.vi.md) | **Đối chiếu GitHub OpenClaw & Orca**: cấu trúc repo, plugin/hook/webhook/connector/MCP, sandbox/consent, bài học áp dụng và không nên sao chép cho 9BIZ.AI. |
| [../rd/9BIZ-RD.vi.md](../rd/9BIZ-RD.vi.md) + [9BIZ-RD.vi.pptx](../rd/9BIZ-RD.vi.pptx) | **Bộ tài liệu RD v1.1 (cặp 2 tệp, bản 20 slide)**: webapp-first cài một lệnh + setup web, queue worker bền vững, quyết định SQLite/PostgreSQL, tác động SAD, lộ trình R-01…R-08; MD cho agent + 20 slide có hình minh họa và speaker notes. Bản đầy đủ hợp nhất với toàn bộ kiến trúc ở `9BIZ-Architecture-Full.vi.*` phía trên. |
| [9biz-architecture.vi.md](9biz-architecture.vi.md) | Phân tích thiết kế ban đầu từ Orca 1.4.314, bảng module M01–M07 và quyết định nền tảng. |
| [check_invariants.py](check_invariants.py) | Mô hình SQLite độc lập bằng Python để kiểm các bất biến giao dịch. |
| [9biz-architecture.drawio](9biz-architecture.drawio) | Sơ đồ chỉnh sửa được của bản phân tích. |
