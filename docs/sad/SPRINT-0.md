# Bảng truy vết Sprint 0, 9BIZ Local

Bản xuất ngày 24/12/2026. [Mở bảng có thẩm quyền cập nhật tiến độ](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit). Bản này dùng cho đối chiếu, không ghi trạng thái ngược về Drive. Mốc giờ tính từ T0, giờ Việt Nam. Họ tên trong nguồn là gợi ý, người nhận phải tự xác nhận. Vai trò kiểm tra khác với người làm.

Nguồn là 9BIZ-Local-Sprint-0.xlsx, tab Công việc B7:P36. Có 20 P0 và 10 P1. C5 của tab Sprint 0 còn trống khi xuất. Mỗi thẻ cần người nhận, trạng thái, giờ báo lại, kết quả, liên kết đã che dữ liệu và vai trò kiểm tra. Không có bằng chứng trên máy thật thì không đóng DO03 hay DO04.

**Trước T0** · [Phiếu chốt tại buổi mở Sprint](KICKOFF.md). Xác minh giờ đăng ký E7:E15 của tab Ca làm và người kiểm độc lập. Xem [các ca thật chưa chạy](QA-EVIDENCE.md). Các dòng “Bổ sung từ SAD” là đề xuất sau review. Nội dung gốc của từng thẻ được giữ riêng.

## DH01 / P0 / Giờ 6 / Chốt giờ bắt đầu và ca làm

Nhóm Điều phối. Gợi ý Lam Nguyen. Vai trò kiểm tra là Kinh doanh. Phụ thuộc không ghi trong bảng.

Ghi giờ bắt đầu, lịch offline, người trực và ca đã xác nhận. Đánh dấu rõ vị trí còn thiếu người.

**Bổ sung từ SAD** · Chốt trước khi tính T0. Đối chiếu lịch 70/30 và xác nhận người thay ca có người kiểm độc lập.

[SAD trang 37, 43](9BIZ-Local-SAD.vi.md#p37) — Công việc, hàng 7.

## DH02 / P0 / Giờ 6 / Chốt kịch bản demo và phạm vi

Nhóm Điều phối. Gợi ý Lam Nguyen. Vai trò kiểm tra là Backend API. Phụ thuộc không ghi trong bảng.

Ghi một luồng xuyên suốt từ cài mới tới mở hồ sơ bằng 4G. Tách mục tiêu ngày 7 khỏi phần phải chạy thật.

[SAD trang 01, 19](9BIZ-Local-SAD.vi.md#p01) — Công việc, hàng 8.

## RD01 / P0 / Giờ 24 / Thử đường dẫn Workspace cố định

Nhóm R&D. Gợi ý Ngọc Nam. Vai trò kiểm tra là Backend API. Phụ thuộc DH02.

Đo kết quả sau khi khởi động lại Tunnel bằng tài khoản thử được phép. Thiếu tên miền thì ghi rõ giới hạn và phần chưa kiểm chứng.

[SAD trang 10](9BIZ-Local-SAD.vi.md#p10) — Công việc, hàng 9.

## RD02 / P1 / Giờ 24 / Kiểm tra khả năng giữ phiên kênh

Nhóm R&D. Gợi ý Phát Nguyễn Tiến. Vai trò kiểm tra là DevOps. Phụ thuộc DH02.

Dùng hai tài khoản mô phỏng. Ngắt A, xác nhận B còn nhận đúng tin. Ghi rủi ro quyền truy cập trước khi thử Zalo Personal thật.

[SAD trang 23](9BIZ-Local-SAD.vi.md#p23) — Công việc, hàng 10.

## RD03 / P0 / Giờ 24 / Xác định tình huống khách cần nhất

Nhóm R&D. Gợi ý Huy Bùi tuấn. Vai trò kiểm tra là Kinh doanh. Phụ thuộc không ghi trong bảng.

Lập danh sách câu hỏi về báo giá, xử lý ngoại lệ và bàn giao. Tách phản hồi đã thu được khỏi giả thuyết cần hỏi.

[SAD trang 35](9BIZ-Local-SAD.vi.md#p35) — Công việc, hàng 11.

## KT01 / P0 / Giờ 12 / Chốt kiến trúc Local

Nhóm Kiến trúc. Gợi ý Lam Nguyen. Vai trò kiểm tra là DevOps. Phụ thuộc DH02.

Đối chiếu sơ đồ ở tab Kiến trúc. Ghi quyết định về tiến trình Rust, ranh giới dữ liệu, nguồn AI và cách truy cập từ xa.

**Bổ sung từ SAD** · Xem sơ đồ máy chủ và phụ lục 44. Chốt SID khởi tạo, hai dịch vụ, ACL, quyền luân chuyển token và thứ tự khởi động.

[SAD trang 04–10](9BIZ-Local-SAD.vi.md#p04) — Công việc, hàng 12.

## KT02 / P0 / Giờ 24 / Chốt API và dữ liệu cho bản thử

Nhóm Kiến trúc. Gợi ý Phát Nguyễn Tiến. Vai trò kiểm tra là BA. Phụ thuộc KT01.

Có ví dụ tạo nhóm, phát và nhận lời mời, đọc lead. Mỗi API có quyền, dữ liệu mẫu và ca từ chối. Không lưu khóa trong Git.

**Bổ sung từ SAD** · Xem thêm phụ lục 44–46. PO xác nhận cách hiểu USS02 theo từng vai trò. Mọi phản hồi web đều no-store. Khi U09 mất phản hồi, đọc lại trạng thái. Đóng thẻ sau khi có đủ request, response, ca sai và kiểm hợp đồng.

[SAD trang 14–21](9BIZ-Local-SAD.vi.md#p14) — Công việc, hàng 13.

## UX01 / P0 / Giờ 24 / Thiết kế luồng Owner và thành viên

Nhóm UX/UI. Gợi ý Vu Nguyen. Vai trò kiểm tra là BA. Phụ thuộc DH02.

Người khác bấm qua được các màn hình tạo nhóm, mời, đặt mật khẩu, mở hồ sơ. Có trạng thái lời mời đã dùng và hết hạn.

**Bổ sung từ SAD** · Bấm mẫu ngoại tuyến U01–U09, kiểm mất phản hồi ở U09, nhánh 422, 409, 410, danh sách trống và hết phiên.

[SAD trang 29–30](9BIZ-Local-SAD.vi.md#p29) — Công việc, hàng 14.

## UX02 / P0 / Giờ 48 / Nối giao diện nhận lời mời trên điện thoại

Nhóm UX/UI. Gợi ý Hieu Nguyen. Vai trò kiểm tra là Mobile. Phụ thuộc UX01, KT02.

Điền email, đặt mật khẩu và xem lead từ trình duyệt di động. Lỗi mời lại hiển thị đúng. Có video hoặc bản chạy thử.

**Bổ sung từ SAD** · Đo với API trên điện thoại thật. Lỗi 401 xóa dữ liệu, 404 không lộ lead, mất mạng không hiển thị thành công.

[SAD trang 17–21](9BIZ-Local-SAD.vi.md#p17) — Công việc, hàng 15.

## DO01 / P0 / Giờ 24 / Dựng bản chạy và kiểm tra tự động

Nhóm DevOps và QA. Gợi ý Ngọc Nam. Vai trò kiểm tra là Backend API. Phụ thuộc KT01.

Từ máy sạch chạy được lệnh cài, build và test. Ghi mã commit, kết quả kiểm tra và cách khởi động dịch vụ nền.

**Bổ sung từ SAD** · Kiểm từ môi trường build sạch. Độc lập với VM Owner không có toolchain của DO02.

[SAD trang 08–09](9BIZ-Local-SAD.vi.md#p08) — Công việc, hàng 16.

## MD01 / P0 / Giờ 48 / M01. Tạo Workspace và lời mời

Nhóm Module. Gợi ý Phát Nguyễn Tiến. Vai trò kiểm tra là BA. Phụ thuộc KT02, DO01.

Chạy USS01. Link chỉ cho phép tạo một thành viên. Chặn truy cập chéo Workspace và thu hồi được phiên.

**Bổ sung từ SAD** · Email mới nhận quyền đúng một lần. Email đã có chỉ được yêu cầu đăng nhập, không giao thêm L1. Mã còn chờ phải được thu hồi nếu không dùng. Kiểm cấp và thu hồi quyền quản lý, sai người, sai thời hạn và vô hiệu phiên.

[SAD trang 17–20](9BIZ-Local-SAD.vi.md#p17) — Công việc, hàng 17.

## MD02 / P0 / Giờ 48 / M02. Mở đúng khách hàng mẫu

Nhóm Module. Gợi ý Phát Nguyễn Tiến. Vai trò kiểm tra là FE. Phụ thuộc KT02, DO01.

Chạy USS02 với một lead mẫu. Thành viên thấy đúng bản ghi. Gửi lặp không tạo trùng. Người ngoài nhóm bị từ chối.

**Bổ sung từ SAD** · Theo Local tr. 6 và cách hiểu đề xuất USS02, Owner và quản lý thấy cả nhóm. Sales và CSKH chỉ thấy hồ sơ được giao. Trainer chỉ thấy đúng bản ghi được cấp còn hạn. Cùng ID L1 ở hai nhóm phải trả hai nội dung riêng. Đọc theo mốc từ cùng snapshot. Xem trang 45–46.

[SAD trang 14, 18](9BIZ-Local-SAD.vi.md#p14) — Công việc, hàng 18.

## MD03 / P1 / Giờ 48 / M03. Đặc tả tạo và chạy Agent

Nhóm Module. Gợi ý Lam Nguyen. Vai trò kiểm tra là Backend API. Phụ thuộc KT01.

Chốt đầu vào, nguồn AI do doanh nghiệp chọn, kênh thử và kết quả mong đợi của USS03. Chạy tích hợp vào ngày 7.

[SAD trang 23–25](9BIZ-Local-SAD.vi.md#p23) — Công việc, hàng 19.

## MD04 / P1 / Giờ 48 / M04. Thiết kế bàn giao cho nhân viên

Nhóm Module. Gợi ý Lê Khang. Vai trò kiểm tra là BA. Phụ thuộc RD03.

Ghi ba lý do chuyển ca, điều kiện tạm dừng và nhận lại hội thoại. Có dữ liệu thử USS04.

[SAD trang 26–27](9BIZ-Local-SAD.vi.md#p26) — Công việc, hàng 20.

## MD05 / P1 / Giờ 48 / M05. Chốt quyền công cụ và cách học

Nhóm Module. Gợi ý Lam Nguyen. Vai trò kiểm tra là CSKH. Phụ thuộc KT01, RD03.

Có ca cho phép tra giá, ca cấm sửa giá và ngoại lệ một khách. Đối chiếu USS05 và phạm vi ghi nhớ.

**Bổ sung từ SAD** · Khi hai ưu đãi cùng áp dụng, dừng và bàn giao. Không tự cộng dồn. Kiểm bộ P tách biệt ở trang 46.

[SAD trang 24, 27](9BIZ-Local-SAD.vi.md#p24) — Công việc, hàng 21.

## MD06 / P1 / Giờ 48 / M06. Vẽ luồng chat nhóm theo ca

Nhóm Module. Gợi ý Vu Nguyen. Vai trò kiểm tra là CSKH. Phụ thuộc UX01.

Có mẫu hội thoại nội bộ, danh sách người có quyền và ca kiểm tra tin nội bộ không tới khách theo USS06.

[SAD trang 31](9BIZ-Local-SAD.vi.md#p31) — Công việc, hàng 22.

## MD07 / P1 / Giờ 48 / M07. Soạn ca dạy bot qua tin riêng

Nhóm Module. Gợi ý Lê Khang. Vai trò kiểm tra là BA. Phụ thuộc RD03.

Chuẩn bị bộ thử 29 và 30 sản phẩm, hết hạn và hoàn tác. Có nguồn, người sửa và bot nhận quy tắc theo USS07.

**Bổ sung từ SAD** · Bộ G và P độc lập. Ghi bot, Workspace, thời gian, revision, số tiền và bằng chứng vô hiệu nháp cũ.

[SAD trang 28](9BIZ-Local-SAD.vi.md#p28) — Công việc, hàng 23.

## MK01 / P0 / Giờ 24 / Chốt kế hoạch video trong 7 ngày

Nhóm Marketing Plan. Gợi ý Kim Vy Phùng Thị. Vai trò kiểm tra là Kinh doanh. Phụ thuộc không ghi trong bảng.

Mỗi kênh có đối tượng, tình huống, lịch, lời mời hành động và mã nguồn. Ghi cách đo 24 giờ và 72 giờ sau đăng.

[SAD trang 39](9BIZ-Local-SAD.vi.md#p39) — Công việc, hàng 24.

## MK02 / P1 / Giờ 60 / Dựng video mở Workspace

Nhóm Marketing Plan. Gợi ý Hieu Nguyen. Vai trò kiểm tra là Mobile. Phụ thuộc MK01, UX01.

Có bản nháp quay thao tác và đường dẫn thử. Nếu dùng mẫu giao diện, ghi rõ đây là mô phỏng.

[SAD trang 29](9BIZ-Local-SAD.vi.md#p29) — Công việc, hàng 25.

## MK03 / P1 / Giờ 60 / Quay tình huống bot báo giá

Nhóm Marketing Plan. Gợi ý Huy Bùi tuấn. Vai trò kiểm tra là Kinh doanh. Phụ thuộc MK01, RD03.

Có video nháp giải thích lúc bot trả lời và lúc cần người. Giá minh họa phải khớp dữ liệu GH-01.

**Bổ sung từ SAD** · Nếu mô phỏng thì gắn nhãn. Dùng bộ G riêng cho chính sách chung. Không lấy ngoại lệ A làm giá cho khách B.

[SAD trang 28](9BIZ-Local-SAD.vi.md#p28) — Công việc, hàng 26.

## MK04 / P1 / Giờ 60 / Quay câu trả lời về máy chủ

Nhóm Marketing Plan. Gợi ý Lê Khang. Vai trò kiểm tra là DevOps. Phụ thuộc MK01, DO01.

Có video nháp cho thấy khác biệt giữa đóng cửa sổ và tắt máy. Nêu điều kiện để đội ngũ truy cập từ xa.

[SAD trang 05](9BIZ-Local-SAD.vi.md#p05) — Công việc, hàng 27.

## MK05 / P0 / Giờ 60 / Thử lời mời đăng ký và đo nguồn

Nhóm Marketing Plan. Gợi ý Kim Vy Phùng Thị. Vai trò kiểm tra là Kinh doanh. Phụ thuộc MK01.

Có bản nháp với hai cách mở đầu. Một lượt gửi thử ghi đúng nguồn vào danh sách nội bộ và được gắn nhãn thử nghiệm.

[SAD trang 39](9BIZ-Local-SAD.vi.md#p39) — Công việc, hàng 28.

## PD01 / P0 / Giờ 48 / Viết Pitch Deck cho nhóm khách thử

Nhóm Pitch Deck. Gợi ý Quoc Le. Vai trò kiểm tra là Marketing. Phụ thuộc RD03, DH02.

Hoàn thiện câu chuyện 7 trang theo tab Nội dung. Nêu rõ phần đã có, phần sắp thử và đề nghị khách tham gia.

[SAD trang 35](9BIZ-Local-SAD.vi.md#p35) — Công việc, hàng 29.

## PD02 / P0 / Giờ 66 / Dựng slide và tập trình bày

Nhóm Pitch Deck. Gợi ý Vu Nguyen. Vai trò kiểm tra là Kinh doanh. Phụ thuộc PD01, UX01.

Gắn hình demo có chú thích, mở được PDF xuất ra và trình bày trong 3 phút. Không dùng số khách hoặc doanh thu chưa xác minh.

[SAD trang 39](9BIZ-Local-SAD.vi.md#p39) — Công việc, hàng 30.

## KH01 / P0 / Giờ 24 / Xác định nhóm khách thử đầu tiên

Nhóm Khách thử. Gợi ý Quoc Le. Vai trò kiểm tra là R&D bán hàng. Phụ thuộc không ghi trong bảng.

Lập tiêu chí chọn cửa hàng và đơn vị sự kiện. Chuẩn bị kịch bản hẹn thử và bước kế tiếp. Danh sách thật lưu ở CRM có phân quyền.

**Bổ sung từ SAD** · Chốt tên CRM và người nắm quyền. Chưa có nơi lưu an toàn thì chỉ dùng mẫu giả cho kịch bản. Không đưa danh sách thật lên bảng chung hoặc tự đổi tiêu chí gốc.

[SAD trang 35](9BIZ-Local-SAD.vi.md#p35) — Công việc, hàng 31.

## KH02 / P1 / Giờ 60 / Chuẩn bị buổi thử cùng khách

Nhóm Khách thử. Gợi ý Huy Bùi tuấn. Vai trò kiểm tra là Kinh doanh. Phụ thuộc KH01, PD01.

Có kịch bản 15 phút, cách ghi nhận điểm mắc và điều kiện dùng thử thành công. Thử nội bộ trước khi liên hệ.

[SAD trang 35](9BIZ-Local-SAD.vi.md#p35) — Công việc, hàng 32.

## DO02 / P0 / Giờ 60 / Đóng gói ứng dụng và kết nối Tunnel

Nhóm DevOps và QA. Gợi ý Ngọc Nam. Vai trò kiểm tra là Backend API. Phụ thuộc RD01, DO01, MD01, MD02, UX02.

Chạy bộ cài trên máy thử. Kết nối đúng cổng ứng dụng bằng Tunnel của Owner. Đóng giao diện vẫn giữ dịch vụ nền.

**Bổ sung từ SAD** · Chạy MSI đã ghi hash. Thử mất WebView2, tách người cài khỏi SID Owner và kiểm hostname trước lần đăng nhập Windows đầu tiên.

[SAD trang 10](9BIZ-Local-SAD.vi.md#p10) — Công việc, hàng 33.

## DO03 / P0 / Giờ 66 / Kiểm tra toàn luồng qua mạng 4G

Nhóm DevOps và QA. Gợi ý Vu Nguyen. Vai trò kiểm tra là CSKH. Phụ thuộc DO02.

Từ điện thoại ngoài mạng, nhận lời mời, đăng nhập và mở lead sau khi đóng Desktop. Lưu video cùng phiên bản chạy, che dữ liệu nhạy cảm.

**Bổ sung từ SAD** · QA03 và QA07 yêu cầu cùng build, tắt Wi-Fi, đọc mới L1, kiểm truy cập khi đóng Desktop, khi tắt hẳn máy và sau reboot.

[SAD trang 19, 40](9BIZ-Local-SAD.vi.md#p19) — Công việc, hàng 34.

## DO04 / P0 / Giờ 66 / Thử lời mời lặp và truy cập sai nhóm

Nhóm DevOps và QA. Gợi ý Lê Khang. Vai trò kiểm tra là Backend API. Phụ thuộc DO02.

Dùng lại link, thử hồ sơ nhóm khác, thu hồi phiên. Ghi kết quả từng ca và mã lỗi. Mọi truy cập sai quyền phải bị chặn.

**Bổ sung từ SAD** · QA04 và QA05 phải kiểm toàn bộ luồng thật. Chạy thêm QA06 sau thay đổi lưu trữ. Bắt buộc có kiểm dương tính về nội dung trong từng nhóm.

[SAD trang 20, 40](9BIZ-Local-SAD.vi.md#p20) — Công việc, hàng 35.

## DH03 / P0 / Giờ 72 / Chốt kết quả và phần việc ngày 7

Nhóm Điều phối. Gợi ý Lam Nguyen. Vai trò kiểm tra là Kinh doanh. Phụ thuộc DO03, DO04, MK05, PD02, KH01.

Đối chiếu demo thật và hồ sơ P0. Ghi đạt hoặc chưa đạt, người theo tiếp và giờ thử lại. Việc P1 còn mở chuyển sang danh sách ngày 7.

**Bổ sung từ SAD** · Chưa có bằng chứng cài thật cho DO03 và DO04 thì chưa qua mốc. Kết quả mô hình không điền thay.

[SAD trang 37–39](9BIZ-Local-SAD.vi.md#p37) — Công việc, hàng 36.

## Cách bàn giao

1. Trước giờ 6 ghi người trực, máy thử, mạng ngoài, lịch offline và hạn T0+72. Giờ sẵn có của bốn người làm video theo tỷ lệ 70/30 tính trên tuần, không chia đều từng ngày.
2. Ca từ bốn giờ có một lần cập nhật giữa ca. Nếu cần hỗ trợ, ghi đã thử gì, cần ai và trước giờ nào. Trễ cập nhật 30 phút trong ca thì người trực kiểm tra.
3. Trước DH03, kiểm 19 P0 khác. Chốt biên bản giờ 72, người kiểm xác nhận xong DH03 rồi mới kiểm lại 20 P0. Mỗi kết luận phải gắn bản chạy và link bằng chứng.
4. Trong tab Nội dung, MK02 dùng hieu_ws, MK03 huy_gia, MK04 khang_may, MK05 vy_thu. Đánh nhãn thử nghiệm, không đưa thông tin khách lên bảng chung. Khung đăng ngày 4–7 là đề xuất, chưa có lệnh đăng.
