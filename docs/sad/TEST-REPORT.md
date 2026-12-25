# 9BIZ Local 1.0 · Kết quả kiểm tra hồ sơ

**25/12/2026 · Windows · Dữ liệu tổng hợp**

Các kiểm tra dưới đây giúp phát hiện mâu thuẫn giữa hợp đồng, mô hình và giao diện trước khi đội triển khai. [QA01–QA10 trên phần mềm](QA-EVIDENCE.md) vẫn ở trạng thái **Chưa chạy**. Kết quả ở đây không xác nhận DO03, DO04, thời điểm T0 hay quyền mở pilot.

## Mô hình và hợp đồng

| Bộ kiểm | Kết quả | Phạm vi |
|---|---|---|
| [Local](contracts/check_local.py) | 17/17 | Giao dịch nhận lời mời, lỗi giữa chừng, hai nhóm, CRM, thu hồi phiên, sao lưu DB và giá. |
| [Ngày 7](contracts/check_day7.py) | 6/6 | Tách phiên, điều kiện gọi công cụ, ngân sách, bàn giao, trao đổi nội bộ và biên nhận. |
| [Hồi quy sau review](contracts/check_review.py) | 15/15 | Khởi tạo sau gián đoạn, quyền theo vai trò, ủy quyền tự hết hạn, mất phản hồi, snapshot, giành ca và hoàn tác. |
| Lặp riêng hai ca tranh chấp | 100/100 và 100/100 | Hai kết nối nhận cùng một mã. Hai kết nối nạp cùng sự kiện. Mỗi lần chỉ ghi một kết quả hợp lệ. |
| [Kiểm đặc tả](contracts/validate_spec.py) | Đạt | OpenAPI 3.1, 12 thao tác trên 11 đường dẫn, 84 ví dụ phản hồi JSON, 4 cặp schema và mẫu IPC/WSS. |

Ba dòng đầu là **38 ca riêng biệt**. Hai trăm lượt lặp kiểm độ ổn định của hai ca trong bộ Local. Không suy ra năng lực phục vụ đồng thời từ số lần lặp.

### Tái lập từ gói đã giải nén

Mở PowerShell tại thư mục chứa `prototype.html`. Lệnh đầu cho biết phiên bản máy đang dùng. Lệnh sau dùng DB tạm và thư viện chuẩn.

```powershell
python -B -c "import sys, sqlite3; print(sys.version, sqlite3.sqlite_version)"
python -B -m unittest discover -s contracts -p "check_*.py" -v
```

Đối chiếu trên Python 3.12.16 với SQLite 3.55.0 và Python 3.13.2 với SQLite 3.45.3. Cả hai môi trường đều chạy 38 ca và 200 lượt lặp từ gói giải nén. [Hướng dẫn hợp đồng](contracts/README.md) có lệnh lặp riêng. Kiểm đặc tả chạy trên Python 3.12 với `openapi-spec-validator` 0.9.0 và `jsonschema` 4.26.0.

### Những nhánh dễ sai đã thử lại

- Lặp yêu cầu khởi tạo có cùng SID, khóa và đầu vào sau khi máy chủ đã ghi xong. Lượt đọc lại không tạo Owner khác, không ghi thêm hay cấp phiên.
- Cho quyền người mời hết hạn trong khi mã vẫn còn thời hạn riêng. Owner có thể phát lại cho cùng mẫu. Cấp quyền lại không hồi sinh mã cũ. Xem trước và nhận mã cũ đều trả 410.
- Để quyền đọc L2 của Trainer hết hạn khi hai phiên vẫn còn hiệu lực. Mốc đồng bộ cũ trả 410. Chi tiết trả 404. Sự kiện chờ không lộ ID ngoài phạm vi. Mô hình không thay thế kiểm WSS trên mạng.
- Xen một lần ghi giữa đọc trang đầu và đọc mốc của cùng giao dịch. Đọc bù từ mốc cũ vẫn thu được thay đổi.
- Cho hai người cùng nhận một ca, thay đổi giá tại một Workspace rồi hoàn tác. Đối chiếu chủ ca, phiên bản, báo giá chưa gửi và biên nhận theo từng nhóm.

## Giao diện và tài liệu

| Hạng mục | Đã kiểm | Giới hạn |
|---|---|---|
| [Mẫu trình duyệt](prototype.html) | 17 màn U01–U17. Đạt 36/36 kiểm tra ở từng độ rộng 320, 390, 768, 1100 và 1440 px. Kiểm tràn ngang các màn. | Cửa sổ mô phỏng. Chưa chạy trên điện thoại, bàn phím ảo, công nghệ hỗ trợ hoặc đường truyền 4G thật. |
| [Sơ đồ](9BIZ-Local.drawio) | 13 trang đọc được, 378 phần tử đỉnh gồm cả nhãn và 150 cạnh. Kiểm hiển thị tại máy, thứ tự hình, tham chiếu và 13 bản SVG. | Chưa biên tập đồng thời với nhóm. |
| PDF và Word | 47 trang trong bản PDF và lần dàn trang bằng Microsoft Word. Kiểm tiêu đề theo từng trang, 13 hình, 73 bảng có thể sửa trong Word và các liên kết. | Số trang có thể đổi khi thay phông hoặc ứng dụng. Dùng số mục để tra cứu. |
| [Truy vết Sprint](SPRINT-0.md) | Đủ 30 thẻ tại hàng 7–36, gồm 20 P0 và 10 P1. Kiểm ID, mốc giờ, tiêu chí, phụ thuộc và vai trò kiểm theo bản xuất. | Chưa xác nhận các cập nhật mới trên Drive, T0, người nhận hay giờ trực. |
| [Nguồn](SOURCES.md) | 79 mục trong ZIP nguồn qua CRC. 74 mục có SHA-256 đối chiếu khớp. 49 địa chỉ công khai có phản hồi HTTP 200 tại thời điểm kiểm. | Hai liên kết Drive cần quyền đọc. Trạng thái HTTP chỉ cho biết truy cập được ở lần kiểm đó. |

### Kiểm tệp sau khi nhận

Chạy trong thư mục gốc ZIP đã giải nén. Mỗi dòng trong danh mục có SHA-256 của một tệp kèm đường dẫn tương đối. Danh mục không tự liệt kê chính nó. Dùng để phát hiện lỗi giải nén hoặc thay đổi nội dung.

```powershell
$ErrorActionPreference = 'Stop'
$checked = 0
foreach ($line in Get-Content -LiteralPath '.\SHA256SUMS.txt') {
    $expected, $fileName = $line -split '  ', 2
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $fileName).Hash
    if ($hash -ne $expected) { throw "Sai SHA-256 ở $fileName" }
    $checked += 1
}
"Đã kiểm $checked tệp."
```

## Phần cần bằng chứng khi triển khai

Kiểm cài mới, khởi động trước đăng nhập, IPC và quyền Windows, Tunnel thật, cookie, CSRF, WSS, 4G, thu hồi trên hai thiết bị, khôi phục cả tệp lẫn DB và kết nối nhà cung cấp thuộc phạm vi xác nhận của đội phát triển. Đọc [phản hồi từng vai trò](REVIEW.md), ghi kết quả từng lần thử vào bản sao [phiếu QA](QA-EVIDENCE.md) và đối chiếu cùng mã bản cài trước khi kết luận.

