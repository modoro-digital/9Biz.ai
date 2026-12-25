# 9BIZ.AI — Software Architecture Document

**9BIZ Local. Phiên bản 1.0, ngày 25/12/2026. Tài liệu nội bộ.**

[Bảng Sprint](SPRINT-0.md)  /  [Sơ đồ](9BIZ-Local.drawio)  /  [Mẫu giao diện](prototype.html)  /  [Ca kiểm](QA-EVIDENCE.md)  /  [Hợp đồng](contracts/README.md)  /  [Nguồn](SOURCES.md)  /  [Rà soát](REVIEW.md)  /  [Kết quả kiểm](TEST-REPORT.md)  /  [Chốt T0](KICKOFF.md)

<a id="p01"></a>
## 01. 9BIZ Local

Tài liệu kiến trúc phần mềm cho Sprint 0

### Mục tiêu trong 72 giờ

Owner tạo Workspace và phát một lời mời trên máy doanh nghiệp. Nhân viên dùng trình duyệt điện thoại qua 4G, tự đặt mật khẩu và mở đúng lead được giao. Đóng cửa sổ Desktop vẫn làm việc được. Khóa thành viên phải chặn cả phiên đang mở.

| Quyết định | Phạm vi đề xuất cho đội triển khai |
| --- | --- |
| Nơi chạy | Một dịch vụ Rust chạy độc lập. Desktop Tauri và Web dùng chung logic. Mỗi Workspace có SQLite và thư mục tệp riêng. |
| Truy cập từ xa | Owner cấu hình tên miền và Cloudflare Tunnel của doanh nghiệp. Nhân viên chỉ cần tài khoản 9BIZ. Máy chủ phải tiếp tục chạy. |
| Thứ tự | M01 và M02 chạy thật trong Sprint 0. M03–M07 chuẩn bị hợp đồng, giao diện và ca thử để ghép vào ngày 7. |
| Điều kiện để đạt | DO03 và DO04 có bằng chứng trên bản cài thật. Đủ hồ sơ cho cả 20 thẻ P0. Các mô hình kèm theo chỉ kiểm tra thiết kế. |

### Trạng thái sau review

Bảy vai trò đã rà soát bản 0.9. Bản 1.0 đưa kết quả vào hợp đồng, ca thử và mẫu U01–U17. Đội có thể bắt đầu dựng khung với dữ liệu giả. Repo tại mốc đọc chưa có ứng dụng chạy được.

**Quyết định tại buổi mở Sprint**

Có thể phân việc thiết kế và xây dựng. Chỉ bắt đầu tính 72 giờ khi đã ghi T0, nhận ca, xác định máy thử, đường truy cập và người kiểm tra. Thiếu tài nguyên thì ghi rõ thẻ bị chặn. Không tự đánh dấu Sprint đạt.

*Local 2027 tr. 1–8, 16, 20. Sprint 0, các dòng 5–6 và 22–31.* [README 07cafb1](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/README.md)  /  [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)

<a id="p02"></a>
## 02. Đọc theo công việc cần làm

Tài liệu đi từ ranh giới hệ thống đến điều kiện nghiệm thu. Chọn mục trong bảng để mở phần liên quan.

| Trang | Nhóm đọc | Câu hỏi cần trả lời |
| --- | --- | --- |
| [03–07](#p03) | PO, BA, kiến trúc | Nguồn nào có hiệu lực, phần mềm chạy ở đâu và module nào quyết định từng trạng thái? |
| [08–10](#p08) | Dev, DevOps | Máy nào cài gì, mã đặt ở đâu, dịch vụ nào tiếp tục chạy khi đóng cửa sổ? |
| [11–15](#p11) | Security, dữ liệu | Ai có quyền gì, dữ liệu nằm ở đâu và khi nào phải thu hồi quyền? |
| [16–21](#p16) | Backend, FE, Mobile | Các lệnh, mã lỗi, đường 4G và cách nối lại WebSocket dùng chung hợp đồng nào? |
| [22–28](#p22) | Agent, tích hợp | Chọn đúng phiên và model ra sao, khi nào chuyển người, học gì sau một ca? |
| [29–31](#p29) | Design, BA, QA | Từng màn hình cần trường, nút, trạng thái lỗi và tiêu chí gì? |
| [32–36](#p32) | Vận hành, sản phẩm | Cách khôi phục, rủi ro, lựa chọn kỹ thuật, đối thủ và nguồn sử dụng? |
| [37–41](#p37) | PM, cả đội | Thứ tự 30 thẻ, ai kiểm tra, chạy mô hình ra sao và bằng chứng nào mới được tính? |
| [42–43](#p42) | Chủ dự án | Review đã đổi điều gì và quyết định nào cần người chịu trách nhiệm chốt? |
| [44–47](#p44) | Nhóm tích hợp | Cách kiểm cài đặt, đồng bộ, phân quyền và kết nối kênh ngoài theo kết quả review? |

### Cách đọc trạng thái bằng chứng

“Hồ sơ” là thông tin từ gói EVETO hoặc repo có phiên bản. “Đề xuất” là thiết kế mục tiêu của SAD, gồm tên lớp, đường dẫn, giới hạn, hợp đồng và lựa chọn nền tảng. “Đã thử” chỉ áp dụng cho ca và môi trường ghi ở trang 41.

**Tệp đi cùng**

Bản Word và Markdown có thể sửa. Draw.io có 13 trang. Thư mục contracts chứa SQL, OpenAPI và ví dụ chạy được. Mở prototype.html để thử giao diện ngoại tuyến. Xem REVIEW.md để theo dõi từng nhận xét.

*Phiên bản 1.0 lưu cùng mã nguồn tài liệu. Số trang áp dụng cho bản PDF.* 

<a id="p03"></a>
## 03. Bản Local thay đổi điều gì?

Đề án Local bản 04 ngày 23/12 và bảng Sprint 0 trong bản xuất ngày 24/12/2026 là căn cứ triển khai. Bản trên Drive vẫn quyết định tiến độ sau thời điểm xuất.

| Nguồn | Dùng cho quyết định | Giới hạn |
| --- | --- | --- |
| 00-BAT-DAU.md | Ưu tiên Desktop Local-first và nguồn mới hơn. Đối chiếu các tin người dùng số 237, 239, 241, 245, 247, 249, 251 và 253. | Gói chỉ chứa session 9BIZ.AI thuộc EVETO. Phiên Cloud riêng nằm ngoài phạm vi. |
| 01 / Local 2027 | Hai bản PDF có cùng văn bản trích xuất trên 28 trang. Dùng bản Drive làm mốc trích dẫn. | Bản thiết kế nội bộ. Tách yêu cầu sản phẩm khỏi lời hứa về dịch vụ, giấy phép và giá. |
| 01 / Sprint 0 | Sáu tab. 30 thẻ B7:P36, 20 P0 và 10 P1. M01–M07 theo tab 7 module, hàng 7–13. | Tại bản xuất, C5 chưa có giờ và 30 thẻ ở trạng thái Chưa nhận. Chưa đọc được tiến độ trực tiếp. |
| 02–06 / lịch sử | Lấy ý tưởng màn hình, ca kiểm thử, cách chia lớp. Bản vẽ DevOps khớp tệp đã đối chiếu trước đó. | M02 cũ là Bot Zalo, M04 cũ là CRM. Bản Local dùng M02 cho CRM, M04 cho chăm sóc. Không ghép theo số cũ. |
| Repo 07cafb1 | README định hướng dùng Rust, quyền, CRM và Agent. LICENSE, NOTICE và SDK quy định phạm vi mã. | Chưa có Cargo.toml, gói cài hoặc mã ứng dụng tại mốc đọc. Tên 9bizd và cây thư mục là đề xuất. |

### Hệ quả khi lập backlog

Không yêu cầu SSO trung tâm, Workers, D1, Hyperdrive, dịch vụ thanh toán hay Cloudflare Access để mở nhóm. Chưa đưa Kanban đầy đủ, Store, SDK hay mobile native vào 72 giờ. Quyết định về giá và dịch vụ nằm ngoài điều kiện nghiệm thu kỹ thuật.

**Kiểm kê**

Gói có 79 mục. Đã kiểm tra toàn vẹn ZIP và so khớp 74/74 mục trong DANH-MUC-TEP.csv. Theo bảng đối chiếu của bên xuất, thiếu EVETO-Homepage.zip. Không suy diễn hành vi sản phẩm từ tệp đó.

*Local tr. 16, 18–20, 28. Lịch sử 08, đánh số tin từ 1. Tham chiếu cũ chỉ dùng khi tương thích.* [Hồ sơ 9BIZ Local](https://drive.google.com/drive/folders/1p0uiXhRWf6TIQCSSvsdvdUs3p7gOXZSW)  /  [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)  /  [README 07cafb1](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/README.md)

<a id="p04"></a>
## 04. Ai kết nối với 9BIZ Local?

Ứng dụng phục vụ nhân viên, kênh tiếp nhận khách hàng, còn giao thức vận chuyển dữ liệu. Cùng một trình duyệt có thể mở hai giao diện với hai phạm vi quyền hoàn toàn khác nhau.

![C4 bối cảnh 9BIZ Local](figures/01.svg)

| Ranh giới | Ví dụ | Quyết định |
| --- | --- | --- |
| Ứng dụng | Desktop, Web và Mobile. Sprint 0 dùng Web trên trình duyệt di động. Ứng dụng native để sau. | Dùng chung dịch vụ. Không cấp trình duyệt đường dẫn DB hoặc bí mật kênh. |
| Kênh | Chatbox website, Facebook Messenger, Zalo OA. Zalo cá nhân chỉ mô phỏng. | Ánh xạ theo kết nối và tài khoản. Widget khách có phiên riêng, không dùng cookie nhân viên. |
| Giao thức | HTTPS gửi lệnh. WebSocket bảo mật (WSS) cập nhật ứng dụng. Adapter nhận webhook hoặc giữ phiên theo từng nền tảng. | Kênh có đời sống độc lập với cửa sổ ứng dụng. Mất WSS chưa nói lên tình trạng kênh. |

**Phạm vi dữ liệu**

Lưu tại doanh nghiệp vẫn có dữ liệu đi qua nhà cung cấp kết nối, kênh hoặc model. Mọi tích hợp phải khai báo trường nào rời máy, đích nhận và người được quyền bật.

*Local tr. 2–3, 9–10, 16. Sơ đồ C4 rút gọn.* [MDN WebSocket](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API)

<a id="p05"></a>
## 05. Tiến trình và vùng tin cậy

Máy doanh nghiệp là nơi quyết định trạng thái. Dịch vụ nền sở hữu dữ liệu và tiếp tục chạy sau khi đóng Desktop. Người dùng từ xa chỉ đến cổng ứng dụng.

![Triển khai trên máy chủ Windows](figures/02.svg)

### Ba đường truy cập

1. Desktop dùng IPC cục bộ cho quản trị. Máy chủ kiểm danh tính hệ điều hành và quyền Owner. Tauri không đưa lệnh quản trị vào webview tải từ Internet.

2. Web và điện thoại dùng HTTPS, WSS đến tên miền đã cấu hình. Dịch vụ NineBizTunnel giám sát cloudflared và chuyển tiếp tới cổng loopback. Xem trang 44. Ví dụ 9876 là cổng thử, có thể đổi khi cài.

3. Tác vụ tích hợp chạy với quyền riêng. Nếu kênh cần webhook, công bố đúng route đã kiểm tra nguồn. Không mở cổng debug, tệp, cơ sở dữ liệu hay máy điều khiển trình duyệt.

**Hành vi khi đóng máy**

Đóng cửa sổ khác với ngừng dịch vụ. Nếu host ngủ, tắt hoặc mất điện, cả Web và tác vụ Agent trên host dừng. Không có máy dự phòng tự động trong MVP.

*Local tr. 3–4, 16–17. Kiến trúc!B7:F10. KT01, RD01, DO02.* [Windows Service](https://learn.microsoft.com/en-us/windows/win32/services/about-services)  /  [Named Tunnel](https://developers.cloudflare.com/tunnel/get-started/)  /  [Tauri Capabilities](https://v2.tauri.app/security/capabilities/)

<a id="p06"></a>
## 06. Ranh giới trong lõi Rust

Giữ bảy module trong một ứng dụng có cấu trúc rõ. Tách xử lý HTTP, phiên WSS và việc nền trong cùng tiến trình để dùng chung quyền và giao dịch SQLite.

![C4 thành phần trong dịch vụ Rust](figures/03.svg)

### Luật phụ thuộc

Mỗi module công bố lệnh, truy vấn và sự kiện. Lớp ứng dụng ghép chúng trong một giao dịch trên cùng Workspace. Adapter hạ tầng triển khai các giao diện của lõi. Một module không tự sửa bảng thuộc module khác.

Ví dụ, nhận một tin tạo dấu chống trùng, yêu cầu M02 tìm lead, yêu cầu M04 mở ca và ghi sự kiện chờ xử lý. Chỉ gọi model hoặc nhà cung cấp sau khi chốt ghi. API đọc trạng thái khi mất phản hồi.

| Ranh giới | Kiểm tra trong CI | Điều kiện cân nhắc tách |
| --- | --- | --- |
| Lõi | Cargo graph không kéo Tauri, HTTP hay CLI vào domain. Kiểm tra hợp đồng kho bằng dữ liệu tạm. | Chỉ tách dịch vụ khi đo thấy tải hoặc lịch phát hành độc lập. |
| Công cụ | Mỗi lần gọi ghi action_id và phạm vi. Lệnh không được cấp phải bị chặn. | Công cụ trình duyệt hoặc mã bên thứ ba cần tiến trình giới hạn quyền ngay từ khi bật. |

*Local tr. 8–11, 16. KT01. Mũi tên thể hiện trao đổi khi chạy, không biểu thị phụ thuộc biên dịch.* 

<a id="p07"></a>
## 07. Quyền ghi của từng module

Mỗi loại dữ liệu có một chủ sở hữu logic. Các mã USS01–USS07 căn cứ tab 7 module. Cột cuối nêu đầu ra cần có ở giờ 72.

| Module | Trạng thái có quyền ghi | Giao diện và điều kiện từ chối | Bàn giao |
| --- | --- | --- | --- |
| M01 Workspace | Tài khoản, quyền, lời mời, phiên và giới hạn máy. | CreateWorkspace, IssueInvite, LockMember. Từ chối tự nâng vai trò, sai host hoặc phiên cũ. | MD01 chạy thật. |
| M02 CRM | Lead, khách, cơ hội, người nhận, pipeline và hoạt động. | IngestLead, ReadLead. Cùng sự kiện trả lại cùng lead. Mua lại mở cơ hội mới. | MD02 chạy thật. |
| M03 Agent và kênh | Bot, phiên bản, nguồn AI, kết nối, hội thoại, thư đến và quota. | RouteInbound, BuildTurn. Dừng đúng tài khoản khi mất phiên. Dừng gọi khi hết ngân sách. | MD03 đặc tả. |
| M04 Chăm sóc | Ca, chủ hội thoại, quyết định, bàn giao và lịch sử. | RequestHandoff, ClaimCase, HandBack. Một người nhận. Chặn bot ngay khi chờ. | MD04 thiết kế. |
| M05 Công cụ | Quyền thực thi theo chính sách, lần thử, lệnh gửi, biên nhận và kết quả ca. | AuthorizeAction, Dispatch, Reconcile. Chỉ M05 cấp lệnh có tác động. Adapter M03 thực hiện gửi. | MD05 ca thử. |
| M06 Nhóm | Phòng, thành viên phòng, tin riêng của nhóm và liên kết ca. | PostInternal, MentionAgent. Rời nhóm là mất quyền đọc. Không có nút gửi thẳng ra ngoài. | MD06 mẫu UI. |
| M07 Tri thức | Nguồn, DM huấn luyện, bản nháp, hiệu lực, phiên bản và hoàn tác. | TestRule, Publish, RestoreRevision. Chỉ áp dụng cho đúng bot và phạm vi. | MD07 bộ thử. |

**Điều phối khi nhiều bot cùng làm**

M03 chọn bot nhận đầu vào. M04 quyết định chủ ca. M05 kiểm tra và phát đúng hành động. Agent tư vấn khác chỉ gửi kết quả nội bộ cho chủ ca.

*Local tr. 8–15. 7 module!B7:H13. Công việc!B17:O23.* 

<a id="p08"></a>
## 08. Máy nào cần cài gì?

Chọn Windows 11 x64 làm máy thử đầu tiên để thay đổi ít biến khi đo DO01–DO04. Hệ điều hành hỗ trợ chính thức, cấu hình tối thiểu và chữ ký phát hành cần kết quả từ nhóm triển khai.

| Đối tượng | Cài hoặc chuẩn bị | Dấu hiệu hoàn tất |
| --- | --- | --- |
| Dev trên Windows | Git, Rust stable MSVC qua rustup, Visual Studio Build Tools với Desktop development with C++ và Windows SDK, WebView2. Đề xuất TypeScript, Vite, React, Node LTS và npm cho giao diện. | Ghi rustc -Vv, cargo -V, node -v, npm -v. Khóa bản đã thử trong rust-toolchain.toml, Cargo.lock và package-lock.json. |
| Máy Owner | Bộ cài gồm Desktop Tauri 2, web assets, 9bizd và SQLite nhúng. Thiếu WebView2 thì dùng bộ cài Evergreen ngoại tuyến đã duyệt. Còn thiếu thì dừng trước khi đăng ký dịch vụ. | Cài trên VM sạch khác máy build. Không đòi Rust, Node, Docker hay DB riêng. Mở thử khi chưa có Tunnel hoặc khóa AI. |
| Mở từ xa | Tên miền hoạt động, tài khoản Cloudflare của doanh nghiệp, một Tunnel có tên và cloudflared do Owner cấu hình. Chỉ cần khi bật truy cập từ xa. | Kiểm tra bằng mạng khác. Khởi động lại kết nối, giữ nguyên địa chỉ. Thiếu tên miền thì RD01 chưa đạt. |
| Nhân viên | Trình duyệt điện thoại hoặc PC, liên kết riêng, email, mật khẩu. Không cài cloudflared. Không cần tài khoản Cloudflare hay app native. | Tắt Wi-Fi trên điện thoại, mở qua 4G. Chỉ thấy dữ liệu đúng vai trò. |
| QA và BA | Mô hình ngoại tuyến cần Python 3.10+ kèm SQLite 3.37+. Mẫu màn hình chỉ cần trình duyệt. | Chạy lệnh trang 41, đối chiếu dữ liệu giả. Không ghi kết quả này vào DO03 như kết quả thật. |

**Hồ sơ máy thử cần ghi**

Bản OS, kiến trúc CPU, RAM, đĩa còn trống, phiên bản WebView2, SQLite, cloudflared, mức tải và chế độ ngủ. Không lấy cấu hình máy phát triển làm cam kết phần cứng tối thiểu.

*Local tr. 2–4, 16. DO01, DO02. Danh sách phát triển là đề xuất.* [Tauri Prerequisites](https://v2.tauri.app/start/prerequisites/)  /  [Tauri Windows](https://v2.tauri.app/distribute/windows-installer/)  /  [Windows Service](https://learn.microsoft.com/en-us/windows/win32/services/about-services)  /  [WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)

<a id="p09"></a>
## 09. Cấu trúc mã và quy trình build

Repo tại 07cafb1 chưa có ứng dụng để build. Đây là cấu trúc đích cho DO01. Chỉ chạy nhóm lệnh build sau khi Dev tạo các manifest, script và lockfile tương ứng.

```text
apps/desktop/     Tauri 2, cửa sổ Owner, đóng gói Windows
apps/web/         giao diện nhóm dùng chung trên điện thoại và PC
apps/server/      9bizd, HTTP, WSS, IPC, khởi động và dừng an toàn
apps/tunnel/      NineBizTunnel, giám sát connector khi bật từ xa
crates/domain/    identity, crm, agent, care, tools, team, knowledge
crates/usecases/  WorkspaceContext, giao dịch, kiểm quyền, tiến trình nền
crates/ports/     Clock, Secrets, Store, Channel, Model, Tool, EventSink
crates/adapters/  sqlite, vault, connector, cloudflared, Windows service
migrations/       control/ và workspace/ có mã phiên bản tách biệt
tests/            contract, isolation, restart, packaging và e2e
```

### Nhóm lệnh PowerShell dự kiến ở thư mục gốc

```text
rustup show active-toolchain
cargo metadata --locked --format-version 1
cargo fmt --all -- --check
cargo test --workspace --locked
npm ci
npm run test:ci
npm run build:web
cargo build --locked --release -p ninebiz-server
npm run package:windows
```

| Chặng | Điều kiện để đi tiếp | Bằng chứng |
| --- | --- | --- |
| Hợp nhất | CI sạch, không có khóa, biên dịch đúng target, test chéo hai Workspace. Thay đổi contract phải so khác biệt. | Commit, lockfile, kết quả CI, schema version, danh sách phụ thuộc. |
| Đóng gói | Gói chứa giao diện, dịch vụ và migration cùng phiên bản. Hoàn nguyên khi đăng ký dịch vụ lỗi. | Hash bộ cài, log đã lọc, trạng thái dịch vụ trước và sau reboot. |

**Giao kèo cài đặt**

Đề xuất Get-Service NineBizLocal sau cài. Khi bật từ xa, kiểm tra thêm NineBizTunnel. Xem trang 44. Dừng Desktop không gửi lệnh dừng dịch vụ. Gỡ ứng dụng phải hỏi riêng trước thao tác xóa dữ liệu.

*DO01, DO02. Script là giao kèo đề xuất trên nhánh sẽ triển khai. Lệnh kiểm tra tài liệu ở trang 41.* [Tauri Windows](https://v2.tauri.app/distribute/windows-installer/)

<a id="p10"></a>
## 10. Mở Workspace qua mạng ngoài

KT01 và RD01 cần chứng minh một địa chỉ ổn định đến đúng Workspace. Owner tự giữ tên miền và quyền vận hành. Cấu hình riêng cho từng Workspace được mở ra Internet.

| Bước | Thao tác của Owner và DevOps | Điều kiện đạt hoặc cách dừng |
| --- | --- | --- |
| 01 | Cài 9bizd, tạo nhóm A và Owner qua Desktop. Kiểm tra cổng nội bộ chỉ nghe 127.0.0.1:9876, ví dụ cho pilot. | Chỉ Owner tại máy dùng được IPC quản trị. Trình duyệt không gọi được API quản trị máy. |
| 02 | Tạo Named Tunnel trong tài khoản của doanh nghiệp. Ánh xạ một hostname đã xác minh đến http://127.0.0.1:9876. | Danh sách host ở 9bizd phải khớp đúng tên và Workspace. Host lạ trả 404 trước khi đọc dữ liệu. |
| 03 | Cấp token bằng màn hình quản trị tại máy. Lưu bằng kho bí mật của danh tính dịch vụ. NineBizTunnel khởi chạy và giám sát cloudflared. | Không ghi giá trị token vào tham số dòng lệnh, log, ảnh hay Git. Với token-file, giới hạn ACL, dọn tệp sau khi kết nối, tạo lại mỗi lần khởi động connector. |
| 04 | Thử HTTPS từ 4G. Xác nhận /v1/leads trả 401 khi chưa đăng nhập. Kiểm WSS với Origin hợp lệ và từ chối Origin khác. | Cấm cache cho API và trang riêng. Không cho proxy đổi Host sang một giá trị chung. Bỏ qua X-Forwarded-Host. So khớp hostname, registry và ID trong DB trước khi tra phiên. |
| 05 | Khởi động lại connector và cả máy. Kiểm cùng địa chỉ từ 4G trước lần đăng nhập Windows đầu tiên. Gửi lời mời sau khi kiểm tra bên ngoài thành công. | Ghi thời gian, hostname đã che, bản cài, kết quả trước và sau. Quick Tunnel chỉ dùng thử tạm, thiếu địa chỉ cố định thì báo chặn. |

### Nếu cấu hình hỏng hoặc lộ token

Ngừng công bố route bị ảnh hưởng. Giữ chức năng tại máy. Xoay token và ngắt replica cũ khi nghi lộ. Kết nối lại, thử đường công khai và xác nhận chủ thể được phép trước khi mở lời mời mới.

**Phân biệt điều kiện**

Tạo nhóm tại máy được phép khi chưa bật Tunnel. Bài thử qua 4G cần đường thật. Không sửa DNS, mở dịch vụ hay dùng tài khoản thật chỉ để chạy mô hình trong gói SAD.

*Local tr. 3–5, 7, 17. RD01, DO02–DO04.* [Named Tunnel](https://developers.cloudflare.com/tunnel/get-started/)  /  [Quick Tunnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/trycloudflare/)  /  [Token](https://developers.cloudflare.com/tunnel/reference/tunnel-tokens/)  /  [Tham số cloudflared](https://developers.cloudflare.com/tunnel/reference/run-parameters/)

<a id="p11"></a>
## 11. Tác nhân và phạm vi thao tác

Chức danh trong nhóm làm sản phẩm dùng để nhận thẻ Sprint. Vai trò trong Workspace quyết định quyền xem và sửa dữ liệu khách. Hai danh sách được quản lý độc lập.

![UML ca sử dụng và chủ thể](figures/12.svg)

| Chủ thể | Cách xác định | Giới hạn |
| --- | --- | --- |
| Owner tại máy | Phiên Owner kết hợp ngữ cảnh cục bộ qua IPC đã xác thực. Khởi tạo lần đầu dùng quyền hệ điều hành theo cơ chế trang 16. | Tạo nhóm, đổi chủ, quản lý token và sao lưu. Truy cập qua Tunnel không cấp điều kiện tại máy. |
| Người nhận mời | Mã còn hạn cho phép xem tên nhóm và vai trò. Tạo tài khoản xong phải đăng nhập. | Chưa xác minh email. Một link không cấp quyền đọc lead trước khi có phiên hợp lệ. |
| Agent và công cụ | Danh tính máy theo Workspace, agent_id, phiên bản và kết nối được cấp. | Không thừa hưởng cookie Owner. Cấm tự thêm công cụ, sửa giá hoặc công bố tri thức. |
| Khách | Định danh của nhà cung cấp hoặc phiên widget độc lập. | Không thể đọc nhóm nội bộ, DM huấn luyện hay phiên nhân viên. |

*Local tr. 4–7, 10–14. Các ca sử dụng trong hình là tập đại diện.* [Named Pipe ACL](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)  /  [Tauri Capabilities](https://v2.tauri.app/security/capabilities/)

<a id="p12"></a>
## 12. Ma trận quyền thực thi tại máy chủ

Hành động chỉ có hiệu lực khi thỏa cả vai trò, phạm vi dữ liệu, trạng thái thành viên và điều kiện tại máy. Ngoài ma trận, máy chủ từ chối mặc định.

| Thao tác | Owner | Quản lý | Sales | CSKH | Huấn luyện |
| --- | --- | --- | --- | --- | --- |
| Tunnel, khóa bí mật, sao lưu, chuyển chủ | Tại máy | Cấm | Cấm | Cấm | Cấm |
| Tạo, hủy lời mời và khóa thành viên | Có | Ủy quyền | Cấm | Cấm | Cấm |
| Đổi vai trò hoặc cấp quyền quản trị | Có | Cấm | Cấm | Cấm | Cấm |
| Xem lead, khách và cơ hội | Nhóm | Nhóm | Được giao | Được giao | Theo quyền |
| Trả lời khách, cập nhật ca | Có | Có | Được giao | Được giao | Cấm |
| Tạo nhóm xử lý với Agent | Có | Có | Theo ca | Theo ca | Theo ca |
| Tạo bot, gắn kết nối, kích hoạt | Có | Ủy quyền | Cấm | Cấm | Cấm |
| Sửa, công bố hoặc hoàn tác tri thức chung | Có | Theo quyền | Đề xuất | Đề xuất | Có |

### Cách áp dụng quyền

“Nhóm” là toàn Workspace hiện tại. “Được giao” kiểm tra người nhận hồ sơ hoặc ca còn hiệu lực. “Theo ca” cho phép phối hợp trong ca được tham gia. Đọc nội dung M06 vẫn yêu cầu tư cách thành viên phòng, kể cả quản lý.

“Ủy quyền” và “Theo quyền” cần bản ghi có hành động, phạm vi, người cấp và hạn. Mặc định quản lý chỉ có thể mời hoặc khóa Sales và CSKH khi được cấp đúng quyền. Không mời Owner, tự đổi vai trò, khóa chính mình hoặc khóa chủ nhóm.

Quyền quản lý bot không tự cấp quyền đọc token. Chỉ Owner tại máy nhập bí mật. Người được ủy quyền gắn tham chiếu đã cấp cho đúng kết nối. Khóa hoặc đổi vai trò thì thu hồi phiên. Đổi người nhận lead thì hủy mốc đọc cũ. Xem trang 45–46.

**Ca bắt buộc**

Gọi API trực tiếp khi nút bị ẩn. Dùng mã nhóm B trong phiên A. Rút quyền lúc đang xem trên hai thiết bị. Thử lại cả tệp, tìm kiếm, WebSocket, nhiệm vụ chờ và chỉ mục tri thức.

*Local tr. 6–7. Cách hiểu USS02 theo vai trò ở trang 46 cần PO xác nhận trước khi đóng KT02.* [OWASP Authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html)  /  [OWASP AI Agent](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html)

<a id="p13"></a>
## 13. Xác thực và thu hồi phiên

9BIZ quản lý phiên tại host. Khi mở Internet, nhóm phải chứng minh các điều kiện này trước khi dùng dữ liệu thật.

| Bề mặt | Kiểm soát đề xuất | Nghiệm thu âm |
| --- | --- | --- |
| Lời mời | Mã ngẫu nhiên 32 byte từ thư viện hệ điều hành. Chỉ lưu digest. Đưa mã vào fragment, ứng dụng đọc và xóa URL bằng replaceState, POST trong body. Không nhúng mã theo dõi. | Không có mã rõ trong access log, referrer, ảnh QA hay lịch sử hỗ trợ. Xem trước không tiêu hao. Thu hồi rồi mở lại nhận 410. |
| Mật khẩu | Argon2id qua thư viện đã bảo trì. Mốc tối thiểu OWASP 19 MiB, 2 lượt, 1 luồng. Đo trên host, giới hạn song song, không tiết lộ tài khoản tồn tại khi đăng nhập. | Giới hạn theo IP và tài khoản. Ghi lỗi chung. Không lưu mật khẩu rõ. Tính hash trước giao dịch rồi kiểm tra lại điều kiện ghi. |
| Cookie | __Host-9biz có Secure, HttpOnly, SameSite=Lax, Path=/, không Domain. Kiểm Origin và X-CSRF-Token cho lệnh có phiên. Chỉ nhận JSON cùng origin cho POST công khai. | Thiếu hoặc sai Origin, CSRF của phiên khác trả 403. Đổi ID lúc đăng nhập. Thử đề xuất 30 phút không hoạt động và 12 giờ tuyệt đối. Heartbeat không kéo dài phiên. |
| Thu hồi | Khóa thành viên, tăng auth_epoch, hủy phiên, ghi audit trong giao dịch. Ngắt WSS theo người dùng. Kiểm epoch trước khi nhận lệnh và trước khi phát dữ liệu. | Phiên cũ trả 401, đóng luồng, xóa dữ liệu nhạy cảm trên UI. Mở khóa không hồi sinh phiên cũ. |
| Đặt lại | Nếu chưa có email đã xác minh, Owner kiểm tra người dùng bằng kênh riêng và cấp mã đặt lại một lần. Dùng xong hủy phiên cũ. | Cấm dùng email chưa xác minh làm bằng chứng. Mã reset không nhận ở endpoint lời mời. |

**Hạn chế của link chuyển tay**

Người có link có thể nhận lời mời. Trong Sprint chỉ tự giao lead mẫu. Khi dùng dữ liệu thật, xác minh nhân sự trước khi giao hồ sơ hoặc cấp quyền cao. Quy trình xác minh là quyết định cần chốt.

*Local tr. 5–7. Hạn phiên và cách chuyển mã là đề xuất.* [Argon2id](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)  /  [Session](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)  /  [OWASP Reset](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html)  /  [CSRF](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html)  /  [Authentication](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html)

<a id="p14"></a>
## 14. ERD cho M01 và M02

Một tệp SQLite chứa đúng một Workspace. Chọn tệp từ registry nội bộ và kiểm lại định danh trong DB trước mọi truy vấn. Các khóa duy nhất trong sơ đồ nằm trong phạm vi tệp đó.

![ERD cho Workspace và CRM](figures/04.svg)

| Quan hệ | Ràng buộc | Nếu có tranh chấp |
| --- | --- | --- |
| Member và invite | email_key duy nhất trong nhóm. Một Owner khi khởi tạo. Cấm mã mời cấp Owner. Một mã chỉ có một used_by. Tối đa một mã pending giữ L1. | Thành viên cũ chuyển sang đăng nhập. Không tự gắn thêm vai trò. Khóa người cấp làm mã cũ mất hiệu lực. |
| Lead và sự kiện | Khóa logic là workspace + connection_id + event_id. Lưu dấu nội dung để phát hiện trùng mã khác nội dung. | Cùng nội dung trả lead cũ. Nếu khác nội dung, cách ly sự kiện và báo xung đột thay vì ghi đè. |
| Khách và cơ hội | Trong Sprint, lead giữ liên hệ mẫu. Mỗi lần mua lại mở opportunity khác. Chỉ hợp nhất khách khi đã có bằng chứng. | Nhận lại cùng sự kiện không đồng nghĩa khách mua lần hai. Không dùng tên hiển thị để gộp. |

**Giới hạn của SQL mẫu**

workspace.sql ràng buộc tối đa một Owner. Lớp nghiệp vụ phải giữ ít nhất một Owner và chuyển chủ nguyên tử. Bản mẫu chưa triển khai toàn bộ vòng đời khách và phục hồi mật khẩu.

*Kiến trúc!B10:F11. 7 module!B7:H8. Hai DDL riêng trong contracts/control.sql và workspace.sql.* [SQLite FK](https://www.sqlite.org/foreignkeys.html)  /  [Giao dịch SQLite](https://www.sqlite.org/lang_transaction.html)

<a id="p15"></a>
## 15. Tổ chức lưu trữ và vòng đời

Mỗi Workspace có thư mục do 9bizd quản lý. ID do máy chủ cấp. Trình duyệt gửi mã tài nguyên, không gửi đường dẫn đĩa. Cấu trúc minh họa dưới đây dùng một thư mục dữ liệu có ACL riêng.

```text
data/control.sqlite                 registry host, workspace_id, state
data/personal/<profile_id>/         cấu hình dùng cá nhân
data/workspaces/<ws_id>/main.sqlite dữ liệu nhóm, công việc và lịch sử
data/workspaces/<ws_id>/objects/    nội dung tệp theo mã bất biến
data/workspaces/<ws_id>/index/      chỉ mục dựng lại từ nguồn được phép
data/logs/                          nhật ký kỹ thuật đã lọc
```

| Loại | Khi tạo và khi thay đổi | Quyền, lưu và phục hồi |
| --- | --- | --- |
| Mẫu gốc | Phiên bản cùng bản phát hành. Khi tạo bot, sao chép cấu hình vào nhóm và lưu nguồn. | Đọc chung, không có khóa. Owner chọn khác biệt cần lấy. Không sửa bot đang chạy. |
| Cấu hình | Hồ sơ, vai trò, ngân sách, nguồn AI, kết nối, kỹ năng có mã tham chiếu. | Chỉ giữ secret_ref. Dùng kho hệ điều hành theo danh tính dịch vụ. Sau đổi máy phải cấp lại. |
| Tri thức và tệp | Gắn nguồn, phiên bản, bot, nhóm, khách hoặc ca, người sửa và hạn. Ghi tệp tạm, kiểm tra rồi đổi tên trước khi chốt tham chiếu. | Kiểm quyền từng lần tải. Chặn thoát thư mục. Bỏ chỉ mục cũ khi thu hồi. Dọn tệp mồ côi sau đối chiếu. |
| Dữ liệu phát sinh | Lead, tin, ca, sự kiện, chi phí và bằng chứng. Thời gian lưu dưới UTC, hiển thị theo múi giờ của nhóm. | Đề xuất log kỹ thuật 14 ngày, audit 90 ngày cho pilot. Không tự xóa hồ sơ nghiệp vụ. Owner chốt lịch lưu trước dùng thật. |
| Khôi phục | Snapshot DB, tệp bất biến và manifest có phiên bản. Không sao chép token từ máy cũ. | Thu hồi phiên và mã đang chờ, đổi epoch. Xóa dữ liệu thử theo kế hoạch được duyệt sau khi kiểm chứng. |

*Local tr. 9–11, 16–17. Mốc lưu là giả định thử nghiệm, chưa phải quy định pháp lý.* [Windows DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)  /  [SQLite Backup](https://www.sqlite.org/backup.html)

<a id="p16"></a>
## 16. Tạo Workspace qua đường quản trị

POST /workspaces là tên lệnh logic được giữ từ KT02. Lệnh đi qua IPC có kiểm soát tại máy. Không đăng ký đường dẫn này trên cổng HTTP công khai của nhóm.

### Luồng khởi tạo và thử lại

1. Bộ cài tạo định danh dịch vụ hạn quyền. Khi host chưa có Owner, chỉ tài khoản hệ điều hành đã được chỉ định lúc cài được khởi tạo cục bộ. Dùng named pipe với ACL tường minh, chặn máy từ xa và xác thực bên gọi. Sau khởi tạo, mọi lệnh đặc quyền mới đều yêu cầu xác thực Owner tại máy.

2. Bộ điều phối host kiểm requestId, dữ liệu đầu vào và mã thư mục cho phép. Giữ chỗ trong control.sqlite theo cặp SID và requestId với mã nhóm cố định, dấu đầu vào có khóa và trạng thái provisioning. Xem trang 44. Tạo DB tạm, chạy migration, tạo một Owner và ghi mã nhóm trong một giao dịch riêng.

3. Kiểm tra nhất quán, đổi tên thư mục cùng ổ rồi chuyển registry sang ready. Không mở nhóm dở dang. Nếu dừng giữa các bước, tra requestId, so định danh và schema, tiếp tục bước an toàn hoặc cách ly thư mục. Không tự xóa dữ liệu khi chưa rõ nguồn.

```text
IPC POST /workspaces    requestId=req-A    name=An Phú Demo
ownerEmail=owner@example.invalid    ownerPassword=<giá trị mới>
dataRootId=demo-root    createSample=true
{ "status":201, "requestId":"req-A", "workspaceId":"A",
  "state":"ready", "sampleLeadId":"L1" }
```

| Tình huống | Kết quả | Kiểm tra |
| --- | --- | --- |
| Lặp cùng yêu cầu | Riêng nhóm đầu, đúng SID chỉ định, requestId và input_tag được đọc lại 200 cho ready, 202 nếu đang tạo. | Chưa có phiên Owner chỉ đọc lại kết quả gốc. Không ghi, không cấp phiên. Một Owner, một thư mục hợp lệ. |
| Đổi nội dung hoặc lỗi đĩa | 409 khi trùng requestId nhưng thông số khác. 503 khi chưa thể hoàn tất. | Không tạo nhóm thứ hai, không kích hoạt hostname. Giữ lỗi để kiểm tra cục bộ. |
| Sai chủ thể | IPC từ chối 403. Cổng web trả 404 nếu thử POST /workspaces. | Không chấp nhận cờ isLocal, role hoặc đường dẫn tệp từ JSON làm bằng chứng quyền. |

*Kiến trúc!B7:F11. Đầu vào local-create, phản hồi local-result trong contracts. Dữ liệu sai trả 422. Mã IPC dùng quy ước HTTP.* [Named Pipe ACL](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)

<a id="p17"></a>
## 17. Phát và nhận lời mời

Các đường web dùng tiền tố /v1 trên hostname đã gắn với Workspace. Mã yêu cầu dùng để đối chiếu, không mang quyền truy cập. Mọi phản hồi chứa dữ liệu riêng đặt Cache-Control no-store.

### Phát link từ U03

```text
POST /v1/invites     Idempotency-Key: req-I1
{ "role":"sales", "sampleLeadId":"L1" }
201  { "id":"I1", "inviteUrl":"https://nhom.example.invalid/join#<mã>",
       "expiresAt":"2027-01-02T02:00:00Z" }
```

Kiểm Owner hoặc quản lý có ủy quyền. Mặc định đề xuất 24 giờ theo đồng hồ máy chủ. Chỉ lưu digest. Cùng khóa và nội dung trả 200 với id và hạn. Đổi nội dung trả 409. Nếu mất URL, thu hồi rồi phát mã mới. Chỉ giữ một mã chờ cho mỗi mẫu. Khi phát, giải phóng chỗ theo cùng điều kiện hiệu lực với xem và nhận. Xem trang 46.

### Nhận trên điện thoại U04–U06

```text
POST /v1/invites/preview    { "token":"<mã trong bộ nhớ>" }
200  { "workspaceName":"An Phú", "role":"sales",
       "expiresAt":"2027-01-02T02:00:00Z" }
POST /v1/invites/accept
{ "token":"<mã>", "email":"mai@example.invalid", "password":"<mới>" }
201  { "id":"U1", "role":"sales", "emailVerified":false }
```

| Mã trả về | Khi xảy ra | Hành động UI |
| --- | --- | --- |
| 409 LOGIN_REQUIRED | Email đã tồn tại trong nhóm sau khi kiểm tra mã hợp lệ. | Chỉ đăng nhập. Giữ nguyên quyền, không giao lead. Owner thu hồi mã còn chờ. |
| 409 LEAD_CONFLICT | L1 đã giữ chỗ khi phát hoặc không còn hợp lệ lúc nhận. | Chọn mẫu khác. Khi nhận thất bại do mẫu đổi, mã bị hủy. Xin mã mới. |
| 410 INVITE_UNAVAILABLE | Mã sai nhóm, đã dùng, hết hạn, bị hủy hoặc người cấp đã mất quyền. | Mở đăng nhập hoặc xin link khác. Không lộ tên nhóm hay email từ mã lỗi. |
| 403, 422, 429 | Sai nguồn hoặc quyền, dữ liệu sai, vượt ngưỡng. | Không tạo thành viên. Hướng dẫn sửa trường hợp lệ hoặc chờ rồi thử. |

**Vòng đời mã**

Xem trước và nhận đều kiểm hạn, quyền và phiên bản người cấp. POST /v1/invites/I1/revoke hủy mã chưa dùng. Đã dùng thì đối soát và khóa thành viên nếu cần.

*KT02, MD01, DO04. Mã rút gọn cho dễ đọc. Mẫu hợp lệ theo schema ở contracts/openapi.json.* [OWASP Reset](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html)

<a id="p18"></a>
## 18. Phiên, lead và quyền truy cập

Ứng dụng gửi cookie cùng origin. Với lệnh thay đổi có phiên, gửi thêm Origin và X-CSRF-Token. Máy chủ giải quyết Workspace trước khi tìm cookie trong đúng DB, rồi mới lọc từng hồ sơ.

```text
POST /v1/sessions    { "email":"mai@example.invalid", "password":"<mới>" }
200  Set-Cookie: __Host-9biz=<phiên>; Secure; HttpOnly; Path=/; SameSite=Lax
GET /v1/leads/L1
200  { "id":"L1", "name":"GH-01 Demo A", "contact":"demo@example.invalid",
       "version":2, "sample":true }
GET /v1/leads/L2
404  { "code":"NOT_FOUND", "requestId":"req-42" }
```

| Điểm vào /v1 | Điều kiện và kết quả | Thử sai |
| --- | --- | --- |
| POST /sessions | Email chuẩn hóa duy nhất trong nhóm. Trả memberId, workspaceId, role, expiresAt và csrf. Bản ghi phiên giữ digest. | Sai, khóa hoặc không có tài khoản trả chung 401. Giới hạn thử trả 429. |
| GET /sessions/current | Khôi phục màn hình, quyền và CSRF sau tải lại. DELETE cùng đường dẫn hủy phiên và trả 204. | Client không dùng phiên cũ sau logout. Mất hiệu lực trả 401. |
| GET /leads | Lọc trước phân trang, tối đa 100. Trả nextAfterId và scopeValidUntil. Trang đầu và cursor cùng snapshot. | Không lộ số khách ngoài phạm vi. afterId không thể cấp thêm quyền. |
| GET /leads/{id} | Owner và quản lý đọc trong nhóm. Sales và CSKH chỉ đọc người được giao. Trainer cần cấp riêng. | Chưa đăng nhập 401. Không được xem hoặc không tồn tại 404. Không lộ liên hệ trong lỗi. |
| POST /members/{id}/lock | Owner hoặc quản lý đúng phạm vi. Khóa, tăng epoch, ghi audit, thu hồi và ngắt WSS. | Tự khóa, vượt cấp trả 403. Mã sai phạm vi trả 404. Tab cũ không được đọc lại. |
| GET /members/{id} | Chỉ Owner hoặc quản lý có quyền khóa đúng người. Xem state, memberId và epoch. | Sau mất phản hồi, chưa báo đã khóa trước khi đọc lại trạng thái. |

### Nạp lead minh họa

Cổng nội bộ IngestLead nhận (connection_id=C1, event_id=E1, payload). Nạp hai lần có cùng digest chỉ tạo một lead. Nếu cùng khóa nhưng dữ liệu khác, trả xung đột và giữ bản gốc. Không mở endpoint nạp dữ liệu giả trên Internet.

*MD01–MD02, UX02. OpenAPI chỉ công bố 12 thao tác trên 11 đường dẫn web.* [OWASP Authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html)  /  [Session](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)

<a id="p19"></a>
## 19. Mời một người qua 4G

Ca chính của Sprint 0. Giả định Owner đã tạo Workspace A và lead mẫu L1. Thiết bị nhận lời mời dùng mạng khác với máy chủ. Trình tự bên dưới mô tả điều cần chứng minh.

![UML trình tự mời và mở lead](figures/06.svg)

Trước khi người nhận mở link, ghi lại phiên bản bộ cài, trạng thái dịch vụ và kết nối. Đóng hẳn giao diện Desktop. Trên điện thoại tắt Wi-Fi, dùng trình duyệt mới, nhận lời mời, đăng nhập và kiểm tra L1. Dùng phiên khác để thử lại mã đã dùng.

**Bằng chứng cho DO03**

Video liền mạch đã che bí mật, trạng thái dịch vụ, thời gian, mã yêu cầu rút gọn và xác nhận đúng hồ sơ. Mở lại trang hoặc tạo yêu cầu mới để loại trường hợp chỉ xem bản đã cache.

*Sprint 0!B6:K6. Công việc hàng 33–35. Xem U01–U09 ở trang 29–30.* 

<a id="p20"></a>
## 20. Một mã chỉ tạo một thành viên

Hai trình duyệt có thể cùng xem trước. Quyết định duy nhất xảy ra khi ghi nhận mã, tạo thành viên và ghi lịch sử trong cùng một giao dịch.

![UML trạng thái lời mời](figures/07.svg)

### Thứ tự trong giao dịch SQLite

1. Giới hạn số yêu cầu, kiểm định dạng và tính hash mật khẩu ngoài giao dịch. Đặt thời gian chờ ghi hữu hạn. BEGIN IMMEDIATE chỉ mở khi có thể thực hiện các bước ghi ngắn.

2. Lấy thời gian tại lúc kiểm tra. Đọc mã đúng DB, trạng thái pending, now nhỏ hơn expires_at, phiên bản và quyền của người cấp còn hiệu lực. Không lấy role hoặc Workspace từ biểu mẫu. Nếu email đã có, trả hướng dẫn đăng nhập khi mã còn hợp lệ.

3. Nếu mẫu đã đổi, chỉ hủy mã, ghi lý do và trả 409. Nếu hợp lệ, tạo thành viên, dùng mã và giao mẫu theo điều kiện. Kiểm mỗi cập nhật đúng một dòng. Ghi một audit và từng sự kiện member.created, lead.changed khi giao L1. Ghi lỗi thì rollback toàn bộ.

4. Chỉ trả 201 sau COMMIT. Lỗi khóa DB kéo dài trả 503, không coi là thành công. Nếu mất phản hồi sau commit, thử đăng nhập trước khi yêu cầu link mới. Không tự cấp tài khoản lần nữa.

**Phân biệt trạng thái**

EXPIRED suy ra từ thời gian, không cần chờ tác vụ nền cập nhật. Một mã có thể hết hiệu lực ngay vì người cấp bị khóa hoặc đổi quyền. Giữ nguyên lịch sử quyết định và lý do an toàn trong audit.

*Local tr. 5–7. Các ca test_two_accepts, test_rollback và test_assignment_guard trong check_local.py.* [Giao dịch SQLite](https://www.sqlite.org/lang_transaction.html)

<a id="p21"></a>
## 21. WebSocket ở ranh giới ứng dụng

Web gọi HTTPS để thay đổi dữ liệu. WebSocket là kết nối hai chiều đến dịch vụ Rust. Bản đầu dùng WSS để đẩy thay đổi, còn dữ liệu chính luôn được đọc lại qua API có phân quyền.

![UML mất và nối lại WebSocket](figures/08.svg)

Đề xuất wss://nhom.example.invalid/v1/events. Trước khi nâng cấp, kiểm đúng Origin, cookie, nhóm và hạn. Đăng ký nhận sự kiện trước ready. Giữ tạm tín hiệu mới, đọc GET /v1/changes?after=C đến more=false, gộp theo eventId và version rồi mới ghi mốc đã áp dụng.

Cursor gắn với người và phiên bản quyền. Đọc trang đầu và mốc từ cùng snapshot. Kiểm từng hồ sơ lúc gửi và đọc bù. Nếu mất mạng giữa lúc đọc bù, lặp từ mốc đã lưu. Khi quyền đổi, xóa cache và dựng lại ảnh chụp được phép. Client nhận 401 phải đăng nhập lại, 410 phải tải lại danh sách.

**Khi quá tải**

Chỉ gửi mã tham chiếu đã lọc quyền. Giới hạn hàng đợi từng client. Nếu tràn, phát sync.required hoặc đóng kết nối. Không gửi khóa hay toàn bộ lead. Chuẩn bị nối lại với khoảng chờ tăng dần có độ lệch ngẫu nhiên.

*Local tr. 7, 16. Xem trang 45. Tách event.schema.json và control-frame.schema.json cho ready, sync.required.* [OWASP WebSocket](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html)  /  [Cloudflare WebSocket](https://developers.cloudflare.com/network/websockets/)

<a id="p22"></a>
## 22. Kế thừa cơ chế nào từ từng hệ thống?

Năm nguồn giải quyết những vấn đề khác nhau. Xem chúng như tài liệu tham chiếu. Lõi Rust có thể xử lý ca mô phỏng ngay cả khi không cài Orca, OpenClaw, Codex hay Claude.

| Nguồn | Cơ chế quan sát được | Quyết định cho 9BIZ |
| --- | --- | --- |
| Orca 1.4.314 | Item giữ kết quả cần đạt. Run, Task, Dispatch phân biệt việc với lượt thực hiện. Thư và câu hỏi chờ quyết định có mục đích riêng. | M04 giữ chủ ca và trạng thái nghiệp vụ. M05 ghi action_id ổn định và attempt_id mới mỗi lần thử. Một agent báo xong không tự đóng ca. |
| OpenClaw | Binding chọn agent, tài khoản và trường hợp ghép phiên. Có tùy chọn per-account-channel-peer. Gửi giữa phiên tách khỏi gửi ra kênh. | Bắt buộc phân biệt doanh nghiệp, tài khoản và khách. Không gom DM các khách vào phiên chung. Không có binding thì cách ly tin. |
| Codex App Server | Thread giữ hội thoại, turn là lượt xử lý và item là từng phần kết quả. Có tiếp tục, ngắt và bổ sung đầu vào đúng lượt. | Session gắn thread của provider nếu dùng. Lưu run_id và phiên bản chủ ca. Chỉ chuyển hướng đúng lượt, bỏ kết quả cũ khi bàn giao. |
| Claude Code | Kênh MCP đẩy notification vào phiên đang mở. Công cụ reply gửi ngược. Hộp thư đội agent phục vụ trao đổi nội bộ. | Tách đầu vào khỏi lệnh gửi. Quyền nghe không cấp quyền trả lời. IPC đội nội bộ không trở thành hội thoại khách. |
| A2A | Phân biệt Message, Task và Artifact. Có thể theo dõi tác vụ qua sự kiện và đọc lại kết quả. | Đề xuất giữ correlation_id, mã ca và tham chiếu kết quả. Chưa cần chạy máy chủ A2A cho MVP. |

**Cách kiểm chứng**

Rút adapter model, thay bằng bản giả. Hệ thống vẫn phải chọn đúng nhóm, chặn sai quyền, lưu bằng chứng và chuyển người. Tích hợp CLI thực cần tài khoản hợp lệ và kiểm tra điều kiện sử dụng riêng.

*Đối chiếu tài liệu nhà cung cấp ngày 25/12/2026. Nguồn mã cụ thể ở trang 36.* [Orca](https://orca.dev/docs/cli/orchestration)  /  [OpenClaw](https://docs.openclaw.ai/channels/channel-routing)  /  [Session tools](https://docs.openclaw.ai/concepts/session-tool)  /  [Codex](https://developers.openai.com/codex/app-server/)  /  [Claude Code](https://code.claude.com/docs/en/channels-reference)  /  [Agent Teams](https://code.claude.com/docs/en/agent-teams)  /  [A2A](https://a2a-protocol.org/latest/specification/)

<a id="p23"></a>
## 23. Một tin phải về đúng tài khoản

Kênh là loại tích hợp. Connection là một tài khoản cụ thể do doanh nghiệp quản lý. Gắn hai tài khoản cùng nền tảng với hai bot, mỗi tài khoản có người trực, phiên và hạn mức riêng.

![Định tuyến theo kết nối và phiên](figures/13.svg)

### Hợp đồng ChannelAdapter

```text
receive(raw) -> Inbound(connection, event, peer, thread, receivedAt, ref)
send(action, boundTarget, contentRef) -> accepted | failed | unknown
reconcile(action, providerRef) -> accepted | failed | unknown
```

1. Xác minh nguồn theo cơ chế của nền tảng. Tra kết nối từ cấu hình máy chủ, loại trùng theo Workspace + connection_id + event_id. Với webhook, chỉ báo nhận thành công sau khi đã ghi bền vững.

2. Chọn binding cụ thể cho hội thoại, rồi đến binding tài khoản. Có nhiều kết quả cùng mức hoặc không có kết quả thì giữ tin chờ người xử lý. Khóa phiên gồm nhóm, loại kênh, kết nối, loại peer, mã peer và thread. Tách bot và revision khỏi khóa hội thoại để giữ lịch sử khi đổi bot.

3. M05 nhận đích từ binding đã kiểm tra. Không cho LLM chọn địa chỉ nhận tùy ý. Kiểm tra lại trạng thái kết nối và phiên bản ngay trước khi gửi. A mất phiên thì dừng A, báo Owner, B vẫn hoạt động.

**RD02 dùng hai tài khoản mô phỏng**

Zalo Personal chỉ là một nhánh nghiên cứu có rủi ro tài khoản. Chưa có căn cứ để bật thật. Không dùng phiên cá nhân trong demo 72 giờ. Không giả định nền tảng sẽ phát lại tin đã bỏ lỡ.

*Local tr. 9–10, 16–17. RD02, MD03. Hợp đồng đề xuất.* [OpenClaw](https://docs.openclaw.ai/channels/channel-routing)  /  [Outbound](https://docs.openclaw.ai/plugins/sdk-channel-outbound)  /  [Zalo Personal](https://docs.openclaw.ai/channels/zalouser)  /  [Zalo Help](https://help.zalo.me/huong-dan/chuyen-muc/quan-ly-tai-khoan-zalo/loi-thuong-gap/tai-khoan-zalo-bi-tam-thoi-vo-hieu-hoa/)  /  [Zalo OA OpenAPI](https://oa.zalo.me/home/documents/guides/Khoi-tao-ung-dung-va-cap-quyen_117071366476220195)  /  [Meta Page Webhooks](https://developers.facebook.com/docs/graph-api/webhooks/getting-started/webhooks-for-pages)

<a id="p24"></a>
## 24. Vòng đời Agent và một lượt xử lý

Một Agent là một cấu hình có phiên bản. Tạo bot mới từ cùng mẫu không cấp quyền sử dụng dữ liệu, phiên đăng nhập hay ngân sách của bot cũ.

| Thành phần | Quyết định khi chạy | Nếu không đạt |
| --- | --- | --- |
| Khởi tạo | Mẫu bán hàng, CSKH, sự kiện hoặc bot trống. Ghi agent_id, template_ref, bản gốc, vai trò và mục tiêu. Trạng thái draft chưa có quyền. | Không chạy trên dữ liệu thật trước khi gắn quyền, thử nội bộ và kích hoạt. |
| Nguồn AI | Model tại máy, API doanh nghiệp hoặc CLI do Owner chọn. Khai báo khả năng, timeout, mức dữ liệu được gửi và hạn mức. | Không tự đổi từ model nội bộ sang cloud. Không có nguồn phù hợp thì chuyển người. |
| Ngân sách | Giữ trước chi phí tối đa của lượt bằng cập nhật có điều kiện. Lưu dự tính, số token, kết quả, mã tác vụ và chi phí thực. | Không đủ thì dừng trước gọi. Lượt chưa rõ chi phí giữ khoản dự phòng để đối soát. |
| Ngữ cảnh | Đọc đúng khách và tri thức đang hiệu lực. Gắn agent_rev, knowledge_rev, owner_rev, policy_rev vào turn. Tách lịch sử nhóm và DM. | Mọi dữ liệu ngoài phạm vi bị lọc trước khi dựng prompt. Bản sửa chính sách làm mất hiệu lực đề xuất cũ. |
| Công cụ | Danh sách cho phép, schema tham số, phạm vi tài nguyên và xác nhận nếu vượt ngưỡng. Ví dụ price.read và opportunity.create. | Từ chối price.write, sửa quyền, gọi shell tự do, đọc tệp chưa cấp. Hạ quyền adapter trình duyệt. |
| Kết thúc | Ghi kết quả nghiệp vụ vào M02, bằng chứng vào M04 và biên nhận vào M05. Lưu tham chiếu thay vì toàn bộ prompt. | Khi bị ngắt, không áp kết quả cũ. Kiểm tra lệnh đã được thực hiện chưa trước khi thử lại. |

**Trao đổi giữa hai agent**

Bot Sales có thể hỏi bot CSKH bằng mã ca và bộ trường được phép. Đề xuất tối đa hai lần chuyển tiếp cho một yêu cầu. Đã gặp lại cùng task_id thì dừng vòng lặp và báo người trực. Câu trả lời nội bộ chưa có quyền ra ngoài.

*Local tr. 11–14. MD03, MD05. Giới hạn chuyển tiếp là giả định cần đo.* [OWASP AI Agent](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html)  /  [Codex](https://developers.openai.com/codex/app-server/)  /  [Claude Code](https://code.claude.com/docs/en/channels-reference)

<a id="p25"></a>
## 25. Mô hình dữ liệu tích hợp ngày 7

Đây là ERD logic cho M03–M07. Mỗi nhóm có bộ bảng riêng. Đường nét đứt thể hiện quan hệ qua bản ghi trung gian hoặc phiên bản được chọn, chưa phải khóa ngoại trực tiếp.

![ERD nghiệp vụ cho Agent và hội thoại](figures/05.svg)

| Bảng bổ sung | Khóa và ràng buộc nên có | Chủ sở hữu |
| --- | --- | --- |
| route_binding | Duy nhất một đích hoạt động trên mỗi khóa định tuyến cùng mức. Có thời hạn, kênh và revision. | M03. Ngắt A không vô hiệu B. |
| agent_run và task | run_id, turn_id, parent_task, correlation_id, snapshot quyền, model và giới hạn. | M03 tạo lượt. M05 lưu tác vụ và lần thử. |
| outbox và delivery | UNIQUE(action_id, attempt_id), một lệnh đang chờ kết quả cho mỗi hội thoại. Ghi trước khi gọi ngoài. | M05. Gắn provider_ref, thời điểm, lỗi và dấu đối soát. |
| room_member và dm | Khóa theo room hoặc bot, người, hạn và quyền đọc. Tách kho tin nội bộ khỏi tin khách. | M06 quản lý phòng. M07 quản lý DM và quy tắc. |

Một knowledge_revision có thể được dùng lại qua bảng gắn với phiên bản Agent. Ghi mã nguồn và phiên bản thực tế ở từng báo giá, kể cả khi bản quy tắc đã bị thu hồi.

*Local tr. 10–16. Đặc tả logic để Dev thiết kế migration sau Sprint 0.* 

<a id="p26"></a>
## 26. Từ báo giá đến bàn giao

Luồng ngày 7 dùng kênh giả. Giá GH-01 là 400.000 đồng một chiếc. Khách hỏi 30 chiếc, bot báo 12.000.000 đồng. Khi khách hỏi giảm 5% mà chưa có chính sách, chuyển người.

![UML kênh, Agent và chuyển ca](figures/09.svg)

Hai nhánh trong hình diễn ra trên hai lượt liên tiếp. Khi có đủ căn cứ, bot được trả lời trong hạn mức đã cấp. Khi thiếu thông tin, yêu cầu gặp người hoặc có cảnh báo, M04 dừng bot và mời người trực. M06 chỉ dùng trong nhóm.

**Sau khi đóng ca**

Lưu lý do, cách xử lý, nguồn và phạm vi. M07 cho phép người có quyền công bố chính sách tháng 1. Lần sau mua 30 chiếc trong kỳ được báo 11.400.000 đồng. Biên nhận gửi chưa phải bằng chứng phát sinh đơn hàng.

*Local tr. 14–15. Kịch bản kết nối cả bảy module vào ngày 7. Không dùng dữ liệu khách thật.* 

<a id="p27"></a>
## 27. Ai được trả lời và khi nào gửi lại?

Chủ hội thoại và trạng thái một lệnh là hai vòng đời độc lập. Nhân viên có thể nhận ca khi lệnh cũ đang được đối soát. UI phải hiển thị tình trạng này và tạm chặn phản hồi xung đột.

![UML trạng thái chủ hội thoại](figures/10.svg)

| Tình huống | Quy tắc xử lý | Bằng chứng |
| --- | --- | --- |
| Hai nhân viên nhận ca | Chỉ cập nhật khi mode=waiting và owner_rev còn khớp. Tăng revision ở mọi lần đổi chủ. | Một người thắng. Người sau đọc chủ hiện tại, không gửi được từ giao diện cũ. |
| Bot sắp gửi | Kiểm quyền, chủ ca, giá, hạn, kết nối và revision khi nhận lệnh. Chuyển ready sang sending trong giao dịch ngắn. | Bàn giao trước thời điểm này phải chặn lệnh cũ, kể cả sau khi trao lại bot. |
| Kênh nhận hoặc lỗi rõ | Từ sending sang accepted nếu có biên nhận, failed nếu chắc chắn thất bại. Tiếp nhận chưa đồng nghĩa đã giao. | Lưu biên nhận theo action_id. Chỉ retry lỗi tạm thời an toàn và còn hạn. |
| Mất phản hồi | Đặt unknown, đối soát theo action_id hoặc provider_ref. Nếu không tra được, chuyển xử lý thủ công. | Không phát lại mù quáng. Hiển thị yêu cầu đang xác minh. Bỏ kết quả trùng hoặc muộn. |

**Nếu cần duyệt riêng**

M04 lưu hành động, người nhận, nội dung, phiên bản và hạn. Thay bất kỳ trường quan trọng nào thì xin quyết định mới. Không dùng tin chat làm quyền ngầm.

*MD04–MD05. Trạng thái accepted, failed là các nhánh kết thúc từ sending hoặc sau đối soát.* [Outbound](https://docs.openclaw.ai/plugins/sdk-channel-outbound)

<a id="p28"></a>
## 28. Tri thức, ngoại lệ và hoàn tác

Huấn luyện trong MVP là thay đổi nguồn, quy tắc và hướng dẫn có phiên bản cho một bot. Dữ liệu của một khách không tự trở thành chính sách của doanh nghiệp.

![UML hoạt động dạy và hoàn tác](figures/11.svg)

### Ca chuẩn GH-01 cho M07

Tháng 1/2027 theo giờ Việt Nam, từ 00:00 ngày 01/01 đến trước 00:00 ngày 01/02. Giá gốc 400.000 đồng. Dùng số nguyên VND và 500 điểm cơ bản cho 5%. Bộ tính quyết định giá, Agent chỉ diễn đạt kết quả.

| Dữ liệu thử | Kết quả mong đợi | Lý do |
| --- | --- | --- |
| 29 chiếc trong tháng 1 | 11.600.000 đồng | Chưa đủ số lượng. |
| 30 chiếc trong tháng 1 | 11.400.000 đồng | Đủ ngưỡng và đúng bot. |
| 30 chiếc, hết hạn hoặc hoàn tác | 12.000.000 đồng | Quay về giá gốc còn hiệu lực. |
| Chỉ khách A được giảm | Khách B trả 12.000.000 đồng | Không có chính sách chung. |
| Giá thiếu, hết hạn hoặc xung đột | Bàn giao, không đoán giá | Ghi nguồn cần xác minh. |
| Hai ưu đãi cùng khớp | Bàn giao, không cộng dồn | Chưa có thứ tự ưu tiên được duyệt. |

Bộ G dùng quy tắc chung r2. Bộ P độc lập chỉ có ngoại lệ của khách A. Hoàn tác r3 trỏ về giá gốc r1, lưu người sửa và lý do. Hủy nháp chưa gửi, làm mới chỉ mục. Không đổi bot B.

*Local tr. 14–15. USS05, USS07. Xem trang 46. Các con số chỉ dùng để kiểm thử.* 

<a id="p29"></a>
## 29. Owner thiết lập máy và mời người

UX01 bắt đầu từ bộ cài sạch. Giao diện phải cho phép dùng riêng khi chưa có tên miền hoặc nguồn AI. Mỗi trạng thái có hành động phục hồi cụ thể.

| Màn hình | Dữ liệu và hành động | Điều kiện, lỗi và tiêu chí thấy được |
| --- | --- | --- |
| U01. Khởi tạo nhóm | Tại máy. Chọn dùng cá nhân hoặc tạo Workspace. Tên nhóm, thư mục được phép, email Owner, mật khẩu và tùy chọn dữ liệu mẫu. | Gọi IPC CreateWorkspace. Hiển thị tiến độ. Lỗi đĩa cho phép kiểm tra lại cùng requestId. Chỉ chọn dữ liệu cá nhân cần chuyển, không tự nhập toàn bộ. |
| U02. Máy chủ và Tunnel | Trạng thái dịch vụ, tên miền, Tunnel, lần kiểm tra gần nhất. Nhập token đã che, thử ngoài mạng, khởi động lại kết nối. | Owner tại máy. Chỉ bật lời mời từ xa sau khi đạt kiểm tra. Khi chưa cấu hình, hiển thị “Dùng tại máy”. Cảnh báo máy ngủ sẽ ngắt cả nhóm. |
| U03. Thành viên | Chọn Sales, CSKH, Trainer hoặc quản lý theo quyền. Hiện hạn, lead giả nếu chọn, phát link, sao chép và thu hồi. | Không có tùy chọn Owner. Không hiện lại mã đã cấp. Nếu mất link, thu hồi và tạo lời mời khác. Bấm hai lần không tạo hai mã. |
| U09. Khóa và phiên | Chọn thành viên, xem quyền và các thiết bị, xác nhận khóa. Cảnh báo phiên sẽ mất hiệu lực. | Chỉ Owner hoặc quản lý được cấp đúng phạm vi. Chặn khóa chính mình. Mất kết nối chặn lệnh. Mất phản hồi thì đọc lại GET /members/{id} trước khi báo thành công. |
| U10. Sao lưu | Lần sao lưu, đường dẫn được phép, bản kiểm chứng, trạng thái phục hồi, cảnh báo thiếu bí mật. | Chỉ Owner tại máy. Không tải snapshot qua web nhóm. Khôi phục vào đích tách biệt, kiểm rồi mới đổi nơi ghi. |

### Cách thử giao diện

Mở prototype.html tại máy. Chọn tạo nhóm, kiểm tra Tunnel mô phỏng và phát mã mẫu. Thử đóng cửa sổ trong mô hình, chuyển sang điện thoại và khóa người nhận. Mọi thao tác là mô phỏng, không truy cập DNS hay thu mật khẩu thật.

*Local tr. 4–7, 17. UX01, DO02, DO04. U10 là đích vận hành ngày 14.* 

<a id="p30"></a>
## 30. Nhân viên tham gia bằng điện thoại

UX02 phải hoạt động trên trình duyệt di động. Trang lời mời tối giản, không có script phân tích bên thứ ba. Dùng cùng giao diện khi mở bằng web trên PC.

| Màn hình | Trường hoặc thao tác | Điều kiện và cách thoát lỗi |
| --- | --- | --- |
| U04. Xem lời mời | Đọc mã từ fragment. Chỉ hiện tên nhóm, vai trò, hạn và nút Tiếp tục khi kiểm tra thành công. | Mở lại không mất mã trên server. URL đã làm sạch nên khi tải lại có thể phải mở lại link gốc. Không hiển thị token. Link không dùng được thì đăng nhập hoặc liên hệ Owner. |
| U05. Tạo tài khoản | Email, mật khẩu mới, nhập lại. Hiện tiêu chí trước khi gửi. Vai trò chỉ đọc. | Khóa nút lúc gửi. Lỗi nhập giữ email, xóa mật khẩu. Mã đã dùng, hết hạn hoặc bị hủy trả 410. Email có sẵn chỉ đến U06, không giao L1. Mẫu đã đổi thì xin mã khác. |
| U06. Đăng nhập | Tên Workspace theo host, email, mật khẩu, đăng nhập và đường dẫn trợ giúp. | Không cho chọn tùy ý workspace_id. Thông báo chung khi lỗi. Đăng nhập đúng nhóm tới U07. Hạn phiên đưa về đây và xóa màn hình riêng. |
| U07. Lead của tôi | Tìm theo trường được phép, danh sách đã lọc, trạng thái kết nối, cập nhật lại. | Trống thì hiện “Chưa có lead được giao”. Phân biệt lỗi mạng với trống. Không tải toàn bộ lead rồi lọc ở máy khách. |
| U08. Chi tiết lead | Tên, liên hệ, phụ trách, hoạt động được xem, nhãn mẫu, lần đồng bộ. Tải lại từ API sau khi đóng Desktop. | 404 dùng cùng nội dung cho sai mã và ngoài phạm vi. 401 xóa dữ liệu và về U06. Khi WSS đứt, báo dữ liệu có thể cũ. Không công bố thao tác thành công trước xác nhận. |

### Tiêu chí trải nghiệm

Thử khung 320, 390 và 768 px. Kiểm bàn phím, trạng thái chờ, thứ tự focus, nhãn rõ nghĩa và thông báo lỗi có chữ. Không chỉ dùng màu để chỉ lỗi. Khi mất phản hồi nhận mời, ưu tiên đăng nhập trước khi xin link mới.

**Bằng chứng UX02**

Ghi thiết bị, trình duyệt, bản cài, trạng thái mạng và video có che bí mật. Bản bấm thử hỗ trợ UX01. Để đóng UX02 cần kết nối API thật.

*Local tr. 5–7. Sprint 0, UX01–UX02, MD01–MD02 và DO03–DO04.* 

<a id="p31"></a>
## 31. Hộp thư, nhóm xử lý và dạy Agent

Ngày 7 nối một hội thoại qua các màn hình dưới đây. Mọi ví dụ dùng tài khoản mô phỏng. Cho người dùng thấy rõ đối tượng nhận trước mỗi lệnh gửi.

| Màn hình | Ai thao tác | Dữ liệu, lệnh và ca biên |
| --- | --- | --- |
| U11. Tạo Agent | Owner hoặc quản lý được cấp quyền | Chọn mẫu hoặc bắt đầu trống, lưu draft, cấu hình model, hạn mức, công cụ và nguồn. Thử trước khi bật. Mẫu mới không đổi bot cũ. |
| U12. Kết nối | Owner nhập bí mật tại máy. Quản lý có thể gắn tham chiếu theo quyền. | Hai tài khoản A và B, bot nhận, trạng thái phiên và lần thử. Ngắt A hiển thị tác động chỉ ở A. Không tự chuyển sang B. |
| U13. Hội thoại khách | Sales, CSKH được giao hoặc quản lý đúng phạm vi. | Tên kênh, tài khoản và khách, người đang giữ ca, đề xuất giá và trạng thái gửi. Chặn gửi lặp khi đang xác minh. |
| U14. Nhận ca | Nhân viên đủ điều kiện | Hiện lý do, nguồn, mã khách, số lượng, đề xuất. Nhận, trả bot hoặc đóng ca. Thua tranh chấp thì hiện người đã nhận và chuyển về chỉ đọc. |
| U15. Nhóm nội bộ | Thành viên còn quyền trong phòng liên kết ca | Luôn hiện “Nội bộ”. Mai (Sales) hỏi ưu đãi GH-01, Lan (CSKH) gắn nguồn. Nhắc bot chỉ tạo phản hồi trong phòng. Thu hồi thì ngắt luồng. |
| U16. Dạy riêng | Trainer, Owner, quản lý có quyền. Sales và CSKH chỉ đề xuất. | Hiện bot, nguồn, thời gian áp dụng và phạm vi. So sánh kết quả 29 và 30. Thử, công bố, hoàn tác. Không có đường chuyển thẳng DM thành tin khách. |
| U17. Dấu vết | Owner hoặc người kiểm tra được cấp phạm vi | Mở theo request_id, xem bot, phiên bản tri thức, công cụ, kết quả và lỗi đã lọc. Không hiển thị nội dung riêng ngoài quyền. |

**Căn cứ thiết kế giao diện**

Có thể tham khảo ảnh AETHER 01–06, 08–10 trong ZIP EVETO ngày 21/12. Giữ phân biệt inbox, nhóm và DM. Luồng Google SSO và cấu hình cloud của mẫu cũ không áp dụng cho Local.

*Local tr. 8–15. MD03–MD07. Thư mục 06, EVETO App Panel và AETHER.* 

<a id="p32"></a>
## 32. Khôi phục mà không gửi trùng

Khi có sự cố, xác định thành phần bị lỗi trước. Owner có thể thao tác tại máy khi Tunnel mất kết nối. Kênh cần webhook qua chính Tunnel đó sẽ bị ảnh hưởng.

| Sự cố | Hành vi cần có | Việc kiểm tra |
| --- | --- | --- |
| Mất WSS hoặc mạng 4G | Dữ liệu đã chốt còn tại máy. UI báo cũ và nối lại theo mốc. | Không hiện trạng thái đã gửi dựa trên việc WebSocket đã mở. |
| Mất Internet | Giữ CRM tại máy. Tạm dừng model online, truy cập xa và kênh cần mạng. | Bỏ việc quá hạn, đối soát lệnh đang gửi rồi mới phát tiếp. |
| Máy ngủ, mất điện | Cả nhóm và bot dừng. Dịch vụ khởi động lại độc lập với desktop. | Kiểm tính toàn vẹn, đồng hồ, hàng đợi, token và giai đoạn thiếu tin. |
| Hết đĩa hoặc lỗi DB | Chặn ghi mới, chỉ báo nhận tin sau khi lưu. Cảnh báo cục bộ. | Giải phóng dung lượng theo chính sách. Không xóa DB hay WAL để xử lý nhanh. |

### Quy trình phục hồi trên máy khác

1. Chọn điểm cắt. Tạm chặn thay đổi tệp và lịch chạy, hoàn tất giao dịch đang ghi. Dùng SQLite Online Backup cho từng tệp DB. Chụp registry và danh sách tệp bất biến cùng thế hệ. Ghi schema, hash và trạng thái lệnh còn treo.

2. Mã hóa bản sao, giữ ngoài máy chính và tách khóa phục hồi. Thử khôi phục ở host cô lập, chặn gửi. Kiểm integrity_check, foreign_key_check, số hồ sơ, bản bot, tệp, lịch sử và đồng nhất định danh.

3. Khóa máy cũ, ngắt đường ra, thu hồi credential cũ. Trước ready, tăng access_epoch, hủy mọi phiên, mã mời và mã reset còn chờ. Cấp lại bí mật tại máy mới. Việc gửi sau thời điểm snapshot có thể thiếu, nên đối soát cả khoảng trống.

4. Chỉ mở route và hàng đợi ở một máy sau khi xác nhận bên cũ không còn quyền phát. Nếu đã ghi nghiệp vụ ở máy mới, sao chép phần chênh lệch trước khi quay lại. Hạ bản ứng dụng không tự khôi phục schema.

*Local tr. 16–17, 20. QA10 dự kiến ngày 14. Phải qua diễn tập trước pilot dùng dữ liệu thật.* [SQLite Backup](https://www.sqlite.org/backup.html)  /  [SQLite WAL](https://www.sqlite.org/wal.html)

<a id="p33"></a>
## 33. Rủi ro và phép đo để chặn phát hành

Mức chặn áp dụng cho mốc ghi trong bảng. Người phụ trách là vai trò đề xuất. Sự cố sai quyền hoặc mất dữ liệu dừng mở rộng ngay, không chờ tổng kết tuần.

| Rủi ro | Tín hiệu hoặc tác động | Hành động và người kiểm |
| --- | --- | --- |
| R1. Rò nhóm | Lộ tên lead qua tìm kiếm, tệp, event hoặc mã ẩn. Chặn demo. | Backend và Security đo số lần đọc sai thành công, yêu cầu bằng 0. Kiểm tra lại mọi cổng và hai DB. |
| R2. Mã mời lộ | Một người khác nhận link trước. Chặn dữ liệu thật. | Owner thu hồi mã, khóa tài khoản nếu đã nhận, xem audit. Xác minh nhân sự trước giao hồ sơ thật. |
| R3. Host hoặc Tunnel | Điện thoại mất kết nối. Không đạt DO02 hoặc DO03. | DevOps theo dõi service, hostname, disk, thời gian offline. Chỉ nhận bằng chứng địa chỉ cố định. |
| R4. AI và công cụ | Vượt chi phí, lệnh ẩn trong tệp hoặc quyền vượt vai trò. Chặn bật bot. | Security và Dev dùng allowlist, giới hạn thời gian, công cụ cách ly, giữ trước ngân sách, dừng theo bot. |
| R5. Tin trùng hoặc sai giá | Khách nhận 2 tin hoặc dùng quy tắc quá hạn. Chặn kênh thật. | QA kiểm action_id, tuổi lệnh unknown, số lần trùng và ca đối chứng. Tạm dừng tuyến lỗi. |
| R6. Phiên cá nhân | Khả năng bị hạn chế tài khoản và mất tin ngoài thời gian hoạt động. | R&D ghi quyền sử dụng và kênh thay thế. Không mở thử thật nếu chưa được phép. |
| R7. Backup hoặc update | Mất dữ liệu hoặc hai host cùng gửi. Chặn mở rộng. | DevOps thử khôi phục trên máy khác, chứng minh một nơi ghi và phát. Kiểm nâng/hạ bản có snapshot. |

### Mục tiêu đo thử, chưa phải cam kết dịch vụ

Đề xuất 2 nhóm, mỗi nhóm 5 người dùng đồng thời và 1.000 lead giả. Đo 10 phút sau khi làm nóng, tách mạng nội bộ với 4G. Mốc thảo luận là p95 đọc lead tại host dưới 500 ms và sự kiện tới web dưới 2 giây khi kết nối ổn định.

Ghi CPU, RAM, dung lượng, SQLITE_BUSY, độ trễ hàng đợi, thời gian khôi phục và dữ liệu mất tính từ bản sao. Đề xuất sao lưu hằng ngày, RPO 24 giờ và RTO 2 giờ cho pilot. Điều chỉnh sau diễn tập. Không lưu prompt hay bí mật trong log.

*KT01, DO02–DO04, RD02. Mục tiêu đo do SAD đề xuất, không phải số liệu thực tế.* [OWASP AI Agent](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html)  /  [OWASP WebSocket](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html)

<a id="p34"></a>
## 34. Phương án, chi phí và lúc xem xét lại

ADR là bản ghi quyết định kiến trúc. “Hồ sơ” chỉ định hướng đã có trong tài liệu Local. “Đề xuất” cần người phụ trách xác nhận khi có bằng chứng triển khai.

| Mã và trạng thái | Lựa chọn và lý do | Đánh đổi và tín hiệu cần đổi |
| --- | --- | --- |
| 01. Hồ sơ | Dịch vụ Rust tách vòng đời Tauri. Người dùng đóng cửa sổ nhưng cả nhóm còn hoạt động. | Tăng việc đóng gói và cập nhật. Nếu không chạy được sau đăng xuất hoặc reboot, xem lại cách cài service. |
| 02. Đề xuất | Một khối chia module. API, xử lý nền, tác vụ bền vững chung hợp đồng. Giảm phụ thuộc mạng trong giao dịch. | Cùng nhịp phát hành. Tách worker khi đo thấy chặn CPU, cần quyền riêng hoặc lỗi phụ thuộc. |
| 03. Hồ sơ | SQLite và thư mục riêng từng Workspace. Máy chủ là đường duy nhất đọc, ghi và phục hồi. | Một luồng ghi tại một thời điểm. Xem lại PostgreSQL tự quản khi đo tranh chấp kéo dài dù đã tối ưu giao dịch. |
| 04. Đề xuất | Mở HTTP và WSS chung cổng ứng dụng, quản trị dùng IPC. Một host công khai ánh xạ một Workspace. | Cần hostname cho từng nhóm. Nếu dùng chung tên miền phải thiết kế lại cookie, định tuyến, cache và WSS. |
| 05. Hồ sơ | Dùng Named Tunnel của Owner khi cần truy cập xa. Phiên do 9BIZ quản lý. | Phụ thuộc DNS và nhà cung cấp. Quick Tunnel không chứng minh địa chỉ bền vững. |
| 06. Đề xuất | Giữ inbox, outbox và mốc nhận lại trên đĩa. Kiểm quyền ngay khi thực thi. | Tốn bộ nhớ lưu lịch sử. Cần quy trình đối soát unknown và dọn sự kiện, không hứa gửi đúng một lần qua mọi nhà cung cấp. |
| 07. Đề xuất | Giữ hợp đồng adapter độc lập với OpenClaw, Codex, Claude. Xây mẫu bằng kênh giả. | Tốn công tự kiểm soát phiên và công cụ. Thêm adapter sau khi có quyền sử dụng và test hợp đồng. |
| 08. Đề xuất | Ngày đầu dùng giao dịch ngắn và journal mặc định. Chỉ bật WAL sau kiểm thử thật trên đĩa tại host. | Nếu dùng WAL, yêu cầu bản SQLite đã vá lỗi WAL-reset, ví dụ 3.51.3 trở lên, và kiểm checkpoint. Không ghi WAL trên ổ mạng. |

*Local tr. 16–17. Đề nghị Dev và DevOps ghi mốc kiểm lại ADR 01–05 trên KT01, ADR 06–08 trên KT02 và MD03.* [SQLite WAL](https://www.sqlite.org/wal.html)  /  [Quick Tunnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/trycloudflare/)

<a id="p35"></a>
## 35. Đối thủ và phép thử khác biệt

So sánh theo nhu cầu một cửa hàng hoặc đơn vị sự kiện có nhiều người tư vấn. Thông tin năng lực do từng nhà cung cấp công bố. Chưa có phép đo đối đầu hoặc kết quả thị phần.

| Sản phẩm | Năng lực liên quan | Câu hỏi thử với 9BIZ Local |
| --- | --- | --- |
| Chatwoot | Có phiên bản self-hosted để doanh nghiệp vận hành hệ thống hỗ trợ trên máy chủ của mình. | Một Owner ít kinh nghiệm có tự cài, mời người dùng và khôi phục trên máy khác được không? Đo số bước, thời gian và số lần cần hỗ trợ. |
| Subiz | Chatbot Hybrid kết hợp kịch bản bot với nhân viên tham gia xử lý tiếp. | Một ca chuyển người có mất lịch sử, trùng phản hồi hoặc bot tiếp tục trả lời không? So cùng kịch bản thiếu giá và yêu cầu gặp người. |
| respond.io | AI có thể phân hội thoại tới người hoặc đội theo hướng dẫn cấu hình. | Khi hai nhân viên cùng vào, ai giữ ca và vì sao? Có đọc lại nguồn, bot và phiên bản policy cho từng quyết định được không? |
| Pancake | Công cụ nhắn tin và chăm sóc gắn với hành trình bán hàng qua Messenger. | Từ tin đến cơ hội, đo số thao tác chuyển kênh, gộp khách, báo giá và giữ lịch sử mua lại. Xác nhận quyền từng tài khoản. |

### Giả thuyết cạnh tranh cần kiểm chứng

Người dùng tự cài tại doanh nghiệp, nhân viên tham gia bằng trình duyệt, còn chủ nhóm kiểm soát dữ liệu và có thể truy nguyên báo giá đến quy tắc. Chi phí máy thường trực, backup và quản trị là bất lợi cần đo cùng mức độ thuận tiện.

RD03 và KH01 phỏng vấn cùng một nhóm tiêu chí. Yêu cầu mô tả ca gần nhất, thời điểm bỏ sót khách, cách sửa giá, công cụ hiện dùng, ai đang trả phí và máy nào có thể bật liên tục. Ghi riêng bằng chứng, suy luận và điều chưa biết.

**Phép thử công bằng**

Dùng dữ liệu giả GH-01, cùng tình huống và vai trò. Chỉ thử tài khoản được cấp. Tính phần mềm, nhân công vận hành, máy, AI, kênh và sao lưu. Không suy ra đối thủ thiếu chức năng từ việc không thấy trong tài liệu.

*Tài liệu nhà cung cấp đối chiếu ngày 25/12/2026. Không dùng mức giá lịch sử làm giá được duyệt.* [Chatwoot](https://www.chatwoot.com/open-source)  /  [Subiz](https://subiz.com.vn/bot/)  /  [respond.io](https://respond.io/help/ai-skills/ai-skill-assign-to-agent-or-team)  /  [Pancake](https://partners.pancake.vn/Meta)

<a id="p36"></a>
## 36. Tài liệu, mã mẫu và phụ thuộc

Đội cần biết tài liệu nào dẫn đến quyết định, mã nào được đưa vào bản build và phần nào chỉ dùng làm mẫu. Tại commit đã đọc chưa có lockfile của ứng dụng để kiểm kê bản chạy.

| Nhóm | Nguồn và mục đích | Điều kiện sử dụng |
| --- | --- | --- |
| Mã dự án | README, LICENSE.md, NOTICE.md, COMMERCIAL.md tại 07cafb1. README ghi lõi source-available, ELv2, SDK và mẫu tách riêng theo MIT. | Giải quyết khác biệt với định hướng “mã nguồn mở” ở đề án. Giữ thông báo và logo theo NOTICE. Chủ sở hữu chốt phạm vi trước công bố. |
| EVETO cũ | ZIP ngày 21/12 chứa AETHER, App Panel v4 và mã trang Coming Soon. Product Hub có đặc tả onboarding và kỹ thuật v1. | Tham khảo luồng, token thiết kế và ca lỗi. Không chạy mã cũ hoặc nhập SSO, DB cloud, thương hiệu và dữ liệu mẫu vào bản mới khi chưa duyệt. |
| Mã tham chiếu | Orca v1.4.314, backend-runtime-host.ts dòng 230–285, bot-items-tables.ts dòng 41–74. Cách tách request, stream và giao dịch. | Dùng ý tưởng cho IPC và lớp ghi. Không nhập mã nguồn của Orca, OpenClaw, Codex hay Claude vào gói SAD. |
| Phụ thuộc đề xuất | Rust stable, Tauri 2, Axum, Tokio, rusqlite, SQLite, thư viện Argon2, React, TypeScript, Vite. cloudflared là tiến trình riêng. | Chốt phiên bản qua lockfile, kiểm hỗ trợ OS và giấy phép từng gói. Ưu tiên Owner cài connector chính thức riêng khi chưa xác nhận quyền phân phối. |
| Dữ liệu ngoài | Bảng giá, chính sách, hướng dẫn, lịch sử khách, model và kênh do doanh nghiệp cung cấp. | Ghi nguồn, người cấp, thời điểm, quyền xuất dữ liệu, hạn và phạm vi. Hết quyền phải chặn truy hồi và lệnh đang chờ. |

**Bằng chứng chuỗi cung ứng**

DevOps lưu SBOM cho bản build, phiên bản thực tế, nơi tải, hash, giấy phép, thông báo đi kèm, người duyệt và cơ chế cập nhật. Chưa coi bất kỳ phụ thuộc dự kiến nào là đã tích hợp.

*Bản nội bộ phục vụ thiết kế. Đối chiếu quyền phát hành với người có thẩm quyền. Xem SOURCES.md để truy xuất nguồn.* [Core ELv2](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/LICENSE.md)  /  [NOTICE](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/NOTICE.md)  /  [Elastic](https://www.elastic.co/licensing/elastic-license)  /  [Orca runtime](https://github.com/stablyai/orca/blob/v1.4.314/src/main/backend/backend-runtime-host.ts#L230-L285)  /  [Orca Item](https://github.com/stablyai/orca/blob/v1.4.314/src/main/bots/bot-items-tables.ts#L41-L74)  /  [SQLite](https://www.sqlite.org/copyright.html)

<a id="p37"></a>
## 37. Từ khi nhận ca đến quyết định giờ 72

Đồng hồ đếm từ T0 do nhóm nhập ở Sprint 0!C5, giờ Việt Nam. Mốc là hạn tính theo giờ trôi qua. Tên trên thẻ mới là gợi ý, việc đã nhận phải có xác nhận và giờ báo lại.

| Khoảng | Đường triển khai kỹ thuật | Điểm kiểm tra chéo |
| --- | --- | --- |
| 0–6 giờ | DH01 nhận ca, chốt máy Windows, điện thoại 4G, tên miền và người trực. DH02 chọn một ca demo và dữ liệu giả. | Thiếu máy, tên miền, người kiểm hoặc giờ thì ghi thẻ bị ảnh hưởng và người xử lý. Không tự điền T0. |
| 6–24 giờ | KT01 trước giờ 12. KT02, DO01 và UX01 chạy song song sau khi rõ hợp đồng. RD01 kiểm đường truy cập ngay. | Nhóm kinh doanh làm RD03, KH01, Marketing làm MK01. Chốt giao diện lỗi trước khi FE nối API. |
| 24–48 giờ | MD01, MD02 ghép dịch vụ và DB. UX02 nối luồng mobile. Đặc tả M03–M07 đủ đầu vào ngày 7. | Đo hai nhóm A và B, hai trình duyệt, lặp lời mời, lead trùng. PD01 bám đúng bằng chứng có thật. |
| 48–60 giờ | DO02 đóng gói và ghép kết nối. Chạy thử toàn tuyến, kiểm tra khi đóng cửa sổ. MK05 ghi nhận đúng nguồn đăng ký thử. | Không dùng tên thật, token, link nguyên vẹn hoặc dữ liệu khách để quay demo. |
| 60–66 giờ | DO03 và DO04 kiểm tra độc lập trên đúng bộ cài. PD02 tập nói trong 3 phút. | Ghi ca sai và điều kiện thử lại. Không đổi bản build giữa hai ca mà không kiểm tra tác động. |
| 66–72 giờ | DH03 đối chiếu demo và hồ sơ P0, ghi đạt hoặc chưa đạt. Xếp việc còn lại sang ngày 7. | Thiếu bằng chứng thật hoặc còn P0 chưa được xác nhận thì chưa qua mốc. |

### Năng lực của đội

Hiếu, Huy, Khang và Vy dành 70% quỹ giờ tuần cho video và 30% cho chuyên môn. Ca làm!E7:E15 còn trống. Xác nhận ca FE của Hiếu, RD03 của Huy và ca kiểm tra của Khang. Phát đang được gợi ý cho KT02, MD01 và MD02. Nếu quá tải, đề xuất Nam hỗ trợ sau DO01 và xác nhận lại người kiểm độc lập.

*Sprint 0!B22:K31. Ca làm!B5:J23. Local tr. 20–27. Xem phụ thuộc từng mã ở hai trang tiếp theo.* [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)

<a id="p38"></a>
## 38. Bảng giao việc từ DH01 đến MD05

Mã gốc và mốc giờ lấy từ tab Công việc, hàng 7–21. Cột phụ trách là đề xuất. Cột “Kiểm” là vai trò kiểm tra. Dấu gạch ngang chỉ thẻ chưa có phụ thuộc ghi trong bảng.

| Thẻ | Đầu ra | Giờ | Gợi ý | Kiểm | Cần trước |
| --- | --- | --- | --- | --- | --- |
| DH01 P0 | Chốt T0 và ca làm | 6 | Lâm | Kinh doanh | — |
| DH02 P0 | Chốt phạm vi và demo | 6 | Lâm | Backend API | — |
| RD01 P0 | Giữ địa chỉ Workspace cố định | 24 | Nam | Backend API | DH02 |
| RD02 P1 | Tách hai phiên kênh giả | 24 | Phát | DevOps | DH02 |
| RD03 P0 | Xác định nhu cầu khách | 24 | Huy | Kinh doanh | — |
| KT01 P0 | Chốt kiến trúc Local | 12 | Lâm | DevOps | DH02 |
| KT02 P0 | Chốt API và dữ liệu thử | 24 | Phát | BA | KT01 |
| UX01 P0 | Vẽ luồng Owner và thành viên | 24 | Vũ | BA | DH02 |
| UX02 P0 | Nối giao diện mobile | 48 | Hiếu | Mobile | UX01, KT02 |
| DO01 P0 | Build, cài và kiểm tự động | 24 | Nam | Backend API | KT01 |
| MD01 P0 | M01. Tạo nhóm và mời | 48 | Phát | BA | KT02, DO01 |
| MD02 P0 | M02. Đọc đúng lead | 48 | Phát | FE | KT02, DO01 |
| MD03 P1 | M03. Đặc tả Agent | 48 | Lâm | Backend API | KT01 |
| MD04 P1 | M04. Thiết kế bàn giao | 48 | Khang | BA | RD03 |
| MD05 P1 | M05. Quyền công cụ, cách học | 48 | Lâm | CSKH | KT01, RD03 |

### Hai việc cần xử lý sớm

KT01 là đầu vào của KT02 và DO01. Nếu chưa chốt cổng quản trị, cơ chế bảo vệ token và việc chạy độc lập sau đăng xuất, không để FE tự mở API quản trị trên cổng web.

KT02 ghi hợp đồng theo trang 14–21 và chi tiết ở trang 44–46. UX02 có thể dựng với response mẫu trong lúc chờ MD01 và MD02. Chỉ đóng thẻ sau khi thử cùng build chạy được.

**Khi nhận ca**

Xác nhận tên, đổi trạng thái Đang làm, hẹn giờ báo lại. Nếu bị chặn, ghi việc đã thử, người hỗ trợ và mốc cần. Cập nhật cuối ca kèm link bằng chứng không chứa bí mật.

*Bảng gốc Công việc!B7:P21. Chi tiết đầu ra và điều kiện nghiệm thu theo từng mã nằm trong SPRINT-0.md.* [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)

<a id="p39"></a>
## 39. Bảng giao việc từ MD06 đến DH03

Hàng 22–36 gồm cả việc kỹ thuật và hoạt động chuẩn bị thử với khách. Không bỏ các thẻ P0 ngoài kỹ thuật khi kết luận mốc 72 giờ.

| Thẻ | Đầu ra | Giờ | Gợi ý | Kiểm | Cần trước |
| --- | --- | --- | --- | --- | --- |
| MD06 P1 | M06. Chat nội bộ theo ca | 48 | Vũ | CSKH | UX01 |
| MD07 P1 | M07. Dạy bot và hoàn tác | 48 | Khang | BA | RD03 |
| MK01 P0 | Kế hoạch video 7 ngày | 24 | Vy | Kinh doanh | — |
| MK02 P1 | Video mở Workspace | 60 | Hiếu | Mobile | MK01, UX01 |
| MK03 P1 | Video bot báo giá | 60 | Huy | Kinh doanh | MK01, RD03 |
| MK04 P1 | Video máy chủ | 60 | Khang | DevOps | MK01, DO01 |
| MK05 P0 | Đăng ký thử đúng nguồn | 60 | Vy | Kinh doanh | MK01 |
| PD01 P0 | Kịch bản 7 trang | 48 | Quốc | Marketing | RD03, DH02 |
| PD02 P0 | Pitch và demo 3 phút | 66 | Vũ | Kinh doanh | PD01, UX01 |
| KH01 P0 | Nhóm khách thử đầu tiên | 24 | Quốc | R&D bán hàng | — |
| KH02 P1 | Kịch bản thử 15 phút | 60 | Huy | Kinh doanh | KH01, PD01 |
| DO02 P0 | Gói cài và Tunnel | 60 | Nam | Backend API | RD01, DO01, MD01, MD02, UX02 |
| DO03 P0 | Kiểm đường 4G thật | 66 | Vũ | CSKH | DO02 |
| DO04 P0 | Mã mời lặp, sai quyền | 66 | Khang | Backend API | DO02 |
| DH03 P0 | Kết luận, kế hoạch ngày 7 | 72 | Lâm | Kinh doanh | DO03, DO04, MK05, PD02, KH01 |

### Cách kết luận đúng mốc

Trước DH03 kiểm 19 thẻ P0 khác. Sau khi ghi biên bản quyết định và vai trò kiểm tra DH03 xác nhận, đối chiếu lại đủ 20 thẻ. Trong bảng, cột P tính đủ hồ sơ từ trạng thái Hoàn tất, người phụ trách, vai trò kiểm và link. Người kiểm phải đọc nội dung bằng chứng.

MK05 thử hai câu mở đầu, ghi đúng nguồn vy_thu và nhãn thử. PD02 cần bản PDF bảy trang, minh họa có chú thích và phần trình bày ba phút. Chỉ dùng video DO03 khi đúng bản đã kiểm.

**Đối chiếu tiến độ**

Bản nguồn là ảnh chụp theo thời điểm xuất. PM đối chiếu thay đổi, tên và trạng thái với bảng trực tiếp trước họp. Đánh giá tài liệu kiến trúc không thay việc người thực hiện nhận thẻ.

*Công việc!B22:P36. Nội dung!B7:I23. Tổng thẻ 20 P0, 10 P1. Mốc giờ là hạn kể từ T0.* [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)

<a id="p40"></a>
## 40. Bộ ca thật để QA quyết định

Dùng cùng mã commit, bộ cài và schema. Chạy trên máy sạch, đặt tên nhóm A và B khác nhau, cùng có lead mã L1 nhưng giá trị dễ phân biệt. Giao L2 cho Lan (CSKH) và đăng nhập bằng hai thiết bị của Mai (Sales).

| Ca và thẻ | Thao tác | Điều kiện đạt |
| --- | --- | --- |
| QA01 DO01, DO02 | Build sạch, cài MSI lên VM Owner riêng. Thử hai tài khoản Windows, đóng cửa sổ, đăng xuất rồi reboot. | Service tự chạy không cần mở Desktop. Cổng đặc quyền không truy cập qua Web. |
| QA02 RD01, DO02 | Cấu hình hostname đã xác minh. Từ 4G thử khi chưa đăng nhập. Khởi động lại connector, reboot và thử lại trước khi đăng nhập Windows. | Trang xác thực hoạt động, dữ liệu riêng bị chặn, hostname không đổi. |
| QA03 DO03 | Owner tạo I1 cho Sales và L1 mẫu. Đóng Desktop. Điện thoại tắt Wi-Fi, mở I1, đặt mật khẩu, đăng nhập và tải lại L1. | 201 đúng một tài khoản và 200 đúng L1 của A. Ghi video, trạng thái service và request_id. |
| QA04 DO04 | Xem mã hai lần, gửi nhận cùng lúc bằng hai trình duyệt. Lặp với mã hết hạn, thu hồi và trường role tự chèn. | Một lần 201, lần sau 410. Mã hết hiệu lực không tạo người. Trường lạ bị từ chối 400 hoặc 422. |
| QA05 DO04 | U1 đọc L2, truy cập B, thử API trực tiếp, file và WSS Origin sai. Khóa U1 khi hai phiên còn mở. | 404 ngoài phạm vi, 401 với phiên sai hoặc bị khóa, 403 sai Origin. Không còn sự kiện hoặc dữ liệu riêng. |
| QA06 MD02 | Nạp C1/E1 hai lần đồng thời, đổi nội dung cùng mã, rồi thử C2/E1. Tạo cơ hội mua lại. | Một lead cho C1/E1, không ghi đè khi xung đột. C2 độc lập, cơ hội mua lại riêng. |
| QA07 DO03 | Rút mạng rồi nối lại, tắt hẳn máy chủ và bật lại. Không dùng bản cache làm bằng chứng truy cập. | Máy tắt thì không truy cập. Khi có mạng, đọc bù đúng quyền, không lặp sự kiện, không phục hồi phiên đã thu hồi. |

**Mẫu phiếu**

Ghi mã ca, build, máy, giờ VN, người chạy và kiểm, đầu vào giả, kết quả thật, mã lỗi, link bằng chứng đã che, quyết định và mốc thử lại. Xem QA-EVIDENCE.md. Mọi ca thật hiện cần đội triển khai chạy.

*DO01–DO04. MD01–MD02. QA01–QA07 là mã truy vết đề xuất, không đổi mã gốc trong bảng.* 

<a id="p41"></a>
## 41. Chạy lại phần đã kiểm trên máy

Mở PowerShell ở thư mục có prototype.html và thư mục contracts. Không cần tài khoản, Internet, khóa AI hoặc quyền quản trị. Các lệnh sau dùng thư viện chuẩn Python và DB tạm.

```text
python -B contracts/check_local.py
python -B contracts/check_day7.py
python -B contracts/check_review.py
```

| Kiểm tra | Bằng chứng hiện có | Chưa chứng minh |
| --- | --- | --- |
| 17 ca Local | Hai tệp SQLite riêng. Lặp mã mời, rollback, giao lead, thu hồi, sự kiện trùng, khôi phục DB và giá GH-01. | Máy chủ Rust, cookie, hash mật khẩu, WSS và phục hồi đủ tệp. |
| 6 ca ngày 7 | Tách hai tài khoản cùng nhóm, giới hạn ngân sách, ngắt bot, chặn gửi từ nhóm và DM, quyền công cụ, biên nhận muộn. | Model, kênh thật, công cụ thật và hiệu năng dưới tải. |
| 15 ca hồi quy | Hai người nhận ca, mã mời và khóa, gián đoạn khi tạo nhóm, mốc đồng bộ, năm vai trò và hoàn tác theo nhóm. | Chưa kiểm ACL Windows, API thật, chuyển mạng hoặc máy sạch. |
| 200 lượt lặp riêng | 100 lần hai kết nối nhận cùng lời mời. 100 lần hai kết nối ghi cùng một sự kiện CRM. Mỗi lần giữ đúng một kết quả. | Không là 200 ca nghiệp vụ khác nhau. Chưa đo tải sản phẩm. |
| OpenAPI và schema | Kiểm 12 thao tác, 84 ví dụ phản hồi JSON và bốn schema. Cấm tự chèn quyền, tách IPC khỏi cổng web. | Chưa có HTTP server để chạy test tương thích end-to-end. |
| Giao diện mẫu | 17 màn, 36 điểm kiểm mỗi khung 320, 390, 768, 1100 và 1440 px. | Mô phỏng trong trình duyệt. Chưa dùng điện thoại thật. |

### Các mốc sau 72 giờ

Ngày 7 thử một hội thoại qua cả bảy module. Kiểm 29 và 30 chiếc, thiếu giá, hai giá xung đột, yêu cầu gặp người, cảnh báo pipeline, một người nhận và một phản hồi ra đúng kênh.

Ngày 14 thử hai bot cùng mẫu ở hai Workspace. Sửa và hoàn tác một bot, ngắt kênh, khóa phiên, phục hồi trên máy khác. Đối soát dữ liệu và không để hai máy cùng gửi.

Ngày 28 đo thời gian từ cài đến ca đầu, số nhóm tự mời được người, lý do bỏ dở và tỷ lệ quay lại sau một tuần trên các nhóm đủ thời gian quan sát. Chưa đặt cam kết khi chưa có số đo.

*Local tr. 20, 26–27. Bằng chứng mô hình dùng Python 3.12.16 và SQLite 3.55.0, dữ liệu giả.* 

<a id="p42"></a>
## 42. Kết quả review của bảy vai trò

Bảy vai trò đã đọc bản 0.9 trước khi chỉnh sửa. Bản 1.0 đủ làm căn cứ phân việc và phát triển với dữ liệu giả. Mỗi hàng ghi thay đổi sau review và việc phải kiểm lại trên bản chạy.

| Vai trò | Đã đưa vào thiết kế và mẫu kiểm | Cần xác nhận tiếp |
| --- | --- | --- |
| PM | Giữ nguyên 30 thẻ, bổ sung khung giờ, cách xử lý quá tải và nơi lưu KH01. Đồng bộ phạm vi KT02. | Đối chiếu Drive, T0, đăng ký giờ và người trực. Chọn nơi có quyền lưu dữ liệu. |
| BA | Viết rõ 5 vai trò theo USS02, email cũ không tự nhận lead. Tách dữ liệu giảm giá chung và riêng. | PO chốt ma trận ở trang 46, cách xử lý chính sách đồng thời và xác minh nhân sự. |
| Design | Mẫu U01–U17 có trạng thái gửi, 422, danh sách trống, hết phiên, mất mạng và đọc lại kết quả khóa. | FE kiểm bàn phím, trình duyệt thật, API và thiết bị di động cho UX02. |
| Dev | Tách control.sqlite, khóa yêu cầu tạo nhóm, giữ chỗ mẫu, thêm lead.changed và đồng bộ cùng ảnh chụp. | Thử dừng tiến trình, hai lượt nhận và thay đổi dữ liệu khi phân trang trên dịch vụ Rust. |
| DevOps | Tách máy build và máy Owner, ghi rõ SID, WebView2, giám sát connector và khôi phục. | DO01–DO03 cần hash MSI, log khởi động và video 4G. Kiểm QA10 trước pilot dữ liệu thật. |
| Security | Kiểm lại mã và quyền khi phục hồi. Không cache phản hồi. Kiểm danh tính, Origin, CSRF và sự kiện chờ. | Kiểm hai thiết bị, hai nhóm, thiếu quyền, sai nguồn, mất quyền và lộ bí mật trên cùng build. |
| QA | Bổ sung tên L1 khác nhau, đếm dòng trước và sau, DB bận, mất phản hồi và hai người nhận ca. | Đối soát QA01–QA07 trên cùng bộ cài. QA08–QA10 có mốc riêng. |

**Trạng thái review**

Dev và QA đã đối chiếu các phần sửa trong bản 1.0. Bổ sung ca ủy quyền tự hết hạn, mốc của Trainer và đọc lại kết quả khởi tạo. Xem REVIEW.md. Cần kiểm trên ứng dụng thật trước khi nghiệm thu.

*Đối chiếu 25/12/2026. Xem QA-EVIDENCE.md và TEST-REPORT.md. Không thay đổi trạng thái trên bảng chung.* 

<a id="p43"></a>
## 43. Những điều cần chốt tại buổi mở Sprint

Bắt đầu bằng một lần đi qua U01 đến U09 cùng người nhận việc và người kiểm tra. Kết thúc buổi họp với T0, máy thử, mã thẻ và bằng chứng sẽ thu.

| Người quyết định | Quyết định cần ghi | Nếu chưa sẵn sàng |
| --- | --- | --- |
| PO, PM và BA | So bản Drive, chốt T0 ở C5, giờ sẵn có ở Ca làm!E7:E15, ca trực và người làm, người kiểm của mỗi P0. | Vẫn chuẩn bị đặc tả và máy. Chưa tính đã mở đồng hồ 72 giờ. |
| Dev và DevOps | Chọn Windows thử, công nghệ UI, bản Rust, cấu hình cài dịch vụ, tên miền và tài khoản doanh nghiệp được phép. | Dùng môi trường cục bộ và dữ liệu giả. Không đánh dấu đạt cố định tên miền, đóng gói hay 4G. |
| Owner và Security | Xác nhận danh tính được khởi tạo máy, người giữ bí mật, cách xác minh nhân sự và giới hạn xuất dữ liệu ra ngoài. | Chỉ lead giả. Giữ adapter thật tắt, chưa mời khách vào hệ thống. |
| Design, FE và QA | Thống nhất màn hình, mã lỗi, điện thoại, SIM, trình duyệt và nơi lưu bằng chứng. | Mẫu UI là đầu vào. Cần chạy lại trên bản thật nối API. |
| Chủ sở hữu mã | Xác nhận giấy phép core, gói phụ thuộc, quyền dùng thương hiệu và người ký bộ cài trước công bố. | Duy trì phạm vi review nội bộ. Không công bố giá hoặc hứa dịch vụ chưa có căn cứ. |

### Chỗ lưu bằng chứng KH01

Chốt CRM có phân quyền và người được giữ danh sách. Khi chưa xác nhận, chỉ chuẩn bị tiêu chí chọn và kịch bản hẹn bằng dữ liệu giả. Không tự hạ điều kiện nghiệm thu KH01. PO quyết định nếu phải đổi phạm vi.

### Đầu ra cần có

Mở SPRINT-0.md để xem đầy đủ 30 thẻ cùng điều kiện. Chọn ca kiểm từ QA-EVIDENCE.md và dùng một mã build xuyên suốt. Ghi người thực hiện trên bảng chính khi người đó nhận việc. Khi đổi thiết kế, lưu ADR và cập nhật cả hợp đồng lẫn ca thử.

**Tiêu chí dừng**

Không gửi dữ liệu thật nếu chưa xác minh quyền. Sai nhóm, đọc lại sau thu hồi, gửi lặp chưa rõ nguyên nhân hoặc chưa có cách khôi phục là lý do dừng mở rộng, ghi người xử lý và hẹn mốc thử lại.

*Mốc nguồn 24/12/2026. Thời gian trên hồ sơ là tương đối. Không có bằng chứng đã khởi chạy Sprint hay phát hành.* [Bảng Sprint 0](https://docs.google.com/spreadsheets/d/1bWhh0XQ8RREEILQggZpjt70yhh2kdqgYrl70__GzIuo/edit)  /  [Core ELv2](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/LICENSE.md)

<a id="p44"></a>
## 44. Cài đặt và phục hồi sau khởi động

Dev và DevOps chốt thiết kế đề xuất cho KT01 và DO02. Mục tiêu là người dùng qua 4G vẫn truy cập được sau khi máy chủ khởi động lại và chưa có ai đăng nhập Windows.

### Hai máy phục vụ hai phép kiểm khác nhau

| Nơi kiểm | Thao tác | Kết quả hoặc điều kiện dừng |
| --- | --- | --- |
| Máy build | Từ commit đã khóa, dùng công cụ ở trang 8–9, kiểm migration, tạo MSI, ghi SHA-256 và danh mục gói. | Không dùng thư mục build để giả lập máy người mua. Chuyển đúng MSI và bằng chứng sang QA. |
| VM Owner sạch | Không có Rust hay Node. Kiểm WebView2 trước khi ghi. Nếu thiếu, dùng bản cài ngoại tuyến đã duyệt. Ghi SID người được chỉ định vào cấu hình chỉ quản trị viên và dịch vụ được sửa. | Nếu cài thiếu thành phần, dừng và nêu cách sửa. Hoàn tác phần đăng ký mới, bảo toàn dữ liệu đã có. Tách tài khoản được nâng quyền UAC và Owner. |

### Đường khởi tạo một lần

NineBizLocal mở named pipe chỉ tại máy, ACL theo SID. Xác minh token bên gọi trên kết nối, kiểm lỗi khi mạo danh, trả lại ngữ cảnh dịch vụ ngay sau bước kiểm. Sai SID hoặc không xác định được danh tính thì từ chối. Không tin trường role, SID hay cờ local trong JSON.

control.sqlite giữ duy nhất cặp actor_sid và request_id. Ghi input_tag bằng HMAC từ thư viện chuẩn với khóa riêng trong kho dịch vụ trên dữ liệu chuẩn hóa. Không lưu lại bí mật rõ. Giữ khóa suốt thời hạn thử lại. Khi đổi máy, chặn phát lại nếu không kiểm được dấu cũ.

Chỉ một tiến trình phục hồi yêu cầu provisioning. Nếu đã đổi tên thư mục, so ID, phiên bản, toàn vẹn DB và đúng một Owner. Đúng thì đánh dấu ready, sai thì cách ly. Không tạo nhóm thứ hai. Chỉ cho đọc lại kết quả khởi tạo lần đầu khi trùng SID được chỉ định, requestId và input_tag. Không cấp phiên. Mọi lệnh đặc quyền mới cần xác thực Owner tại máy.

### Trình tự sau reboot

SCM mở NineBizLocal. Khi DB và cổng nội bộ sẵn sàng, NineBizTunnel dùng danh tính dịch vụ riêng không đọc được DB, nhận cấu hình qua IPC có ACL. Chính dịch vụ này bảo vệ token bằng DPAPI dưới danh tính của nó và giám sát cloudflared.

Với Named Tunnel quản lý từ xa, chọn cloudflared hỗ trợ --token-file từ 2025.4.0. Tạo tệp có ACL riêng mỗi lần chạy. Xóa sau khi kết nối, khi lỗi hoặc lúc dọn sau sự cố. Thử lại có giới hạn. Thiếu bí mật thì giữ chế độ tại máy, báo Owner.

*QA01–QA03. Chọn danh tính có hồ sơ được nạp trước đăng nhập, kiểm thực tế trên Windows mục tiêu.* [Windows Service](https://learn.microsoft.com/en-us/windows/win32/services/about-services)  /  [Danh tính IPC](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient)  /  [Named Pipe ACL](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)  /  [Windows DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)  /  [WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)  /  [Tham số cloudflared](https://developers.cloudflare.com/tunnel/reference/run-parameters/)

<a id="p45"></a>
## 45. Đồng bộ không bỏ sót thay đổi

M01 quản lý danh tính và phạm vi, M02 quản lý lead. WebSocket báo có thay đổi. GET /v1/changes cung cấp mốc đọc bù. Dữ liệu chi tiết vẫn phải qua API kiểm quyền.

| Thứ tự | Thực hiện tại máy chủ hoặc ứng dụng | Điều kiện bắt buộc |
| --- | --- | --- |
| 1. Ghi | Ghi lead và tăng version. Trong cùng giao dịch, thêm lead.changed và audit. Khi nhận lời mời, ghi thêm member.created. | Giá trị ở DB, lịch sử và sự kiện cùng thành công hoặc cùng hủy. Phát sau commit. |
| 2. Đọc trang đầu | BEGIN. Lấy tập lead theo quyền, sắp theo id bất biến, đọc MAX(change_log.seq) rồi COMMIT. Cùng kết nối, cùng ảnh chụp SQLite. | Trả items, nextAfterId và cursor C đã ràng buộc. Trang sau dùng afterId. Không thay C bằng mốc mới hơn giữa các trang. |
| 3. Mở luồng | Sau khi xác thực và nâng cấp WSS, đăng ký nhận trước ready. Ứng dụng đệm gợi ý, tiếp tục tải trang và đọc bù từ C. | Nếu có bản ghi chèn trước vị trí phân trang, luồng đọc bù vẫn đưa về đúng hồ sơ. |
| 4. Hợp nhất | Đọc đến more=false. Bỏ trùng eventId, lấy lại bản ghi, chỉ áp version mới hơn. Ghi mốc sau khi áp xong. Sau đó xử lý phần đệm. | Lưu mốc server trả về kể cả khi không có mục được xem. Mất mạng thì lặp từ mốc đã lưu. Không lấy gợi ý WSS làm xác nhận. |
| 5. Thu hồi | Tại lúc phát và đọc bù, kiểm lại quyền trên từng tài nguyên. Bỏ hàng đợi cũ. Không gửi cả ID của lead đã mất quyền. | Khóa tài khoản hủy phiên và đóng WSS. Chuyển người nhận thì tăng scope_epoch của các bên, bỏ cache và đồng bộ lại. |

### Mốc và tín hiệu

Cursor gắn nhóm, người, scope_epoch và vị trí quét. API trả scopeValidUntil bằng hạn quyền đọc gần nhất, hoặc null. Tới hạn, xóa cache và bỏ hàng đợi ngay cả khi chưa dọn nền. Phiên mất hiệu lực trả 401 trước. Phiên còn hiệu lực nhưng mốc cũ, hết hạn hoặc ngoài log trả 410 CURSOR_RESET.

```text
{ "v":1, "type":"ready" }        { "v":1, "type":"sync.required" }
```

**Ca hồi quy quyết định**

Cho tiến trình khác commit sau câu đọc lead đầu tiên, trước câu đọc mốc. Chặn mạng khi áp sự kiện đầu, nối lại rồi chuyển người nhận. Kiểm hai thiết bị có cùng kết quả hợp lệ và không nhận mã ngoài quyền.

*KT02, MD01, MD02, DO04. Dùng hai schema event và control-frame. Trang 21 mô tả trình tự.* [Giao dịch SQLite](https://www.sqlite.org/lang_transaction.html)  /  [OWASP WebSocket](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html)  /  [SQLite WAL](https://www.sqlite.org/wal.html)

<a id="p46"></a>
## 46. Quyền và dữ liệu chuẩn cho QA

Đề xuất cho PO xác nhận trước khi đóng KT02. USS02 dùng từ “thành viên” trong câu chuyện của người trực. SAD áp dụng điều kiện được giao cho Sales và CSKH, giữ ma trận chi tiết của Local trang 6 cho các vai trò khác.

### Ma trận kiểm cho hai nhóm A và B

Sau ca nhận I1 thành công, Workspace A có L1 tên GH-01 Demo A và L2. Mai (Sales) giữ L1, Lan (CSKH) giữ L2. Workspace B cũng có L1, tên GH-01 Demo B. Không dùng mã phiên của hai người thay cho nhau.

| Chủ thể tại A | Đọc lead | Quyền và bằng chứng |
| --- | --- | --- |
| Owner, quản lý | Cả L1 và L2. Không thấy L1 của B qua phiên A. | Owner cấp quyền. Quản lý mặc định không được mời hoặc khóa. |
| Mai, Lan | Mai chỉ thấy L1. Lan chỉ thấy L2. Mã ngoài quyền trả 404. | Lọc cả tìm kiếm, tệp và sự kiện. Giao lại hồ sơ thì quyền cũ mất ngay. |
| Trainer | Không xem lead theo mặc định. Cấp lead.read cho L2 chỉ thấy L2 đến đúng hạn. | Không kế thừa quyền gửi tin khách. Hết hạn thì cắt cả dữ liệu đẩy và đọc bù. |
| Quản lý được ủy quyền | invite.manage theo Workspace chỉ mời Sales hoặc CSKH. member.lock theo ID nhân viên đích. | Thử đúng, sai phạm vi, hết hạn và thu hồi. Hủy mã chờ của người mất quyền, tăng epoch và vô hiệu phiên liên quan. |

### Lời mời chỉ dùng để tạo tài khoản mới

I1 thử với email mới. Trước khi tạo I1, đặt lại dữ liệu để L1 là mẫu chưa giao. Khi nhận, kiểm lại mẫu. Xung đột trả 409 và xin mã mới. Nếu email đã có, giữ mã pending và trả LOGIN_REQUIRED. Đăng nhập không đổi vai trò hoặc giao thêm lead. Owner hủy mã còn lại.

Khi quản lý phát mã, lưu hạn ủy quyền gốc vào issuer_grant_until. Gia hạn không làm mã cũ sống lại. Khi quyền hết hạn trước mã, cả xem và nhận đều trả 410. Giao dịch phát mới hủy chỗ cũ ngay để Owner có thể cấp lại L1.

### Dữ liệu GH-01 riêng cho ngày 7

Bộ G dùng bot Sales A. r1 giá 400.000 đồng. r2 áp dụng chung 5% từ 30 chiếc tháng 1/2027, r3 hoàn tác. B dùng Workspace riêng, giữ nguyên phiên bản đối chứng. Thời điểm kiểm và kết quả ở trang 28.

Bộ P khởi tạo lại từ giá r1, chỉ có ưu đãi khách A. Khách B không được giảm. Ca xung đột cố ý bật cả hai ưu đãi cho khách A, dừng báo giá và chuyển người xác minh. Không cộng dồn hoặc tự đoán thứ tự ưu tiên.

*Local tr. 5–7, 14–15. USS01, USS02, USS05 và USS07. Dữ liệu và tài khoản đều giả.* 

<a id="p47"></a>
## 47. Từ ứng dụng đến kênh khách hàng

Chọn kênh theo tài khoản doanh nghiệp và khả năng kiểm chứng. Trong Sprint 0, chỉ mở giao diện nhân viên có phiên. Phần tích hợp ngày 7 dùng kênh giả để thử định tuyến và quyền gửi.

| Bề mặt | Thông tin cần có | Ranh giới trách nhiệm |
| --- | --- | --- |
| Desktop, Web, Mobile | Owner dùng Desktop. Nhân viên dùng Web kể cả trên điện thoại. App native có thể bổ sung sau. | IPC chỉ cho quản trị tại máy. HTTPS mang API. WSS báo thay đổi cho phiên nhân viên. Không gọi thẳng DB từ ứng dụng. |
| Chatbox trên website | Phiên khách và mã website đã cấp. Mỗi khách có mã hội thoại riêng. Không tái sử dụng cookie nhân viên. | Widget là giao diện cho khách. Adapter website là kênh vào M03. Chỉ trả dữ liệu được phép cho chính khách đó. |
| Zalo OA | Ứng dụng do doanh nghiệp cấp quyền cho OA. Lưu tham chiếu bí mật theo tài khoản, tách OA A và B. | Xác nhận quyền, giới hạn và loại tin được gửi tại thời điểm tích hợp. Dừng riêng OA mất quyền. Zalo cá nhân chỉ mô phỏng. |
| Facebook Messenger | Gắn ứng dụng với Page được cấp quyền. Ánh xạ thông báo messages của Page vào đúng kết nối. | Kiểm nguồn thông báo theo hướng dẫn của Meta. Tách Page và người gửi. Không dùng phiên web nhân viên làm danh tính khách. |

### Ví dụ xuyên qua các lớp

```text
Inbound { ws:A, channel:fake, connection:C1, event:E1, peer:P1, thread:T }
Route   { bot:sales, agentRev:3, knowledgeRev:2, case:H1, ownerRev:5 }
Action  { id:AR1, attempt:1, target:C1/P1/T, state:unknown }
```

Đây là ký pháp nội bộ. Adapter xác minh kết nối rồi suy ra A. M02 nạp E1 một lần. M04 giữ H1. M05 dùng đích đã cố định, đối soát AR1 trước khi gửi lại. Nếu nhân viên nhận ca, ownerRev thay đổi và bản nháp cũ mất hiệu lực.

**Trước khi dùng kênh thật**

Chốt nhà cung cấp, quyền ứng dụng, trường dữ liệu gửi khỏi máy, thời hạn lưu, chi phí, tiêu chí ngắt kênh và cách truy vết biên nhận. Không sao chép khóa hay phiên cá nhân vào gói demo. Chưa có kênh nào được kích hoạt trong tài liệu này.

*Local tr. 9–14. RD02, MD03–MD07. Cơ chế Agent và kênh tham khảo ở trang 22–24.* [Zalo OA OpenAPI](https://oa.zalo.me/home/documents/guides/Khoi-tao-ung-dung-va-cap-quyen_117071366476220195)  /  [Meta Page Webhooks](https://developers.facebook.com/docs/graph-api/webhooks/getting-started/webhooks-for-pages)  /  [OpenClaw](https://docs.openclaw.ai/channels/channel-routing)  /  [Claude Code](https://code.claude.com/docs/en/channels-reference)  /  [Codex](https://developers.openai.com/codex/app-server/)
