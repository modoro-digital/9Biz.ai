# 9BIZ Local · Nhật ký review và quyết định kỹ thuật

Ngày 25/12/2026. Bảy vai trò Orca đã phản hồi trên SAD 0.9. Dev và QA đối chiếu riêng các phụ lục, hợp đồng và mẫu kiểm của bản 1.0. Bảng sau ghi việc đã sửa và phần tiếp tục phải chứng minh. Không có chữ ký nghiệm thu sản phẩm, xác nhận T0 hay quyết định phát hành trong gói này.

## Phạm vi quyết định

- **Có thể bắt đầu** phân công, dựng khung Rust, thiết kế UI, hợp đồng, kiểm thử tự động và dựng môi trường cô lập với dữ liệu giả.
- **Trước khi tính 72 giờ** đối chiếu bảng chính, xác nhận ca làm, T0, máy, 4G, địa chỉ thử, người làm và người kiểm. Chốt CRM cho KH01. Xem [phiếu kickoff](KICKOFF.md).
- **Trước khi nghiệm thu** có bằng chứng thật của DO03 và DO04 trên cùng bản cài, đọc các kết quả P0 còn lại và chốt DH03 theo [bảng Sprint](SPRINT-0.md).
- **Trước pilot mở rộng** xử lý mọi lỗi phạm vi, kiểm khôi phục, cô lập máy cũ và xác nhận quyền dùng dữ liệu, kênh, mô hình. Dùng [phiếu bằng chứng](QA-EVIDENCE.md).

## Phản hồi đã được xử lý thế nào

| Vai trò và lượt review | Thay đổi cụ thể của bản 1.0 | Việc còn mở |
|---|---|---|
| PM · `msg_15df0f0cf3a0` | [Mục 37–43](9BIZ-Local-SAD.vi.md#p37) cùng KICKOFF.md chỉ ra C5, E7:E15, cách kiểm năng lực 70/30, người kiểm độc lập và nơi lưu KH01. KT02 thống nhất phạm vi 14–21. | PO và PM cập nhật xác nhận thật. Không tự hạ tiêu chí quản lý danh sách khách. |
| BA · `msg_3ea50faf61b8` | [Mục 46](9BIZ-Local-SAD.vi.md#p46) phân biệt 5 vai trò, ủy quyền, đăng nhập email có sẵn và bộ giá G, P. Hai ưu đãi cùng khớp chuyển người. SPRINT-0.md bổ sung điều kiện từng thẻ. | PO chốt cách diễn giải USS02 cho người trực và ngoại lệ trước khi đóng KT02. |
| Design · `msg_0022dae7348b` | [Mẫu U01–U17](prototype.html) chặn khi host tắt, không báo khóa trước xác nhận, đồng nhất Mai và Lan. Có trạng thái đang gửi, 422, 409, 410, danh sách rỗng, hết phiên, tải lại và cảnh báo máy ngủ. | Thử U01–U09 với API thật. Kiểm trên điện thoại, bàn phím, hỗ trợ đọc và quay bằng chứng UX02. |
| Dev · `msg_849324feeedd` | [Mục 44–45](9BIZ-Local-SAD.vi.md#p44) cùng [control.sql](contracts/control.sql), [workspace.sql](contracts/workspace.sql) và [OpenAPI](contracts/openapi.json) chốt cách lặp IPC, giữ chỗ một mã, ghi thay đổi lead cùng nhận mời và giữ cursor trang đầu. | Dừng tiến trình bản chạy ở các điểm ghi. Đối chiếu kết quả API lúc ghi xen giữa trang và mốc. |
| DevOps · `msg_314e65ff555f` | [Mục 8–10](9BIZ-Local-SAD.vi.md#p08), 32 và 44 tách máy build và máy cài, quy định WebView2, SID, hai dịch vụ, vòng đời token-file và máy phục hồi cô lập. | Thử trên MSI thật, trước đăng nhập Windows, bằng 4G thật. Đo RPO và RTO trước pilot có dữ liệu thật. |
| Security · `msg_4ddc3e178bae` | [Mục 13–21](9BIZ-Local-SAD.vi.md#p13), 44–46 và QA04–QA07 kiểm IPC, hostname, Origin, CSRF, no-store, mã sau phục hồi, quyền tại lúc phát và đọc bù. | Kiểm ACL, proxy, cookie, log, thu hồi quyền trên hai thiết bị và xử lý bí mật trên cùng bản cài. |
| QA · `msg_ff9240672192` | [Phiếu QA](QA-EVIDENCE.md) bổ sung nội dung L1 khác nhau, số dòng từng giao dịch, DB bận, mất phản hồi, khởi động lại, tranh chấp nhận ca và kiểm giá hai Workspace. [Bộ hồi quy](contracts/check_review.py) dùng DB tạm. | Mô hình chỉ kiểm quy tắc. QA01–QA10 trên ứng dụng chưa chạy. |

## Đối chiếu phần sửa trong bản 1.0

| Lượt | Điểm chốt sau khi kiểm lại | Bằng chứng trong mô hình hiện hành |
|---|---|---|
| Dev · `msg_eaa898b37cc6` | Ngoại lệ lặp yêu cầu khởi tạo ban đầu chỉ đọc kết quả. Cùng SID chỉ định, requestId và input_tag được đọc lại sau ready, không cấp phiên hay ghi mới. Cấp lại mẫu dùng cùng điều kiện kiểm mã với preview và accept. | `test_bootstrap_concurrent_and_rename_recovery` kiểm 200, 202, 403, 409 và không ghi sau khi mở lại DB. `test_invitation_grant_scope_expiry_and_revoke` kiểm giải phóng tại thời điểm hết quyền. |
| QA · `msg_c37ab3922cf0` | Giữ hạn ủy quyền gốc tại mã, kiểm gia hạn khi mã chưa hết hạn tự thân. Cursor mang hạn đọc sớm nhất. Hai phiên Trainer phải bỏ mốc và không nhận L2 khi quyền tự hết. | Mẫu cấp lại không phục hồi mã cũ, không thêm thành viên hoặc sự kiện từ mã đó. `test_queued_events_recheck_assignment_and_grant` kiểm 410 với mốc cũ, chi tiết 404, mốc mới trả danh sách trống trên hai phiên. |

QA chạy độc lập bản ứng viên 0.9 với 17 ca Local, 6 ca ngày 7 và 200 lượt lặp. Khi đối chiếu bản 1.0, QA chạy thêm 15 ca hồi quy. Các thử nghiệm bổ sung đã phát hiện các nhánh tự hết hạn kể trên. Người biên soạn đã cập nhật và kiểm lại sau phản hồi. Xem [kết quả kiểm](TEST-REPORT.md). Bản sau chỉnh sửa không được coi là đã có phê duyệt cuối của tất cả vai trò.

## Nhận dạng bản gửi review ban đầu

SAD 0.9 có 43 trang. Bản 1.0 giữ các số mục và thêm 44–47. Lưu dấu đối chiếu thay vì phân phối đồng thời hai phiên bản.

- PDF 0.9 · SHA-256 `52d983e7654c3568bc763bc8d73632f5b28a4b13029626038afeeeea8efb1739`
- Markdown 0.9 · SHA-256 `123782db74d8bf8e92ae7a3d09e8092cc6c8670f4899782c6ff94cf5f395ae75`

