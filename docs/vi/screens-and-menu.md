# Danh sách màn hình và cây menu 9BIZ.AI

> **Trạng thái (25/12/2026):** danh sách 67 màn đầu đã được duyệt. 17 màn thêm sau đó theo yêu cầu về người phụ trách trợ lý, quyền dữ liệu, ticket, CRM cơ bản, cách tổ chức dữ liệu, lịch, khởi đầu và nối điện thoại đang chờ duyệt. Ngày 26/12/2026 đã vẽ xong 84 màn, rồi thêm 11 màn về chatbox, form, link cho khách, luật tự động, quyền riêng tư, đánh giá, cùng 66 popup. Đây là đích thiết kế, không phải phần đã lập trình. Khi khác với `docs/sad/`, SAD là căn cứ.

**95 màn hình, 8 mục menu chính, ba đợt:** 63 màn đợt 1, 23 màn đợt 2, 9 màn đợt 3. Popup liệt kê riêng ở mục [Popup chức năng](#popup-chức-năng).

- Một "màn" là một trang, hoặc một tab hay khung chi tiết có nội dung riêng. Hộp xác nhận, thông báo nhỏ và trạng thái trống không tính.
- "Đợt" là thứ tự lập trình đề xuất, không phải giai đoạn trong README.
- Tên màn hình là tiếng Anh. Chữ trên giao diện lấy từ `apps/web/src/i18n/messages/`, tiếng Anh là bản gốc.
- Tìm cây thư mục mã nguồn thì đọc [9biz-source-tree.vi.md](../architecture/9biz-source-tree.vi.md).

## Cây menu 9Biz.ai

```
9BIZ.AI (95)
├── Before the app (4)
│   ├── Set up workspace
│   ├── Sign in
│   ├── Accept invitation
│   └── Service status
│
├── MAIN MENU
│   ├── Get started (1, chỉ hiện khi chưa xong các bước)
│   ├── Home (4)
│   │   ├── Today
│   │   ├── Ideas
│   │   ├── Search (top bar)
│   │   └── Notifications (top bar)
│   ├── Chat (3)
│   │   ├── New chat
│   │   ├── Conversation
│   │   └── Team room
│   ├── Inbox (6)
│   │   ├── Inbox
│   │   ├── Handover
│   │   ├── Website chat (khách thấy, trên website hoặc qua link)
│   │   ├── Rate the help (khách thấy)
│   │   ├── Open a ticket (khách thấy)
│   │   └── Ticket status (khách thấy)
│   ├── Customers (13)
│   │   ├── Contacts
│   │   │   └── Contact profile
│   │   ├── Companies
│   │   │   └── Company profile
│   │   ├── Pipeline
│   │   │   └── Deal details
│   │   ├── Tickets
│   │   │   └── Ticket details
│   │   ├── Orders
│   │   │   └── Order details
│   │   └── Outreach
│   │       ├── Sequence editor
│   │       └── Sequence results
│   ├── Work (15)
│   │   ├── Board
│   │   │   └── Task details
│   │   ├── Calendar
│   │   │   ├── Timeline
│   │   │   ├── Booking calendar
│   │   │   └── Booking page (khách mở, không cần đăng nhập)
│   │   ├── Approvals
│   │   ├── Missions
│   │   │   └── Mission details
│   │   ├── Schedules
│   │   │   └── Schedule details
│   │   ├── Rules
│   │   │   └── Rule editor
│   │   ├── Activity log
│   │   └── Data log
│   ├── Agents (11)
│   │   ├── Team
│   │   │   ├── Agent overview
│   │   │   ├── Agent skills
│   │   │   ├── Agent profile and rules
│   │   │   ├── Agent data access
│   │   │   ├── Teach agent
│   │   │   └── Create agent
│   │   ├── Skills
│   │   │   └── Skill details
│   │   └── Agent Store
│   │       └── Store listing
│   ├── Knowledge (5)
│   │   ├── Documents
│   │   │   └── Document viewer
│   │   ├── Products and services
│   │   ├── Media
│   │   └── Knowledge map
│   └── Analytics (4)
│       ├── Results
│       ├── Agent quality
│       ├── AI usage
│       └── Customer feedback
│
└── BOTTOM OF MENU
    ├── Mobile app (1)
    ├── Settings (22)
    │   ├── General
    │   ├── Account
    │   ├── Members and roles
    │   ├── Departments
    │   │   └── Department details
    │   ├── Channels
    │   │   ├── Connect a channel
    │   │   └── Channel details
    │   ├── Chatbox and forms
    │   │   ├── Chatbox editor
    │   │   └── Form editor
    │   ├── Permissions and security
    │   ├── AI models
    │   ├── Apps and MCP
    │   ├── Data model
    │   │   └── Object settings
    │   │       └── Edit field
    │   ├── Import and duplicates
    │   ├── Privacy
    │   ├── Remote access
    │   ├── Backup
    │   └── System and updates
    └── Account menu (6)
        ├── Plans
        │   └── Checkout
        ├── Learn
        │   └── Lesson
        ├── Refer and earn
        └── Help and reports
```

## Chức năng từng màn

### A. Before the app

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| A1 | Set up workspace | Chủ doanh nghiệp mở link sau khi cài. Nhập tên doanh nghiệp, email, mật khẩu, múi giờ. Có thể nối AI và kênh ngay hoặc bỏ qua. | 1 |
| A2 | Sign in | Đăng nhập bằng email và mật khẩu, trợ giúp khi quên mật khẩu. | 1 |
| A3 | Accept invitation | Nhân viên xem lời mời, vai trò, thời hạn, rồi tạo tài khoản. Phải dùng tốt trên điện thoại. | 1 |
| A4 | Service status | Báo máy chủ đang khởi động, mất kết nối hoặc lỗi, kèm nút thử lại và cách khôi phục. | 1 |

### B. Home

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| B1 | Today | Xem việc cần mình quyết, khách đang chờ, trợ lý đang làm gì và kết quả hôm nay. Người mới thấy các bước bắt đầu tại đây. | 1 |
| B2 | Ideas | Chọn mẫu việc có sẵn để giao cho trợ lý. | 3 |
| B3 | Search | Tìm khách, đơn, hội thoại, tài liệu, hoặc nhảy tới màn khác bằng bàn phím. | 2 |
| B4 | Notifications | Danh sách việc mới. Lọc phần chưa đọc, mở thẳng nơi cần xử lý. | 1 |
| B5 | Get started | Trang mở mặc định sau đăng nhập khi chưa xong 6 bước: tạo doanh nghiệp, nối AI, nối kênh, dạy tài liệu, tạo trợ lý, thử rồi bật. Có tiến độ, thời gian còn lại, nút bỏ qua tạm. Xong hết thì tự rời menu. | 1 |

### C. Chat và D. Inbox

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| C1 | New chat | Chọn trợ lý, giao việc bằng chữ, giọng nói hoặc file. Xem lại các cuộc chat cũ. | 1 |
| C2 | Conversation | Làm việc với trợ lý, xem các bước và file tạo ra, duyệt ngay trong chat, chia đôi màn hình. Sau mỗi câu trả lời, trợ lý đưa 2 đến 3 bước tiếp theo để chọn, bước nào cần duyệt thì ghi rõ. | 1 |
| C3 | Team room | Nhân sự và trợ lý bàn một ca trong nội bộ. Luôn ghi rõ “Internal”, không gửi được cho khách từ đây. | 1 |
| D1 | Inbox | Hội thoại đa kênh: gom tin khách từ mọi kênh và mọi tài khoản. Lọc theo kênh, phòng ban, người phụ trách, chưa trả lời. Trả lời qua đúng kênh khách nhắn, giao cho người, phòng ban hoặc trợ lý, ghi chú nội bộ, xem hồ sơ khách ở cột bên. | 1 |
| D2 | Handover | Xem vì sao trợ lý cần người, tóm tắt ca và gợi ý trả lời. Nhận ca, trả lại trợ lý hoặc đóng ca. | 1 |
| D3 | Website chat | Chatbox khách thấy, nhúng trên website bất kỳ hoặc mở bằng link. Trợ lý chào và hỏi trước, có câu gợi ý chạm là hỏi. Hết số tin miễn phí thì xác thực email, hành vi lạ thì hiện CAPTCHA. | 1 |
| D4 | Rate the help | Khách chấm 1 đến 5 sau khi được hỗ trợ, nói thêm lý do, hoặc báo là chưa xong. | 2 |
| D5 | Open a ticket | Khách tự báo sự cố qua link: loại, mã đơn, mô tả, ảnh, xác thực email. | 2 |
| D6 | Ticket status | Khách theo dõi ticket của mình, nhắn thêm, xác nhận đã xong hoặc xin gặp người. | 2 |

### E. Customers

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| E1 | Contacts | Tìm, lọc, thêm, nhập danh sách khách và giao người phụ trách. | 1 |
| E2 | Contact profile | Thông tin, hội thoại, đơn hàng, ghi chú, sở thích và việc tiếp theo của một khách. | 1 |
| E3 | Pipeline | Kéo cơ hội qua các bước bán hàng, xem giá trị, sửa tên các bước. | 1 |
| E4 | Orders | Danh sách đơn, lọc theo trạng thái, tạo đơn. | 1 |
| E5 | Order details | Sản phẩm, thanh toán, giao hàng, lịch sử và hoàn tiền của một đơn. | 1 |
| E6 | Outreach | Danh sách chuỗi tin chăm sóc, bật, dừng và xem trạng thái. | 2 |
| E7 | Sequence editor | Chọn người nhận và kênh, soạn từng tin, thử, xem lại rồi mới gửi. | 2 |
| E8 | Sequence results | Ai đã nhận, trả lời, mua hàng, từ chối hoặc gửi lỗi. | 2 |
| E9 | Companies | Danh sách công ty khách: loại hình, số người liên hệ, người phụ trách, đã mua, cơ hội và ticket đang mở. | 1 |
| E10 | Company profile | Mọi người liên hệ, cơ hội, đơn, ticket, lịch sử, hồ sơ và việc tiếp theo của một công ty. | 1 |
| E11 | Deal details | Bước bán hàng, báo giá theo phiên bản, khả năng thắng, ngày dự kiến, hoạt động. Đóng cơ hội thua phải chọn lý do. | 1 |
| E12 | Tickets | Phàn nàn của khách từ mọi kênh. Mỗi ticket có mã, loại, mức ưu tiên, người phụ trách, trạng thái và hạn trả lời. | 1 |
| E13 | Ticket details | Vấn đề, đơn và hội thoại liên quan, nguyên nhân, cách giải quyết, diễn biến, hạn xử lý. Đóng ticket thì hỏi khách có hài lòng không. | 1 |

### F. Work

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| F1 | Board | Bảng việc chung của người và trợ lý. Kéo thả, lọc theo người, trợ lý, hạn. | 1 |
| F2 | Task details | Mục tiêu, tiến độ, kết quả, vướng mắc, bình luận, việc con và việc phải xong trước. Duyệt hoặc trả lại. | 1 |
| F3 | Approvals | Một nơi để duyệt giảm giá, hoàn tiền, đăng bài, mua hàng. Trợ lý hỏi người phụ trách trước, vượt hạn mức mới lên cấp trên. Duyệt, sửa hoặc từ chối, xem lịch sử. | 1 |
| F4 | Missions | Đặt mục tiêu kinh doanh và theo dõi các chiến dịch đang chạy. | 2 |
| F5 | Mission details | Nhóm khách, kế hoạch, trợ lý tham gia, chi phí và doanh thu của một chiến dịch. | 2 |
| F6 | Schedules | Danh sách việc tự chạy theo giờ hoặc theo sự kiện, tạm dừng hoặc chạy ngay. | 2 |
| F7 | Schedule details | Tạo, sửa lịch, chọn trợ lý, xem các lần chạy và lỗi. | 2 |
| F8 | Activity log | Tra trợ lý đã làm gì, dùng thông tin nào, ai duyệt và lỗi ở đâu. | 1 |
| F9 | Data log | Ai đọc, truy vấn, thay đổi dữ liệu nào, giá trị cũ và mới, vì việc gì. Ghi cả lần bị chặn. Hoàn tác được thay đổi. Không tắt được. | 1 |
| F10 | Calendar | Một tuần trên một màn: lịch hẹn, việc trợ lý đang chạy và giờ dự kiến xong, việc của người, lịch khách đặt, hạn chót. Xác nhận lịch khách đặt ngay tại đây. | 1 |
| F11 | Timeline | Mỗi việc một thanh: bắt đầu lúc nào, xong bao nhiêu phần trăm, dự kiến xong khi nào so với hạn. Báo việc trễ, tắc hoặc có nguy cơ trễ. | 1 |
| F12 | Booking calendar | Tạo nhiều lịch cho khách đặt, mỗi dịch vụ một lịch: thời lượng, số người, giờ mở, người tiếp, thời gian nghỉ giữa hai lịch, nhắc hẹn, trợ lý nào được đặt giúp khách. | 1 |
| F13 | Booking page | Trang khách tự chọn ngày, giờ và để lại liên hệ. Dùng tốt trên điện thoại. | 1 |
| F14 | Rules | Danh sách luật “khi A thì làm B”, số lần chạy, bật và tắt. Luật không vượt qua phê duyệt. | 2 |
| F15 | Rule editor | Chọn sự kiện, điều kiện, các bước, thời gian chờ. Thử với dữ liệu 30 ngày qua, giới hạn số lần chạy mỗi ngày. | 2 |

### G. Agents

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| G1 | Team | Danh sách trợ lý theo phòng ban, vai trò, trạng thái. Dừng một hoặc tất cả trợ lý. | 1 |
| G2 | Agent overview | Việc đang làm, việc chờ người, kết quả và chi phí của một trợ lý. | 1 |
| G3 | Agent skills | Bật, tắt kỹ năng và công cụ của trợ lý. | 2 |
| G4 | Agent profile and rules | Tên, vai trò, giọng nói, giới hạn, kênh phụ trách. Bắt buộc có người phụ trách (Reports to) và người thay thế. | 1 |
| G5 | Teach agent | Dạy bằng ví dụ, thử câu trả lời, công bố hoặc quay lại bản cũ. Xem và xóa điều trợ lý đã nhớ. | 1 |
| G6 | Create agent | Tạo từ mẫu hoặc từ đầu, chạy thử trước khi bật. Chưa chọn người phụ trách thì không bật được. | 1 |
| G7 | Skills | Thư viện kỹ năng dùng chung của doanh nghiệp. | 2 |
| G8 | Skill details | Xem, tạo, sửa, thử một kỹ năng và chọn trợ lý được dùng. | 2 |
| G9 | Agent Store | Tìm và so sánh trợ lý làm sẵn theo ngành, giá, đánh giá. | 3 |
| G10 | Store listing | Trợ lý làm được gì, giá bao nhiêu, cần quyền nào. Cài đặt sau khi đồng ý. | 3 |
| G11 | Agent data access | Quyền đọc, truy vấn, ghi của trợ lý theo từng đối tượng dữ liệu: được phép, chỉ khách phụ trách, phải hỏi, không bao giờ. Kiểm tra thử một quyền. | 1 |

### H. Knowledge và I. Analytics

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| H1 | Documents | Tải lên, phân nhóm, chọn trợ lý được đọc, báo tài liệu cũ hoặc lỗi. | 1 |
| H2 | Document viewer | Đọc, sửa, xem phiên bản và nơi tài liệu được dùng. | 1 |
| H3 | Products and services | Danh mục sản phẩm, giá, tồn kho, ảnh. Nhập từ file. | 1 |
| H4 | Media | Ảnh doanh nghiệp, ảnh AI tạo và mẫu ảnh. | 2 |
| H5 | Knowledge map | Xem tài liệu, sản phẩm và khách liên hệ với nhau ra sao. | 3 |
| I1 | Results | Khách mới, đơn, doanh thu theo kênh, lý do mất cơ hội và khách phàn nàn điều gì. | 1 |
| I2 | Agent quality | Tốc độ trả lời, tỷ lệ phải chuyển người, đánh giá của khách. | 2 |
| I3 | AI usage | Lượng dùng và chi phí AI theo trợ lý, theo ngày. | 2 |
| I4 | Customer feedback | Điểm trung bình, từng nhận xét, trợ lý hay người đã giúp. Chọn lúc nào thì hỏi khách. Điểm 1 hoặc 2 tự tạo ticket. | 2 |

### J. Settings

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| J1 | General | Thông tin doanh nghiệp, ngôn ngữ, múi giờ, tiền tệ, sáng tối, loại thông báo muốn nhận. | 1 |
| J2 | Account | Hồ sơ cá nhân, mật khẩu, đăng nhập 2 bước, các thiết bị đang đăng nhập. | 1 |
| J3 | Members and roles | Mời người, chọn vai trò và phòng ban, chọn trợ lý được làm việc cùng, thu hồi lời mời, khóa thành viên. | 1 |
| J4 | Channels | Các kênh đã nối, trạng thái, cảnh báo mất kết nối. | 1 |
| J5 | Connect a channel | Nối kênh mới từng bước, kiểm tra trước khi bật. | 1 |
| J6 | Channel details | Trợ lý phụ trách, giờ trả lời, ai được nhắn, đăng nhập lại hoặc ngắt kênh. | 1 |
| J7 | Permissions and security | Bảng quyền theo vai trò và phòng ban cho cả người và trợ lý: xem, sửa, gửi, duyệt. Việc nào phải duyệt, quyền đã cấp sẵn, khóa bí mật. Bắt buộc đăng nhập 2 bước. Trợ lý chỉ trả lời trong quyền của người hỏi. | 1 |
| J8 | AI models | Nối tài khoản AI, chọn model mặc định, dự phòng và mức chi tối đa. | 1 |
| J9 | Apps and MCP | Nối lịch, email, bảng tính và công cụ ngoài. | 2 |
| J10 | Remote access | Tên miền, đường truy cập từ xa, kiểm tra kết nối và ghép điện thoại. | 1 |
| J11 | Backup | Sao lưu, kiểm tra bản sao và khôi phục. | 1 |
| J12 | System and updates | Tình trạng máy chủ, hàng đợi tin, cập nhật phiên bản, nhật ký lỗi. | 1 |
| J13 | Departments | Danh sách phòng ban, trưởng phòng, số người và số trợ lý. Tạo, đổi tên, đóng phòng ban. | 1 |
| J14 | Department details | Người và trợ lý trong phòng, kênh phụ trách, dữ liệu được xem, ai duyệt và ai nhận ca khi trợ lý cần người. | 1 |
| J15 | Data model | Mọi đối tượng dữ liệu, có sẵn hoặc tự thêm: số trường, số bản ghi, liên kết với nhau, số trợ lý được dùng. | 1 |
| J16 | Object settings | Trường, liên kết, khung xem đã lưu và thời hạn của một đối tượng. Tắt mà không mất dữ liệu. | 1 |
| J17 | Edit field | Loại trường, lựa chọn, bắt buộc, không trùng, ai được xem và sửa, trợ lý nào được đọc, truy vấn, ghi. | 1 |
| J18 | Import and duplicates | Nhập khách từ file, ghép cột, gộp hồ sơ trùng, hoàn tác lần nhập. | 1 |
| J19 | Mobile app | Nối app điện thoại bằng mã quét dùng một lần, danh sách máy đã nối, đăng xuất từ xa, chọn việc báo về điện thoại, khóa bằng khuôn mặt hoặc vân tay. | 1 |
| J20 | Privacy | Khách nào đồng ý nhận tin, yêu cầu xin bản sao hoặc xóa dữ liệu kèm hạn trả lời, thời gian lưu từng loại dữ liệu. | 1 |
| J21 | Chatbox and forms | Mọi chatbox và form, trợ lý phụ trách từng cái, và các link gửi khách: chat, báo sự cố, đánh giá, đặt lịch. | 1 |
| J22 | Chatbox editor | Chọn trợ lý, lời chào, câu gợi ý và việc xảy ra khi chạm, giao diện, website được phép nhúng, số tin miễn phí, CAPTCHA, trần chi phí AI mỗi tháng. Xem trước ngay bên cạnh. | 1 |
| J23 | Form editor | Chọn câu hỏi, ghi vào trường nào, tạo liên hệ, cơ hội hoặc ticket, giao cho ai, xin phép gửi tin. | 2 |

### K. Account menu

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| K1 | Plans | So sánh gói, xem gói đang dùng, nhập mã kích hoạt. | 3 |
| K2 | Checkout | Thanh toán và nhận hóa đơn. | 3 |
| K3 | Learn | Lộ trình học và danh sách bài. | 3 |
| K4 | Lesson | Xem bài học và thực hành ngay trong app. | 3 |
| K5 | Refer and earn | Link giới thiệu, người đã mời, phần thưởng. | 3 |
| K6 | Help and reports | Tìm hướng dẫn, gửi báo lỗi, xem lỗi đã gửi. | 2 |

## Popup chức năng

66 popup. Mã gồm mã màn mở popup và số thứ tự, ví dụ E5.1 mở từ E5. “Mọi màn” là popup dùng chung. Popup rủi ro cao luôn nói rõ hậu quả trước khi bấm. Trên điện thoại, popup trượt lên từ đáy màn hình.

| Mã | Popup | Chức năng |
| --- | --- | --- |
| A2.1 | Forgot password | Gửi link đặt lại mật khẩu. |
| D1.1 | Assign to someone | Giao hội thoại cho người, trợ lý hoặc phòng ban. |
| D1.2 | Write first | Nhắn trước cho khách, chọn kênh, gửi ngay hoặc hẹn giờ. |
| E1.1 | Add contact | Thêm khách, báo khi email đã có. |
| E1.2 | Add your own field | Tự thêm trường, chọn loại và quyền của trợ lý. |
| E2.1 | Log activity | Ghi cuộc gọi, buổi gặp, email, ghi chú và việc tiếp theo. |
| E2.2 | What agents remember | Sửa hoặc xóa điều trợ lý nhớ về khách. |
| E2.3 | Delete a customer | Xóa vĩnh viễn, nói rõ mất gì và giữ gì, phải gõ DELETE. |
| E3.1 | Add deal | Thêm cơ hội, trợ lý nhắc khi im lặng. |
| E3.2 | Edit stages | Đổi tên, thứ tự, thêm và xóa bước bán hàng. |
| E4.1 | Create order | Tạo đơn, báo hết hàng. |
| E5.1 | Refund | Chọn món, số tiền, lý do, hoàn về thẻ hay tín dụng mua hàng. |
| E7.1 | Ask for approval | Chọn người duyệt, ghi chú, nói rõ khi không ai trả lời. |
| E7.2 | Edit a message | Sửa tiêu đề, nội dung, giờ gửi, gửi thử. |
| E7.3 | Choose who gets it | Đặt điều kiện chọn người nhận, loại người chưa đồng ý. |
| E9.1 | Add company | Thêm công ty, gợi ý thông tin từ website. |
| E11.1 | Close a deal as lost | Chọn lý do thua để báo cáo. |
| E11.2 | Edit quote | Sửa sản phẩm, giảm giá, hạn báo giá. |
| E11.3 | Quote preview | Xem báo giá như khách thấy, gửi hoặc tải. |
| E11.4 | Close a deal as won | Tạo đơn, giao việc giao hàng khi thắng. |
| E12.1 | Create ticket | Ghi phàn nàn, mức ưu tiên, người và hạn xử lý. |
| E13.1 | Close ticket | Chọn cách giải quyết, nguyên nhân, hỏi khách hài lòng. |
| F1.1 | Add task | Thêm việc, người làm, hạn, người kiểm tra. |
| F2.1 | Set the order of work | Việc nào phải xong trước, báo lệch hạn. |
| F3.1 | Decline a request | Nói lý do, trợ lý từ chối khách một cách lịch sự. |
| F3.2 | Change before approving | Sửa mức giảm hoặc số tiền rồi duyệt, thấy ngay lợi nhuận còn lại. |
| F4.1 | New mission | Viết mục tiêu, hạn và ngân sách AI, trợ lý lập kế hoạch. |
| F5.1 | Pause a mission or task | Tạm dừng chiến dịch hoặc việc, giữ hay gửi tin đã hẹn. |
| F7.1 | Delete a schedule | Báo việc nào bị ảnh hưởng, gợi ý chỉ tạm dừng. |
| F8.1 | Export | Chọn loại file, khoảng ngày, bỏ thông tin liên hệ. |
| F10.1 | Add appointment | Đặt lịch, báo trùng giờ, mời khách. |
| F10.2 | Appointment details | Xem lịch hẹn, ghi kết quả, dời, xóa. |
| G1.1 | Pause all agents | Dừng mọi trợ lý, chọn khách nhận tin gì trong lúc đó. |
| G2.1 | Pause one agent | Dừng một trợ lý, chọn ai nhận thay và đến khi nào. |
| G5.1 | Publish what an agent learned | Xem thay đổi và kết quả thử trước khi công bố. |
| G5.2 | Compare versions | So câu trả lời của hai phiên bản. |
| G5.3 | Correct or add an example | Sửa câu trả lời và nói lý do để trợ lý học. |
| G8.1 | Edit a step | Sửa một bước của kỹ năng và cách xử lý khi lỗi. |
| H1.1 | Add documents | Tải file, xử lý file trùng, chọn ai được đọc. |
| H2.1 | Who may use a document | Chọn người và trợ lý được dùng tài liệu. |
| H3.1 | Add product | Ảnh, mã, giá, giá nhập ẩn với trợ lý, tồn kho. |
| I3.1 | Change an AI limit | Đặt trần và việc xảy ra khi chạm trần. |
| J2.1 | Turn on two-step sign-in | Quét mã, nhập 6 số, nhận mã khẩn cấp. |
| J3.1 | Edit a member | Đổi vai trò, phòng ban, người thay thế. |
| J3.2 | Remove a member | Chuyển trợ lý, khách và phê duyệt cho người khác trước. |
| J6.1 | Disconnect a channel | Báo hậu quả, gợi ý đăng nhập lại trước khi ngắt. |
| J6.2 | Sign in to a channel again | Quét mã để đăng nhập lại kênh. |
| J7.1 | Add approval rule | Việc gì, từ mức nào, ai duyệt, nếu không ai trả lời. |
| J7.2 | Secret keys | Xem khóa đang dùng ở đâu, thay hoặc xóa. |
| J8.1 | Connect an AI account | Nhập khóa, trần chi phí, thử trước khi nối. |
| J9.1 | Choose what an app may do | Bật từng công cụ, đọc, ghi hay rủi ro. |
| J9.2 | Connect an app | Chọn mức truy cập trước khi đăng nhập ứng dụng. |
| J11.1 | Restore a backup | Nói rõ mất bao nhiêu hội thoại và đơn, cần mật khẩu. |
| J11.2 | Recovery key | Sao chép hoặc in khóa, xác nhận đã cất. |
| J12.1 | Update the server | Các bước cập nhật, đề xuất làm lúc 03:00. |
| J13.1 | Create department | Tạo phòng ban, trưởng phòng, thành viên. |
| J17.1 | Turn off a field, object or booking page | Tắt mà giữ dữ liệu. |
| J18.1 | Merge duplicates | So hai hồ sơ, chọn thông tin giữ lại, hoàn tác 30 ngày. |
| J19.1 | Sign out a phone | Đăng xuất máy bị mất từ xa. |
| J19.2 | Type a code instead | Mã 6 số cho điện thoại không quét được. |
| J20.1 | Answer a privacy request | Kiểm tra danh tính, gửi bản sao hoặc xóa. |
| J22.1 | Add a chatbox or form to a website | Chép mã nhúng, chọn website được phép, kiểm tra đã gắn. |
| J22.2 | Send a link to customers | Chép link, mã quét, gửi qua WhatsApp, email, Zalo. |
| Mọi màn | Leave without saving | Lưu, không lưu hoặc ở lại. |
| Mọi màn | Short message after an action | Báo đã xong, kèm nút hoàn tác. |
| Mọi màn | Switch business | Chuyển giữa các doanh nghiệp. |

## Ba quy tắc xuyên suốt

**Trợ lý luôn có người phụ trách**

1. Mỗi trợ lý có đúng một người phụ trách và một người thay thế.
2. Việc ngoài giới hạn của trợ lý thì hỏi người phụ trách trước. Vượt hạn mức của người đó thì chuyển lên quản lý hoặc chủ doanh nghiệp.
3. Người phụ trách không trả lời trong 10 phút thì hỏi người thay thế. Con số này chỉnh được.
4. Người phụ trách nghỉ hoặc bị khóa thì trợ lý chuyển sang người thay thế và dừng việc cần duyệt.

**Quyền dữ liệu của trợ lý**

1. Tách ba quyền: đọc (mở một bản ghi), truy vấn (tìm hoặc đếm nhiều bản ghi), ghi (tạo hoặc sửa).
2. Trợ lý không bao giờ có quyền cao hơn người phụ trách.
3. Đối tượng và trường mới mặc định đóng với mọi trợ lý.
4. Mọi lần đọc, truy vấn, ghi và lần bị chặn đều vào Data log.

**CRM cơ bản**

| Phần | Màn |
| --- | --- |
| Khách và công ty | E1, E2, E9, E10 |
| Cơ hội và báo giá | E3, E11 |
| Đơn hàng, sản phẩm | E4, E5, H3 |
| Phàn nàn của khách | E12, E13 |
| Hoạt động, lịch hẹn, việc | E2, F1, F2, F10, F11 |
| Khách tự đặt lịch | F12, F13 |
| Hội thoại đa kênh | D1, D2 |
| Trường tự thêm, nhập file, gộp trùng | J15 đến J18 |
| Báo cáo | I1 |

**Get started**

1. Chưa xong 6 bước thì sau đăng nhập luôn mở trang này, mục Get started nằm đầu menu kèm số bước đã xong.
2. Bỏ qua tạm được, nhưng mục trong menu vẫn còn cho tới khi xong.
3. Áp dụng cho chủ doanh nghiệp. Nhân viên được mời vào thẳng Today, vì họ không có quyền làm các bước này.

**Tự thêm trường dữ liệu**

1. Bộ CRM có sẵn dùng được ngay, không phải cấu hình trước.
2. Người dùng thêm trường ngay tại hồ sơ khách, công ty, cơ hội, ticket (nút “Add field”), hoặc trong Data model.
3. Tự tạo đối tượng mới là phần nâng cao, để cuối màn Data model.

## Khớp với tài liệu của đội kỹ thuật

SAD đã đặc tả 17 màn, mã U01 đến U17. Tất cả đã nằm trong đợt 1. 17 màn mới (B5, E9 đến E13, F9 đến F13, G11, J15 đến J19) chưa có trong đặc tả:

| Màn trong đặc tả | Màn ở đây |
| --- | --- |
| U01 Khởi tạo nhóm | A1 |
| U02 Máy chủ và Tunnel | J10, J12 |
| U03 Thành viên, U09 Khóa và phiên | J3 |
| U04 Xem lời mời, U05 Tạo tài khoản | A3 |
| U06 Đăng nhập | A2 |
| U07 Lead của tôi, U08 Chi tiết lead | E1, E2 |
| U10 Sao lưu | J11 |
| U11 Tạo Agent | G6 |
| U12 Kết nối | J5, J6 |
| U13 Hội thoại khách | D1 |
| U14 Nhận ca | D2 |
| U15 Nhóm nội bộ | C3 |
| U16 Dạy riêng | G5 |
| U17 Dấu vết | F8 |

Nguồn: [đặc tả giao diện, mục 29 đến 31](../sad/9BIZ-Local-SAD.vi.md) và [tài liệu RD, mục 3.4](../rd/9BIZ-RD.vi.md).

## Học gì từ bốn sản phẩm tham khảo

| Sản phẩm | Đưa vào 9Biz.ai | Để lại |
| --- | --- | --- |
| [OpenClaw](https://github.com/openclaw/openclaw/tree/main/docs/web) | Search, Activity log, quyền đã cấp sẵn kèm lịch sử duyệt, mẫu trợ lý, khung bên trong Chat | Terminal, worktrees, debug, labs, cloud workers: chỉ dành cho lập trình viên |
| [Orca](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/bots/index.mdx) | Nhóm “Needs you” đặt đầu Today và Agent overview, một hộp Notifications chung, trả lời ngay tại thẻ | Quản lý nhánh mã, source control, chạy lệnh |
| [Grok Bot](https://grok.com/news/designing-grok-bot) | Trợ lý là trung tâm, trạng thái hiện ngay trên avatar, thẻ duyệt nằm trong chat | Màn điều khiển máy tính của trợ lý |
| [Twenty CRM](https://docs.twenty.com/user-guide/data-model/overview) | Đối tượng có sẵn và tự thêm, trường có kiểu, liên kết hai chiều, tắt thay vì xóa, [quyền tới từng trường và gán được cho trợ lý](https://docs.twenty.com/user-guide/permissions-access/capabilities/permissions) | Trường JSON, mảng, chỉ mục và bảng nối: tự xử lý ngầm, không bắt chủ doanh nghiệp hiểu |

## Chưa nằm trong 95 màn

App điện thoại riêng, đăng bài mạng xã hội và trang bán hàng. README xếp cả ba vào giai đoạn 3. Bản web vẫn phải dùng được trên điện thoại.

## Còn phải chốt

- **A1 Set up workspace.** RD đề xuất thiết lập trên web, SAD hiện yêu cầu IPC tại máy. Chưa lập trình màn này trước khi PO quyết định và SAD được cập nhật.
- **J13, J14 Departments.** SAD hiện chỉ có 5 vai trò cố định, chưa có phòng ban. Cần bổ sung vào SAD, cơ sở dữ liệu và kiểm tra quyền ở máy chủ trước khi lập trình. Doanh nghiệp một người thì ẩn phần này cho tới khi mời người thứ hai.
- **E12, E13 Tickets.** SAD chưa có ticket, chỉ có “Ca” khi khách cần người. Đề xuất: Ca là một lần chuyển người trong hội thoại, ticket là phàn nàn theo dõi tới khi xong. Một ticket có thể gắn nhiều ca.
- **G11, F9 quyền và vết dữ liệu.** Phải kiểm tra quyền ở máy chủ, không chỉ ẩn trên giao diện. Vết đọc và truy vấn sẽ lớn, cần chốt thời gian lưu, đề xuất 12 tháng.
- **J15 đến J17 Data model.** Cần chốt cách lưu trường tự thêm trước khi tạo bảng khách hàng, vì sửa sau rất tốn. Nên khóa kiểu trường khi đã có dữ liệu.
- **F12, F13 đặt lịch.** Đây là trang công khai đầu tiên của máy chủ khách: cần chống spam, giới hạn số lần đặt và chống trùng giờ. Khách chỉ mở được khi máy chủ có đường truy cập từ xa (J10). Doanh nghiệp không nhận lịch thì ẩn cả hai.
- **F11 giờ dự kiến xong.** Lấy từ thời gian của các việc tương tự. Chưa đủ dữ liệu thì chỉ hiện hạn chót, không đoán.
- **D3, J22 chatbox công khai.** Số tin miễn phí (đề xuất 5), CAPTCHA và trần chi phí phải kiểm tra ở máy chủ. Khóa trong mã nhúng ai cũng đọc được, nên chỉ dùng để nhận diện chatbox, không cấp quyền. Website được phép nhúng cũng kiểm tra ở máy chủ, nhưng không thay được giới hạn tin.
- **D5, D6 ticket công khai.** Khách chỉ xem được ticket sau khi xác thực email. Không để mã ticket đoán được trong link.
- **J20 Privacy.** Thời gian lưu và hạn trả lời trong bản thiết kế là ví dụ, cần hỏi luật sư theo từng thị trường.
- **K1, K2, K5, G9, G10.** Giá gói, phần thưởng giới thiệu và giá trợ lý trong bản thiết kế chỉ là số ví dụ, chưa được quyết.
- **J19 Mobile app.** README xếp app điện thoại vào giai đoạn 3, SAD để app native lại sau. Trong lúc chờ, mã quét mở bản web trên điện thoại và thêm vào màn hình chính.
- **J5 Connect a channel.** SAD và RD còn khác nhau về Zalo. Thứ tự các kênh đầu tiên cũng chưa chốt.
- **E7 Sequence editor.** Mỗi kênh có giới hạn gửi tin riêng. Màn này phải báo giới hạn trước khi gửi.
- **K2 Checkout.** Chưa chọn cổng thanh toán.

## Cách sửa tài liệu này

Giữ nguyên mã màn (A1, B2) khi đổi tên, để thiết kế, ticket và test cùng trỏ về một chỗ. Thêm hoặc bỏ màn thì sửa cả cây menu, bảng chức năng và các con số ở đầu trang.
