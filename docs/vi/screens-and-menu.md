# Danh sách màn hình và cây menu 9BIZ.AI

> **Trạng thái: đề xuất, chưa duyệt (25/12/2026).** Đây là đích thiết kế, không phải phần đã lập trình. Khi khác với `docs/sad/`, SAD là căn cứ.

**67 màn hình, 8 mục menu chính, ba đợt:** 39 màn đợt 1, 19 màn đợt 2, 9 màn đợt 3.

- Một "màn" là một trang, hoặc một tab hay khung chi tiết có nội dung riêng. Hộp xác nhận, thông báo nhỏ và trạng thái trống không tính.
- "Đợt" là thứ tự lập trình đề xuất, không phải giai đoạn trong README.
- Tên màn hình là tiếng Anh. Chữ trên giao diện lấy từ `apps/web/src/i18n/messages/`, tiếng Anh là bản gốc.
- Tìm cây thư mục mã nguồn thì đọc [9biz-source-tree.vi.md](../architecture/9biz-source-tree.vi.md).

## Cây menu 9Biz.ai

```
9BIZ.AI (67)
├── Before the app (4)
│   ├── Set up workspace
│   ├── Sign in
│   ├── Accept invitation
│   └── Service status
│
├── MAIN MENU
│   ├── Home (4)
│   │   ├── Today
│   │   ├── Ideas
│   │   ├── Search (top bar)
│   │   └── Notifications (top bar)
│   ├── Chat (3)
│   │   ├── New chat
│   │   ├── Conversation
│   │   └── Team room
│   ├── Inbox (2)
│   │   ├── Inbox
│   │   └── Handover
│   ├── Customers (8)
│   │   ├── Contacts
│   │   │   └── Contact profile
│   │   ├── Pipeline
│   │   ├── Orders
│   │   │   └── Order details
│   │   └── Outreach
│   │       ├── Sequence editor
│   │       └── Sequence results
│   ├── Work (8)
│   │   ├── Board
│   │   │   └── Task details
│   │   ├── Approvals
│   │   ├── Missions
│   │   │   └── Mission details
│   │   ├── Schedules
│   │   │   └── Schedule details
│   │   └── Activity log
│   ├── Agents (10)
│   │   ├── Team
│   │   │   ├── Agent overview
│   │   │   ├── Agent skills
│   │   │   ├── Agent profile and rules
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
│   └── Analytics (3)
│       ├── Results
│       ├── Agent quality
│       └── AI usage
│
└── BOTTOM OF MENU
    ├── Settings (14)
    │   ├── General
    │   ├── Account
    │   ├── Members and roles
    │   ├── Departments
    │   │   └── Department details
    │   ├── Channels
    │   │   ├── Connect a channel
    │   │   └── Channel details
    │   ├── Permissions and security
    │   ├── AI models
    │   ├── Apps and MCP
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

### C. Chat và D. Inbox

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| C1 | New chat | Chọn trợ lý, giao việc bằng chữ, giọng nói hoặc file. Xem lại các cuộc chat cũ. | 1 |
| C2 | Conversation | Làm việc với trợ lý, xem các bước và file tạo ra, duyệt ngay trong chat, chia đôi màn hình. | 1 |
| C3 | Team room | Nhân sự và trợ lý bàn một ca trong nội bộ. Luôn ghi rõ “Internal”, không gửi được cho khách từ đây. | 1 |
| D1 | Inbox | Hội thoại đa kênh: gom tin khách từ mọi kênh và mọi tài khoản. Lọc theo kênh, phòng ban, người phụ trách, chưa trả lời. Trả lời qua đúng kênh khách nhắn, giao cho người, phòng ban hoặc trợ lý, ghi chú nội bộ, xem hồ sơ khách ở cột bên. | 1 |
| D2 | Handover | Xem vì sao trợ lý cần người, tóm tắt ca và gợi ý trả lời. Nhận ca, trả lại trợ lý hoặc đóng ca. | 1 |

### E. Customers

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| E1 | Contacts | Tìm, lọc, thêm, nhập danh sách khách và giao người phụ trách. | 1 |
| E2 | Contact profile | Thông tin, hội thoại, đơn hàng, ghi chú, sở thích và việc tiếp theo của một khách. | 1 |
| E3 | Pipeline | Kéo cơ hội qua các bước bán hàng, xem giá trị, sửa tên các bước. | 1 |
| E4 | Orders | Danh sách đơn, lọc theo trạng thái, tạo đơn. | 2 |
| E5 | Order details | Sản phẩm, thanh toán, giao hàng, lịch sử và hoàn tiền của một đơn. | 2 |
| E6 | Outreach | Danh sách chuỗi tin chăm sóc, bật, dừng và xem trạng thái. | 2 |
| E7 | Sequence editor | Chọn người nhận và kênh, soạn từng tin, thử, xem lại rồi mới gửi. | 2 |
| E8 | Sequence results | Ai đã nhận, trả lời, mua hàng, từ chối hoặc gửi lỗi. | 2 |

### F. Work

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| F1 | Board | Bảng việc chung của người và trợ lý. Kéo thả, lọc theo người, trợ lý, hạn. | 1 |
| F2 | Task details | Mục tiêu, tiến độ, kết quả, vướng mắc và bình luận. Duyệt hoặc trả lại. | 1 |
| F3 | Approvals | Một nơi để duyệt giảm giá, hoàn tiền, đăng bài, kỹ năng mới. Duyệt, sửa hoặc từ chối, xem lịch sử. | 1 |
| F4 | Missions | Đặt mục tiêu kinh doanh và theo dõi các chiến dịch đang chạy. | 2 |
| F5 | Mission details | Nhóm khách, kế hoạch, trợ lý tham gia, chi phí và doanh thu của một chiến dịch. | 2 |
| F6 | Schedules | Danh sách việc tự chạy theo giờ hoặc theo sự kiện, tạm dừng hoặc chạy ngay. | 2 |
| F7 | Schedule details | Tạo, sửa lịch, chọn trợ lý, xem các lần chạy và lỗi. | 2 |
| F8 | Activity log | Tra trợ lý đã làm gì, dùng thông tin nào, ai duyệt và lỗi ở đâu. | 1 |

### G. Agents

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| G1 | Team | Danh sách trợ lý theo phòng ban, vai trò, trạng thái. Dừng một hoặc tất cả trợ lý. | 1 |
| G2 | Agent overview | Việc đang làm, việc chờ người, kết quả và chi phí của một trợ lý. | 1 |
| G3 | Agent skills | Bật, tắt kỹ năng và công cụ của trợ lý. | 2 |
| G4 | Agent profile and rules | Tên, vai trò, giọng nói, giới hạn, kênh phụ trách và khi nào phải hỏi người. | 1 |
| G5 | Teach agent | Dạy bằng ví dụ, thử câu trả lời, công bố hoặc quay lại bản cũ. Xem và xóa điều trợ lý đã nhớ. | 1 |
| G6 | Create agent | Tạo từ mẫu hoặc từ đầu, chạy thử trước khi bật. | 1 |
| G7 | Skills | Thư viện kỹ năng dùng chung của doanh nghiệp. | 2 |
| G8 | Skill details | Xem, tạo, sửa, thử một kỹ năng và chọn trợ lý được dùng. | 2 |
| G9 | Agent Store | Tìm và so sánh trợ lý làm sẵn theo ngành, giá, đánh giá. | 3 |
| G10 | Store listing | Trợ lý làm được gì, giá bao nhiêu, cần quyền nào. Cài đặt sau khi đồng ý. | 3 |

### H. Knowledge và I. Analytics

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| H1 | Documents | Tải lên, phân nhóm, chọn trợ lý được đọc, báo tài liệu cũ hoặc lỗi. | 1 |
| H2 | Document viewer | Đọc, sửa, xem phiên bản và nơi tài liệu được dùng. | 1 |
| H3 | Products and services | Danh mục sản phẩm, giá, tồn kho, ảnh. Nhập từ file. | 1 |
| H4 | Media | Ảnh doanh nghiệp, ảnh AI tạo và mẫu ảnh. | 2 |
| H5 | Knowledge map | Xem tài liệu, sản phẩm và khách liên hệ với nhau ra sao. | 3 |
| I1 | Results | Khách mới, đơn, doanh thu theo kênh, trợ lý và chiến dịch. | 2 |
| I2 | Agent quality | Tốc độ trả lời, tỷ lệ phải chuyển người, đánh giá của khách. | 2 |
| I3 | AI usage | Lượng dùng và chi phí AI theo trợ lý, theo ngày. | 2 |

### J. Settings

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| J1 | General | Thông tin doanh nghiệp, ngôn ngữ, múi giờ, tiền tệ, sáng tối, loại thông báo muốn nhận. | 1 |
| J2 | Account | Hồ sơ cá nhân, mật khẩu, các thiết bị đang đăng nhập. | 1 |
| J3 | Members and roles | Mời người, chọn vai trò và phòng ban, chọn trợ lý được làm việc cùng, thu hồi lời mời, khóa thành viên. | 1 |
| J4 | Channels | Các kênh đã nối, trạng thái, cảnh báo mất kết nối. | 1 |
| J5 | Connect a channel | Nối kênh mới từng bước, kiểm tra trước khi bật. | 1 |
| J6 | Channel details | Trợ lý phụ trách, giờ trả lời, ai được nhắn, đăng nhập lại hoặc ngắt kênh. | 1 |
| J7 | Permissions and security | Bảng quyền theo vai trò và phòng ban cho cả người và trợ lý: xem, sửa, gửi, duyệt. Việc nào phải duyệt, quyền đã cấp sẵn, khóa bí mật. | 1 |
| J8 | AI models | Nối tài khoản AI, chọn model mặc định, dự phòng và mức chi tối đa. | 1 |
| J9 | Apps and MCP | Nối lịch, email, bảng tính và công cụ ngoài. | 2 |
| J10 | Remote access | Tên miền, đường truy cập từ xa, kiểm tra kết nối và ghép điện thoại. | 1 |
| J11 | Backup | Sao lưu, kiểm tra bản sao và khôi phục. | 1 |
| J12 | System and updates | Tình trạng máy chủ, hàng đợi tin, cập nhật phiên bản, nhật ký lỗi. | 1 |
| J13 | Departments | Danh sách phòng ban, trưởng phòng, số người và số trợ lý. Tạo, đổi tên, đóng phòng ban. | 1 |
| J14 | Department details | Người và trợ lý trong phòng, kênh phụ trách, dữ liệu được xem, ai duyệt và ai nhận ca khi trợ lý cần người. | 1 |

### K. Account menu

| Mã | Màn hình | Chức năng | Đợt |
| --- | --- | --- | --- |
| K1 | Plans | So sánh gói, xem gói đang dùng, nhập mã kích hoạt. | 3 |
| K2 | Checkout | Thanh toán và nhận hóa đơn. | 3 |
| K3 | Learn | Lộ trình học và danh sách bài. | 3 |
| K4 | Lesson | Xem bài học và thực hành ngay trong app. | 3 |
| K5 | Refer and earn | Link giới thiệu, người đã mời, phần thưởng. | 3 |
| K6 | Help and reports | Tìm hướng dẫn, gửi báo lỗi, xem lỗi đã gửi. | 2 |

## Khớp với tài liệu của đội kỹ thuật

SAD đã đặc tả 17 màn, mã U01 đến U17. Tất cả đã nằm trong đợt 1:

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

## Học gì từ ba sản phẩm tham khảo

| Sản phẩm | Đưa vào 9Biz.ai | Để lại |
| --- | --- | --- |
| [OpenClaw](https://github.com/openclaw/openclaw/tree/main/docs/web) | Search, Activity log, quyền đã cấp sẵn kèm lịch sử duyệt, mẫu trợ lý, khung bên trong Chat | Terminal, worktrees, debug, labs, cloud workers: chỉ dành cho lập trình viên |
| [Orca](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/bots/index.mdx) | Nhóm “Needs you” đặt đầu Today và Agent overview, một hộp Notifications chung, trả lời ngay tại thẻ | Quản lý nhánh mã, source control, chạy lệnh |
| [Grok Bot](https://grok.com/news/designing-grok-bot) | Trợ lý là trung tâm, trạng thái hiện ngay trên avatar, thẻ duyệt nằm trong chat | Màn điều khiển máy tính của trợ lý |

## Chưa nằm trong 67 màn

App điện thoại riêng, đăng bài mạng xã hội và trang bán hàng. README xếp cả ba vào giai đoạn 3. Bản web vẫn phải dùng được trên điện thoại.

## Còn phải chốt

- **A1 Set up workspace.** RD đề xuất thiết lập trên web, SAD hiện yêu cầu IPC tại máy. Chưa lập trình màn này trước khi PO quyết định và SAD được cập nhật.
- **J13, J14 Departments.** SAD hiện chỉ có 5 vai trò cố định, chưa có phòng ban. Cần bổ sung vào SAD, cơ sở dữ liệu và kiểm tra quyền ở máy chủ trước khi lập trình. Doanh nghiệp một người thì ẩn phần này cho tới khi mời người thứ hai.
- **J5 Connect a channel.** SAD và RD còn khác nhau về Zalo. Thứ tự các kênh đầu tiên cũng chưa chốt.
- **E7 Sequence editor.** Mỗi kênh có giới hạn gửi tin riêng. Màn này phải báo giới hạn trước khi gửi.
- **K2 Checkout.** Chưa chọn cổng thanh toán.

## Cách sửa tài liệu này

Giữ nguyên mã màn (A1, B2) khi đổi tên, để thiết kế, ticket và test cùng trỏ về một chỗ. Thêm hoặc bỏ màn thì sửa cả cây menu, bảng chức năng và các con số ở đầu trang.
