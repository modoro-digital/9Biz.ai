# 9BIZ Local · Hồ sơ kiến trúc cho Sprint 0

**SAD 1.0 · 25/12/2026 · Nội bộ nhóm triển khai 9BIZ.AI**

Mục tiêu của nhóm trong 72 giờ là cài máy chủ, mời một nhân viên qua 4G và chứng minh người ấy chỉ nhìn thấy dữ liệu được giao. M01 và M02 phải chạy trên cùng bản cài. Với M03–M07, nhóm chuẩn bị hợp đồng và tình huống tích hợp cho ngày 7.

**Đội có thể phân việc và dựng khung trong môi trường cô lập với dữ liệu giả.** Bản xuất ngày 24/12 còn trống T0. Cần đối chiếu bảng đang dùng, ca làm, người kiểm, máy thử, tên miền và điện thoại 4G trước khi bắt đầu tính giờ.

## Mở hồ sơ

Giải nén toàn bộ gói để giữ đường dẫn tương đối. Tệp `9BIZ-Local-SAD.pdf` có mục lục bấm được ở trang 2. Bản `9BIZ-Local-SAD.docx` dùng cho nhận xét và sửa trong Word. Hai tệp ở gốc gói ZIP và ở thư mục `output/sad` trong repo. Số mục trong [bản Markdown](9BIZ-Local-SAD.vi.md) trùng số trang PDF.

| Người đọc | Bắt đầu ở đâu | Kết quả cần có |
|---|---|---|
| PO, PM và BA | [Phiếu chốt buổi mở Sprint](KICKOFF.md), [30 thẻ](SPRINT-0.md), [quyết định sau review](REVIEW.md) | Chốt T0, người nhận, người kiểm, các giới hạn quyền của USS02 và nơi lưu KH01. |
| Kiến trúc, Dev và DevOps | [Tiến trình và module](9BIZ-Local-SAD.vi.md#p04), [cài đặt](9BIZ-Local-SAD.vi.md#p08), [khởi động lại](9BIZ-Local-SAD.vi.md#p44) | Tách Desktop, dịch vụ Rust và connector. Xác định quyền cài, nơi lưu dữ liệu và điều kiện khôi phục. |
| Backend và Security | [Phân quyền và dữ liệu](9BIZ-Local-SAD.vi.md#p11), [hợp đồng](contracts/README.md), [đồng bộ](9BIZ-Local-SAD.vi.md#p45) | Đối chiếu DDL, lệnh quản trị IPC, API, luồng WSS, giao dịch và ca thu hồi. |
| Design, FE và Mobile | [17 màn hình](9BIZ-Local-SAD.vi.md#p29), [mẫu tương tác](prototype.html), [nhóm dữ liệu thử](9BIZ-Local-SAD.vi.md#p46) | Xác nhận trạng thái chờ, trống, lỗi, mất mạng, hết phiên và hành động phục hồi. |
| Nhóm Agent và tích hợp | [Cơ chế tham khảo](9BIZ-Local-SAD.vi.md#p22), [tích hợp kênh](9BIZ-Local-SAD.vi.md#p47) | Thử GH-01 qua kênh mô phỏng, kiểm đúng tài khoản, nguồn giá, người giữ ca và biên nhận gửi. |
| QA, người kiểm thẻ | [Kết quả thiết kế](TEST-REPORT.md), [phiếu bằng chứng thật](QA-EVIDENCE.md) | Lập dữ liệu hai Workspace, xác định điều kiện đạt DO03 và DO04, lưu minh chứng cùng mã bản cài. |
| Chủ dự án | [Rủi ro và phương án](9BIZ-Local-SAD.vi.md#p32), [đối thủ](9BIZ-Local-SAD.vi.md#p35), [nguồn](SOURCES.md) | Phân biệt nguồn yêu cầu, lựa chọn kỹ thuật cần duyệt và điều kiện trước khi mở thử nghiệm với khách hàng. |

## Đi thử một vòng trước buổi họp

1. Mở `prototype.html` bằng trình duyệt. Chỉ dùng dữ liệu mẫu. U01–U03 mô phỏng tạo Workspace, kiểm tra Tunnel và phát mã cho Mai.
2. Tắt giao diện Desktop trong bản mẫu. Qua U04–U08, nhận lời mời bằng tài khoản mới, đăng nhập, mở L1 và thử L2. So sánh danh sách trống với tình huống máy chủ ngừng hoạt động.
3. Ở U09 thử khóa khi mất kết nối và khi mất phản hồi. Đọc lại trạng thái rồi quay về phiên cũ. Ở U10 xem điều kiện phục hồi tại máy.
4. Thử U11–U17 để nhận diện tài khoản kênh, chuyển người xử lý, phân biệt trao đổi trong phòng với tin gửi khách và hoàn tác một chính sách giá.
5. Mở **Kiểm tra lại 36 tình huống giao diện** rồi chọn **Chạy 36 kiểm tra**. Thao tác này đặt lại dữ liệu mẫu. Các kiểm tra trên bản cài thật nằm riêng trong [QA-EVIDENCE.md](QA-EVIDENCE.md).

Web, Desktop và Mobile là các ứng dụng. Điện thoại trong Sprint 0 dùng trình duyệt. Zalo và Facebook là các kênh giao tiếp với khách. HTTPS dùng cho yêu cầu và truy vấn. WebSocket bảo mật (WSS) báo thay đổi cho ứng dụng. Khi nối lại, ứng dụng đọc bù qua HTTPS theo quyền hiện tại.

## Sơ đồ và hợp đồng có thể sửa

Mở [9BIZ-Local.drawio](9BIZ-Local.drawio) bằng diagrams.net hoặc draw.io Desktop. Thư mục `figures` có 13 bản SVG để xem riêng. Mã trang trên tab sơ đồ khác với số trang SAD.

| Tab | Nội dung | Trang SAD theo thứ tự |
|---|---|---|
| 01–03 | Bối cảnh, triển khai Windows, thành phần Rust | 04, 05, 06 |
| 04–05 | ERD của Workspace và CRM, dữ liệu Agent và hội thoại | 14, 25 |
| 06–08 | UML mời qua 4G, vòng đời mã, ngắt và nối lại WebSocket | 19, 20, 21 |
| 09–11 | UML luồng báo giá, người giữ ca, dạy và hoàn tác | 26, 27, 28 |
| 12–13 | Ca sử dụng theo vai trò, định tuyến theo kết nối và phiên | 11, 23 |

Để xem hợp đồng, bắt đầu với [OpenAPI](contracts/openapi.json), [DB máy chủ](contracts/control.sql) và [DB từng Workspace](contracts/workspace.sql). [Hướng dẫn kiểm](contracts/README.md) ghi yêu cầu Python, cách chạy lại và giới hạn từng bộ kiểm tra.

## Phạm vi bàn giao

Gói tài liệu gồm thiết kế, hợp đồng đề xuất, dữ liệu tổng hợp và mã kiểm tra thiết kế. Chưa có MSI, dịch vụ Rust hoặc tài khoản kênh được kích hoạt. Thư mục gốc ZIP có `SHA256SUMS.txt` để đối chiếu từng tệp sau khi giải nén. Không đính kèm lịch sử hội thoại, hồ sơ khách hàng hay tệp gốc EVETO.

Khi sửa hồ sơ, cập nhật phiên bản, số mục liên quan, bảng quyết định và kiểm tra lại ví dụ. Ghi tiến độ thật ở bảng Sprint chính. Đừng dùng bản xuất hoặc bản mẫu để xác nhận công việc trên hệ thống thật.

