# Kiểm hợp đồng của 9BIZ Local

Đây là bộ thí nghiệm và hợp đồng đề xuất cho KT02, MD01, MD02, MD03–MD07. Chỉ dùng dữ liệu tổng hợp. Không có máy chủ web, mã xác thực thật hoặc thao tác gửi ra ngoài. Các bộ kiểm tra tạo tệp tạm và tự đóng khi xong.

## Chạy từ thư mục chứa tài liệu SAD

Dùng Python 3.10 trở lên có SQLite 3.37 trở lên. Không cần pip để chạy ba tệp check_*.py.

```powershell
python -B -c "import sys,sqlite3; print(sys.version, sqlite3.sqlite_version)"
python -B contracts/check_local.py
python -B contracts/check_day7.py
python -B contracts/check_review.py
```

Mong đợi 17 ca Local, 6 ca ngày 7 và 15 ca hồi quy đều trả OK. Để lặp hai ca tranh chấp độc lập 100 lần mỗi ca, chạy từ cùng thư mục.

```powershell
python -B -c "import sys,unittest; sys.path.insert(0,'contracts'); import check_local as m; s=unittest.TestSuite(m.Local(t) for i in range(100) for t in ('test_two_accepts','test_duplicate_event_and_conflict')); r=unittest.TextTestRunner(verbosity=0).run(s); sys.exit(not r.wasSuccessful())"
```

## Đọc tệp nào

| Tệp | Mục đích | Điều cần hiểu |
|---|---|---|
| [control.sql](control.sql) | DB của máy, giữ chỗ theo SID đã xác thực và requestId, định danh nhóm, hostname. | Hồ sơ host tách khỏi DB từng Workspace. Chỉ 9bizd có quyền đọc. |
| [workspace.sql](workspace.sql) | DDL tham chiếu cho mỗi DB nhóm. Tên cột khóa, FK, UNIQUE và CHECK. | Mở riêng từng DB. Bật FK mỗi lần kết nối. Các đề xuất ngày 7 ở trang 25 chưa có migration. |
| [openapi.json](openapi.json) | 12 thao tác trên 11 đường dẫn HTTPS. Có 84 phản hồi JSON làm mẫu, phần còn lại là 204. Có request mẫu, mã phản hồi và schema cấm trường thừa. | Host .invalid có chủ đích. Không gửi yêu cầu Internet. Định tuyến hostname trước khi tra phiên. |
| [local-create.schema.json](local-create.schema.json) và [ví dụ](local-create.example.json) | POST /workspaces là lệnh IPC tại máy, không phải endpoint Internet. | Kiểm ACL hệ điều hành và người khởi tạo tách khỏi việc kiểm JSON. |
| [local-result.schema.json](local-result.schema.json) và [ví dụ](local-result.example.json) | Kết quả IPC theo từng nhánh thành công, đang xử lý, từ chối và lỗi. | 201 tạo lần đầu, 200 khi lặp đã xong, 202 nếu đang chạy, 409 khi đổi dữ liệu. |
| [control-frame.schema.json](control-frame.schema.json) và [ví dụ](control-frame.example.json) | Điều khiển WSS bằng ready hoặc sync.required. | Không chứa mã tài nguyên, không thay cursor. |
| [event.schema.json](event.schema.json) và [ví dụ](event.example.json) | Loại sự kiện ứng dụng trên WSS và API đọc bù. | Không chứa payload khách. Dấu ready là thông báo điều khiển của giao thức trước khi đọc bù. |
| [check_local.py](check_local.py) | Kiểm tính nguyên tử, tách dữ liệu, tranh chấp, phiên và giá trên dữ liệu giả. | Ký hiệu digest và password_phc chỉ là chuỗi thử. Chưa kiểm Argon2id, xác thực người dùng, trang web hay REST. Tài khoản ký hiệu O là Owner. |
| [check_day7.py](check_day7.py) | Mô hình trạng thái một hội thoại với nhiều ngữ cảnh. | Chạy trong bộ nhớ, chưa kiểm giao thức thật, nhiều tiến trình hoặc server. |
| [check_review.py](check_review.py) | Kiểm thay đổi sau review trên tệp tạm, hai kết nối SQLite và tình huống tiêm lỗi. | Không gọi SCM, DPAPI hay kênh bên ngoài. Hình thức lỗi 503 là quy ước mô hình. |
| [validate_spec.py](validate_spec.py) | Kiểm OpenAPI, ví dụ request và response, schema IPC và WSS. | Lệnh độc lập tùy chọn, dùng các thư viện dưới đây. |

## Kiểm tra đặc tả tùy chọn

Để tái lập trên Python 3.12, dùng môi trường tách biệt với `openapi-spec-validator==0.9.0` và `jsonschema==4.26.0`, sau đó chạy `python -B contracts/validate_spec.py` từ thư mục SAD. Đã kiểm 12 thao tác, 84 ví dụ phản hồi JSON và bốn cặp schema/mẫu. Kiểm tiêu đề no-store, Origin và CSRF ở mức mô tả, cấm tự truyền role khi nhận mã và cấm trường thừa. Các lệnh kiểm thiết kế không cần truy cập máy chủ sản phẩm.

## Quy ước cho lần triển khai đầu

- Xác minh host, vai trò và trạng thái thành viên ở server. Không nhận cờ đặc quyền từ trình duyệt. Không cấp quyền khởi tạo host qua loopback HTTP.
- `email_key` dùng chính sách chuẩn hóa nhất quán khi tạo và đăng nhập. Không tự bỏ dấu chấm hoặc phần sau dấu cộng. Thời điểm lưu SQL dùng giây Unix UTC, JSON dùng RFC 3339 có múi giờ. Quy tắc giá GH-01 dùng giờ Việt Nam.
- Mỗi lời mời thuộc một nhóm và một vai trò. Chỉ giao tự động lead mẫu, trong cùng giao dịch. Với mã đã dùng, không trả lại bí mật và không khôi phục phiên cũ.
- Bộ hồi quy kiểm năm vai trò. Ủy quyền mời theo Workspace, khóa theo thành viên, đọc theo lead. Giữ nguyên quyền cũ sau LOGIN_REQUIRED. Một mã chờ trên một mẫu. Cấp lại mã sau khi giải phóng giữ chỗ. Xem cách hiểu USS02 tại mục 46 của SAD.
- Khi tạo nhóm đầu tiên bị mất phản hồi sau ready, đúng SID được chỉ định và đúng requestId, input_tag có thể đọc lại 200 mà chưa cần phiên Owner. Không ghi gì, không cấp phiên. Sai SID trả 403, đổi nội dung cùng khóa trả 409, lệnh mới cần xác thực Owner.
- Mã của quản lý có thêm hạn ủy quyền gốc issuer_grant_until. Giới hạn này không tăng khi gia hạn. Cấp mới cho cùng mẫu phải kiểm cùng điều kiện hiệu lực như preview và accept, giải phóng chỗ hết hiệu lực trong giao dịch phát.
- Khi cấp lại ủy quyền, tránh hồi sinh mã cũ bằng cách thu hồi mã chờ và tăng auth_epoch của người cấp đã mất quyền. Khi đổi người nhận lead, đánh dấu scope_epoch của cả người cũ và mới. Mốc cũ trả 410 khi phiên còn hiệu lực, phiên bị hủy trả 401.
- scopeValidUntil là thời điểm hết hạn quyền đọc gần nhất, null khi không có hạn theo quyền. Đến hạn, dừng hiển thị, bỏ cache, bỏ hàng đợi WSS trước khi dựng lại danh sách. /changes với mốc cũ trả 410 khi phiên còn hiệu lực, kể cả nếu bộ dọn nền chưa chạy.
- Dùng transaction đọc ngắn để lấy trang đầu và cursor. Giao mẫu và ghi lead.changed cùng giao dịch nhận. Đăng ký trước ready. Lọc quyền khi phát và đọc bù. Không đưa ID ngoài phạm vi vào luồng.
- Ca snapshot dùng WAL trên hai kết nối trong thư mục tạm để ép lần ghi xen giữa. Không dùng cấu hình thử làm mặc định của sản phẩm. Xem ADR 08 và mục 45.
- Xung đột mã sự kiện khác nội dung phải được ghi nhận cách ly. Mô hình chỉ trả CONFLICT. Thời gian bận dài hoặc lỗi ghi không được xác nhận thành công.
- Ghi audit và thay đổi cùng giao dịch. Nếu mẫu đã đổi, chỉ hủy mã và ghi lý do, không thêm thành viên. Nhật ký từ chối dùng luồng riêng đã lọc, không phục hồi giao dịch lỗi chỉ để ghi audit. Thu hồi quyền phải chặn đọc, tải và đẩy dữ liệu.
- Sử dụng lớp lưu bí mật thực tế và bộ tạo số ngẫu nhiên của thư viện được duy trì. Không mang fixture vào bản chạy. Không dựa vào bộ kiểm này để xác nhận ứng dụng đã cài hoặc đủ điều kiện chạy qua Internet.

