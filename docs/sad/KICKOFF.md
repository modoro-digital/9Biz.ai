# 9BIZ Local · Phiếu chốt trước Sprint 0

Dùng tại buổi họp mở Sprint. Đây là phiếu trống. [Bảng Sprint 0 trực tiếp](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit) là nơi nhóm xác nhận T0, giờ làm và trạng thái thẻ. [Danh sách 30 thẻ](SPRINT-0.md) phản ánh bản xuất ngày 24/12/2026.

## Mục tiêu để cùng kiểm

Một Owner tạo Workspace tại máy, phát lời mời một lần và đóng giao diện Desktop. Mai mở liên kết qua 4G, tự đặt mật khẩu, đăng nhập và tải đúng L1. Mai không đọc được L2 hay dữ liệu ở Workspace khác. Khi Owner khóa Mai, cả hai phiên đang mở đều mất quyền.

## Bắt đầu cuộc họp bằng một lượt thử

1. Mở [mẫu ngoại tuyến](prototype.html). Tạo nhóm A, kiểm tra Tunnel mẫu, đến Thành viên, phát mã rồi đóng Desktop trong mẫu.
2. Nhận bằng email mới và đăng nhập. Mở L1, thử L2, danh sách trống, kết nối đứt và phục hồi. Ở U09 thử mất phản hồi rồi đọc lại, mở tab cũ để thấy 401.
3. Mở [SAD mục 12](9BIZ-Local-SAD.vi.md#p12) và [mục 46](9BIZ-Local-SAD.vi.md#p46). Chốt ai được đọc, mời và khóa. Chỉ định người kiểm tra từng luồng.
4. Xem các điều kiện dưới đây, chọn dữ liệu giả và nơi lưu bằng chứng. Bản mô phỏng là phương tiện trao đổi của đội. Không dùng kết quả mô phỏng để đánh dấu DO03 hoặc DO04 đã đạt.

## Các ô phải có người xác nhận

| Nhóm | Thông tin cần ghi | Trạng thái tại bản xuất | Giá trị đã chốt |
|---|---|---|---|
| PO / PM | Đã đối chiếu Drive, thay đổi so với 30 thẻ, T0 tại Sprint 0!C5, giờ Việt Nam | C5 trống | … |
| PM | Giờ đăng ký Ca làm!E7:E15, phân ca, lịch offline, người trực, người thay thế | Chín ô giờ trống | … |
| PM / từng người | Người nhận, vai trò kiểm độc lập và mốc báo lại trên thẻ P0 | Chưa xác nhận | … |
| DevOps / Dev | Máy build sạch và VM Owner riêng, phiên bản Windows, chỗ lưu MSI và SHA | Cần xác nhận | … |
| Owner / DevOps | SID được chỉ định, quản trị tên miền thử, Named Tunnel, người được phép mở và ngắt đường thử | Chưa xác nhận | … |
| QA / FE | Điện thoại, SIM 4G, trình duyệt, thiết bị thứ hai, giờ chạy lại | Chưa xác nhận | … |
| QA / Security | Hai Workspace giả với cùng L1 nhưng dữ liệu khác, quyền hạn, nơi giữ bằng chứng đã lọc | Chưa chạy | … |
| PO / Kinh doanh | Tên CRM đã được cấp quyền cho KH01, người quản lý danh sách và người có quyền kiểm | Chưa xác nhận | … |

Chỉ ghi mã máy hoặc tham chiếu được phép. Không đưa mã mời, khóa, cookie, tên miền nhạy cảm hoặc thông tin khách vào phiếu. Khi chưa có CRM được cấp phép, dùng mẫu giả cho tiêu chí chọn và kịch bản hẹn. PO quyết định thay đổi phạm vi nếu có. Không tự đóng KH01 bằng chứng cứ thiếu.

## Quyết định kỹ thuật cần ghi vào thẻ

| Thẻ | Đề xuất trong SAD | Người quyết định hoặc kiểm | Ghi nhận |
|---|---|---|---|
| KT01 | Windows 11 x64 thử trước, Tauri 2, 9bizd chạy bằng NineBizLocal, NineBizTunnel quản lý connector | Kiến trúc và DevOps | … |
| KT02 | IPC đặc quyền, DB riêng, 12 thao tác web, ảnh chụp cùng mốc, mã phản hồi, giới hạn SID và quyền đọc lại | Dev và BA | … |
| MD01 | Mã chỉ tạo mới. Email cũ chỉ đăng nhập. Không giao lead ngoài mẫu hoặc thay đổi quyền | BA và PO | … |
| MD02 | USS02 theo vai trò. Mai đọc L1, Lan đọc L2. Quyền đọc tạm thời có hạn, quản lý và Owner xem trong nhóm | BA, FE và PO | … |
| MD05 / MD07 | Hai ưu đãi đồng thời chưa có ưu tiên thì chuyển người. Chưa bật kênh thật | BA và chủ chính sách giá | … |
| DO02–DO04 | Cùng hash MSI, kiểm cả trước phiên Windows, 4G, quyền và thu hồi | DevOps, QA và người kiểm trên thẻ | … |

### Kiểm quỹ giờ trước khi giao

- Hiếu, Huy, Khang và Vy theo tỷ lệ 70% video và 30% chuyên môn trên tuần. Tính phần chuyên môn bằng giờ tự đăng ký nhân 0,30. Kiểm riêng RD03 của Huy giờ 24, UX02 của Hiếu giờ 48, DO04 của Khang giờ 66 và MK05 của Vy giờ 60.
- Phát đang được gợi ý KT02, MD01, MD02. Nam có thể hỗ trợ sau DO01 nếu nhận ca và không ảnh hưởng DO02. Nếu người kiểm cũng tham gia làm, chỉ định người khác đủ năng lực và ghi thay đổi. Tên trong bảng là gợi ý.
- Mốc T0+6, +12, +24, +48, +60, +66, +72 là giờ trôi qua, không tự suy ra từ ngày tạo SAD. [SAD mục 37–39](9BIZ-Local-SAD.vi.md#p37) và SPRINT-0.md có đủ phụ thuộc.

## Kết luận ghi tại cuộc họp

- [ ] Đã đối chiếu bản trực tiếp, chốt ca và xác nhận người chịu trách nhiệm.
- [ ] Đã có máy thử, kế hoạch ổn định tên miền, SIM và người kiểm độc lập.
- [ ] Đã quyết định nơi lưu bằng chứng KH01 và cách xử lý dữ liệu thật chưa được duyệt.
- [ ] PO hoặc PM đã quyết định thời điểm T0, cập nhật C5 và xác nhận các hạn được tính đúng.

Nếu còn trống, ghi thẻ bị ảnh hưởng, người xử lý, mốc báo lại và những phần vẫn làm được trong môi trường cô lập. Chỉ tính mốc 72 giờ theo quyết định được ghi trong bảng chính.

**Tại DH03** · Đọc [phiếu QA](QA-EVIDENCE.md), kiểm 19 P0 khác trên bằng chứng, ghi quyết định và kế hoạch ngày 7. Sau khi người kiểm xác nhận DH03, kiểm lại đủ 20 P0. Ghi rõ chưa đạt nếu thiếu bằng chứng thật hoặc còn lỗi quyền, mất dữ liệu hay gửi lặp chưa xử lý.

