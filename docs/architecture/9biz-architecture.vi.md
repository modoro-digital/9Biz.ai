# Kiến trúc phần mềm 9BIZ.AI

**Bản đề xuất để duyệt kỹ thuật · 24/12/2026 · 9BizAi @ `07cafb1` · Orca 1.4.314**

[Bản tóm tắt 6 trang](../../output/pdf/9biz-architecture-vi.pdf) · [Sơ đồ chỉnh sửa được trong Draw.io](9biz-architecture.drawio) · [Mô hình kiểm tra điều kiện ghi](check_invariants.py)

## 1. Quyết định đề nghị

**Dùng chung một lõi Rust, chia theo bảy module nghiệp vụ.** Đặt quy tắc chuyển trạng thái, phân quyền và hợp đồng dữ liệu trong lõi. Lúc đầu triển khai cùng một khối (modular monolith) với hai điểm vào là API và tiến trình xử lý nền. Có thể đóng gói riêng hai tiến trình khi vận hành cần. Chúng dùng chung quy tắc và phiên bản hợp đồng.

Định hướng này phù hợp với luồng phải phối hợp nhiều module trong một lần ghi, chẳng hạn nhận tin, gắn khách, tạo việc và ghi sự kiện. Nhóm phải phát hành các module cùng nhịp và kiểm tra phụ thuộc trong CI. Chỉ tách dịch vụ khi số liệu chỉ ra tranh chấp tài nguyên, yêu cầu cô lập đặc biệt hoặc nhu cầu phát hành độc lập. Ứng viên đầu tiên là tiến trình chạy công cụ bên thứ ba và bộ kết nối kênh có tải lớn.

**Đích thử nghiệm đầu tiên** là một khách hỏi giá, yêu cầu chiết khấu vượt quyền, được người có thẩm quyền duyệt rồi nhận đúng phản hồi. Cùng lúc phải xem được lịch sử trong CRM và trạng thái trên bảng việc. Đơn vị cần kiểm soát là hành động ảnh hưởng tới khách hàng.

### Phạm vi bằng chứng

| Nguồn | Điều xác nhận được | Giới hạn |
|---|---|---|
| [README của dự án](../../README.md#roadmap), [bản ghim tại commit](https://github.com/modoro-digital/9Biz.ai/blob/07cafb13f0eae27c52928ea56ef6ef6bdf37c2de/README.md#roadmap) | Rust, local/cloud, CRM, bảng việc, kênh, bốn nhóm agent và lộ trình bốn giai đoạn | Nhánh dự án và `origin/main` trùng commit tại thời điểm kiểm tra. 11 tệp được Git theo dõi khi bắt đầu, chưa có mã ứng dụng hoặc migration để đánh giá. |
| `9BIZCLAW-DevOps.drawio` trên máy, ngày 23/12/2026 | Trang 01 vẽ ứng dụng và DB, trang 02 vẽ DevOps, trang 03 liệt kê M01 đến M07, ví dụ Zalo. Trên bản vẽ ghi “đề xuất nội bộ”, có tên 9biz.ai. | Tạm dùng làm tài liệu liên quan. [Thư mục kế hoạch](https://drive.google.com/drive/folders/1p0uiXhRWf6TIQCSSvsdvdUs3p7gOXZSW?usp=drive_link) yêu cầu đăng nhập. Chưa xác nhận cùng phiên bản, cùng phạm vi hoặc thứ tự ưu tiên. |
| Orca cục bộ, phản hồi từ ORC và [mã nguồn đúng bản v1.4.314](https://github.com/stablyai/orca/tree/v1.4.314) | Vai trò, công cụ, cách bàn giao và tách việc khỏi từng lần chạy | Đây là cơ sở tham khảo thiết kế. Hạ tầng 9BIZ.AI chưa được triển khai hay đo hiệu năng. |

Mọi phân công sở hữu dữ liệu, giao diện API, diễn biến lỗi và thứ tự thử nghiệm bên dưới là đề xuất kỹ thuật. Tên M01 đến M07 và cấu hình gói lấy từ bản vẽ. Nhánh hiện tại dùng tên **9BIZ.AI**. Cần xác nhận quan hệ với tên **9BIZCLAW** trước khi duyệt phạm vi.

## 2. Học gì từ Orca đang dùng

Từ workspace `9BizAi RD`, `orca bot list` liệt kê tám bot có thể liên hệ trên máy. Đây là danh sách cấp máy, chưa chứng minh cả tám bot đã được giao việc cho 9BIZ.AI. `orca bot tools --bot <tên>` cho thấy bảy bot chuyên môn có đăng ký công cụ MCP riêng, từ `scrum_pm` đến `scrum_security`.

- **Đội làm sản phẩm.** Chủ dự án hoặc PO xếp ưu tiên. ORC theo dõi Item và kết quả. PM lập phương án Sprint, BA viết tiêu chí, Design xác định luồng và trạng thái. Dev làm bản thay đổi, QA kiểm độc lập trên đúng bản. Security và DevOps tham gia sớm khi thay đổi chạm quyền, dữ liệu hay phát hành. Quyết định gộp mã và phát hành production vẫn thuộc chủ dự án nếu chưa ủy quyền.
- **Đội dùng trong sản phẩm.** CSKH, Sales, Marketing và Operations là các cấu hình agent. Mỗi vai trò có thể dùng chung năng lực M01 đến M07 trong giới hạn được cấp. Tạo thêm vai trò là thêm cấu hình có phiên bản. Số bot Scrum không quyết định số dịch vụ sản xuất.

Orca gom các phụ thuộc khi [khởi tạo runtime](https://github.com/stablyai/orca/blob/v1.4.314/src/main/backend/shared-runtime-construction.ts#L52-L126). [Kiểu Item](https://github.com/stablyai/orca/blob/v1.4.314/src/shared/bots/bot-items.ts#L1-L30) phân biệt chờ bên ngoài với chờ chủ quyết định. [Cơ chế điều phối](https://orca.dev/docs/cli/orchestration) tách Run, Task, Dispatch và câu hỏi chặn việc. Đó là ba chi tiết đáng dùng cho 9BIZ.AI.

| Khái niệm Orca | Áp dụng trong 9BIZ.AI | Quy tắc giữ lại |
|---|---|---|
| Workspace, worktree | `workspace_id` là doanh nghiệp. Trong đó còn có cuộc hội thoại, mục tiêu và lần chạy. | Git worktree chỉ phục vụ phát triển. Quyền xem dữ liệu được kiểm tra theo doanh nghiệp và tài nguyên ở máy chủ. |
| Bot, chat, model | M03 tách `agent_id`, `conversation_id`, `model_profile_id` và phiên bản tri thức. | Đổi model hoặc chuyển nhân viên vẫn giữ lịch sử của đúng khách. |
| Item và điều kiện hoàn thành | M04 giữ `work_item`, chủ việc, hạn, kết quả cần có và bằng chứng. | Bảng Kanban và M06 đọc cùng một trạng thái. Đã nhận việc, đã thử và đã có kết quả là ba mốc khác nhau. |
| Run, Task, Dispatch | M04 giữ nghiệp vụ và bước cần làm. M05 ghi `run_id`, `task_id`, `attempt_id` cho từng lần chạy. | Thử lại có `attempt_id` mới nhưng giữ `action_id` cho cùng ý định. Kết quả muộn của lần cũ không được đóng việc mới. |
| Hỏi ý kiến, bàn giao, chờ duyệt | Hỏi giữ nguyên người phụ trách. Bàn giao đổi người phụ trách và tăng phiên bản. Phê duyệt chỉ mở đúng hành động. | Tại một thời điểm, mỗi hội thoại chỉ có một bên được gửi trả lời. |
| Skill và công cụ | M05 nhận yêu cầu có kiểu, gọi cổng tích hợp theo quyền M01. M07 quản lý đề xuất đào tạo. | Prompt và câu trả lời của mô hình không cấp quyền. Lệnh hệ điều hành chỉ có thể chạy trong môi trường chuyên biệt đã cho phép. |

### Từ cấu trúc mã Orca đến thiết kế 9BIZ.AI

| Điểm kiểm tra ở Orca 1.4.314 | Quyết định tương ứng cho 9BIZ.AI |
|---|---|
| [Kênh giao tiếp desktop](https://github.com/stablyai/orca/blob/v1.4.314/src/main/backend/backend-runtime-host.ts#L230-L285) tách lời gọi một lần khỏi đăng ký nhận sự kiện. Lời gọi điều phối mang phiên bản hợp đồng và mã yêu cầu. | Web, Tauri và CLI cùng gửi lệnh có mã yêu cầu. Kết nối thời gian thực chỉ báo có thay đổi. Khi mất mạng, client tra kết quả lệnh cũ và đọc bù từ mốc đồng bộ trước khi thao tác tiếp. |
| [Lớp ghi Item](https://github.com/stablyai/orca/blob/v1.4.314/src/main/bots/bot-items-tables.ts#L41-L74) bao các thay đổi trong giao dịch và phục hồi khi lỗi. [Chuyển sang trạng thái chờ](https://github.com/stablyai/orca/blob/v1.4.314/src/main/bots/bot-items-tables.ts#L222-L251) đi kèm sự kiện. | M04 ghi quyết định, phiên bản và bằng chứng cùng lúc với sự kiện chờ phát. M05 chỉ nhận lệnh sau khi giao dịch đã chốt. Cách ghi SQL phải phù hợp từng DB. |
| [Orca có thể phục vụ nhiều client từ một runtime](https://orca.dev/docs/ways-to-run). | Mỗi workspace có một nơi quyết định trạng thái. Dùng cloud khi doanh nghiệp cần xử lý kênh ngay cả lúc laptop tắt. Với bản tự vận hành, máy chủ nội bộ nhận vai trò này. Điện thoại và tiến trình chạy công cụ không tự bầu làm máy chủ khi mất mạng. |

**Thử bằng một tình huống khởi động lại.** Người quản lý duyệt trên điện thoại rồi ứng dụng tắt trước khi hiện phản hồi. Client truy vấn quyết định theo mã đã gửi. Nếu M04 chưa ghi xong, có thể gửi lại cùng mã sau khi kiểm tra quyền. Nếu đã có quyết định, hiển thị kết quả đó. Nếu M05 đã giữ quyền gửi mà chưa lưu biên nhận, chỉ đối soát với kênh. Một lần khởi động lại không sinh thêm quyết định hay báo giá.

## 3. Sơ đồ và ranh giới module

```mermaid
flowchart TB
  U["Web · Desktop · Mobile"] --> API["API 9BIZ · HTTPS / WebSocket"]
  K["Kênh khách hàng"] --> IN["Webhook đã xác minh"]
  IN --> C["M03 · Kênh, bot, model"]
  API --> I["M01 · Workspace và quyền"]
  API --> G["M06 · Team chat"]
  API --> T["M07 · Đào tạo riêng"]
  G -->|"nhận việc, quyết định"| W["M04 · Chăm sóc, việc và duyệt"]
  T -->|"phiên bản đã duyệt"| C
  C -->|"tin đến, đề xuất"| W
  W <-->|"hồ sơ, pipeline"| D["M02 · CRM"]
  W -->|"ý định có mã"| X["M05 · Điều phối, công cụ"]
  I -.->|"quyền và hạn mức"| X
  I -.->|"quyền theo tài nguyên"| W
  X -->|"lệnh hợp lệ"| A["Adapter kênh M03 hoặc công cụ M05"]
  A -->|"kết quả, mã nhà cung cấp"| W
  A --> K
```

Mũi tên thể hiện luồng nghiệp vụ, có cả phản hồi. Phụ thuộc lúc biên dịch đi từ lớp tích hợp vào các hợp đồng của lõi. Các yêu cầu từ web, webhook, hàng đợi hoặc thiết bị đều phải có ngữ cảnh workspace được xác minh. Sơ đồ rút gọn các điểm kiểm tra lặp lại.

| Module theo bản vẽ | Dữ liệu có quyền ghi | Ranh giới và cách phối hợp đề xuất |
|---|---|---|
| **M01 · Workspace, cấu hình và gói** | Doanh nghiệp, thành viên, vai trò, quyền agent, hạn mức, gói, tuyến DB | Xác minh danh tính SSO, tạo phiên 9BIZ, kiểm tra quyền hiện tại và dừng khẩn cấp. Đối soát giao dịch trước khi cấp gói. |
| **M02 · Basic CRM** | Khách, định danh bên ngoài, lead, cơ hội, pipeline, lựa chọn liên hệ | Liên kết khách theo tài khoản kênh và mã người gửi. Gộp khách giữa hai kênh cần bằng chứng hoặc thao tác được duyệt. Timeline đọc tham chiếu từ M03 và M04. |
| **M03 · Agent Runtime, bot, model, CLI và kênh** | Cấu hình bot, gắn tài khoản kênh, hội thoại khách, tin đến/đi, phiên model, tham chiếu tri thức đã xuất bản | Adapter xác minh webhook, chuẩn hóa đầu vào và giao tiếp với nhà cung cấp. Bot chỉ đề xuất hành động. M05 gọi adapter khi có quyền. |
| **M04 · Workflow chăm sóc khách hàng** | Phiên chăm sóc, việc, chủ hội thoại, quy tắc chuyển bước, hạn xử lý, quyết định duyệt | Quyết định bước nghiệp vụ, tạm dừng bot, chuyển người, mở lại hoặc kết thúc. Dùng phần quản lý việc làm nền cho Kanban và các loại nhiệm vụ sau này. |
| **M05 · Skill, công cụ và điều phối** | Danh mục công cụ, năng lực đã khai báo, các lần chạy, lệnh, lịch sử thử và biên nhận | Điều phối kỹ thuật, kiểm tra quyền, thực thi và đối soát. Chatbox AI là một tích hợp theo bản vẽ. Thay đổi hồ sơ phải qua giao diện M02. |
| **M06 · Group Chat Agent và Team** | Nhóm, thành viên nhóm, tin nhắn nội bộ, liên kết tới việc | Thảo luận và hiển thị thao tác nhận việc, duyệt hoặc từ chối. M04 kiểm tra và lưu quyết định. Bình luận nội bộ không đi vào câu trả lời khách. |
| **M07 · DM training Agent** | DM nội bộ, bản nháp tri thức, người duyệt, lịch sử phiên bản | Nhân viên đề xuất từ câu trả lời mẫu. Lọc thông tin riêng, duyệt, xuất bản cho đúng bot, có thể thu hồi. M03 chỉ truy xuất phiên bản được phép. |

### Ba điểm cần chốt vì bản vẽ và README có độ chi tiết khác nhau

1. **Kanban và phê duyệt.** README yêu cầu bảng việc ngay giai đoạn 1. Đề xuất đặt `Work` dưới M04 và mở sớm phần tạo, giao, chuyển trạng thái, lưu bằng chứng. M06 là một nơi truy cập. Web có thể duyệt trước khi triển khai chat nhóm hay mobile.
2. **Sản phẩm, đơn hàng và doanh thu.** M02 ban đầu chỉ nên tham chiếu danh mục và đơn qua `CatalogPort`, `OrderPort`. Phân biệt đơn bán cho khách với đơn mua gói dịch vụ của M01. Nếu chưa có nguồn giá hoặc hệ thống nhận đơn, chỉ cho phép gửi đề nghị và ghi lead. Không ghi nhận doanh thu dựa trên lời agent.
3. **Mục tiêu, phân tích và kho agent.** M04 có thể liên kết `goal_id → mission_id → work_item_id`. Báo cáo đọc các sự kiện đã xác minh và đối soát đơn. Chuẩn hóa manifest, quyền và phiên bản từ sớm, còn SDK, cửa hàng, thanh toán cho nhà phát triển và mô hình cục bộ đi theo lộ trình riêng của README.

## 4. Theo dấu một yêu cầu chiết khấu

Giả sử Sales được đề xuất giảm tối đa 5% và khách hỏi mức 12%. Hai con số chỉ là dữ liệu minh họa. Zalo là ví dụ trong bản vẽ, WhatsApp là ví dụ trong README. Chọn kênh pilot theo tài khoản có quyền dùng API chính thức, môi trường thử và khả năng đối soát.

```mermaid
sequenceDiagram
    actor C as Khách
    participant B as M03 Kênh và bot
    participant R as M02 CRM
    participant W as M04 Công việc
    participant E as M05 Thực thi
    actor H as Người duyệt
    C->>B: Xin giảm 12%
    B->>B: Xác minh kênh, ghi tin và sự kiện một lần
    B->>R: Tra khách và cơ hội theo workspace
    B->>W: Đề xuất phản hồi gắn với phiên bản báo giá
    W->>E: Đánh giá hành động theo chính sách M01
    E-->>W: Vượt hạn mức, cần duyệt
    W-->>H: Mở việc trên web hoặc M06
    alt Duyệt đúng nội dung và còn hiệu lực
        H->>W: Duyệt một lần
        W->>E: Cấp lệnh qua outbox
        E->>E: Kiểm tra lại quyền, chủ hội thoại và phiên bản
        E->>B: Gửi với mã hành động ổn định
        B->>C: Phản hồi qua kênh
        B-->>E: Biên nhận hoặc kết quả chưa rõ
        E-->>W: Kết quả thực thi
        W->>R: Ghi hoạt động theo kết quả đã xác minh
    else Từ chối, hết hạn hoặc người tiếp quản
        W-->>B: Dừng đề xuất cũ, ghi lý do
    end
```

### Hợp đồng tối thiểu để chia việc cho các nhóm

| Điểm vào đề xuất | Điều kiện và kết quả quan sát được |
|---|---|
| `POST /hooks/{provider}/{connection_ref}` | Kiểm tra nguồn theo API kênh, xác định workspace từ liên kết phía máy chủ. Khóa chống trùng gồm workspace, nhà cung cấp, tài khoản kênh và mã sự kiện. Chỉ phản hồi thành công sau khi lưu bền vững. |
| `POST /v1/work-items/{id}/decisions` | Người dùng có quyền trên đúng việc. Gửi `decision_id`, `expected_version`, `action_id` và quyết định. Bản ghi duyệt gắn với đối tượng nhận, nội dung bất biến, mức giảm, phiên bản báo giá, phiên bản chính sách và hạn. Lặp cùng yêu cầu trả kết quả cũ. Thay nội dung hoặc ghi đè phiên bản trả xung đột. |
| `GET /v1/work-items/{id}/decisions/{decision_id}` | Đọc kết quả từ nơi ghi chính sau khi kiểm tra quyền trên đúng việc. Nếu đã chốt, trả lại quyết định và trạng thái lệnh liên quan. Mất kết nối hoặc hết thời gian chờ chưa chứng minh quyết định chưa được lưu. |
| `POST /v1/conversations/{id}/takeover` | Đổi chủ theo phiên bản hiện tại, tăng `owner_rev` và vô hiệu hóa các lệnh bot cũ chưa gửi. Trao lại bot cũng tăng phiên bản. |
| `GET /v1/changes?after={cursor}` | Kiểm tra thành viên rồi trả các thay đổi theo phạm vi quyền. WebSocket báo có thay đổi. Thiết bị nối lại đọc bù từ mốc đã xác nhận. Quá hạn lưu thì tải lại trạng thái hiện hành. |

**Ba vòng đời cần tách.** Trạng thái việc trả lời ai chịu trách nhiệm. Trạng thái phê duyệt trả lời hành động nào đã được cho phép. Trạng thái gửi trả lời nhà cung cấp đã nhận hay chưa.

| Đối tượng | Trạng thái chính | Điều kiện kết thúc |
|---|---|---|
| Việc M04 | `open → active → needs_approval / waiting_external / human_owned → resolved` | Có bằng chứng đúng với mục tiêu. Nếu mục tiêu là có đơn, gửi được tin vẫn chưa đủ. |
| Duyệt M04 | `pending → approved / rejected / expired / superseded` | Chỉ quyết định hợp lệ đầu tiên thắng. Sửa người nhận, giá hoặc nội dung thì tạo bản mới. Người duyệt cần có quyền riêng với hành động đó. |
| Hành động M05 | `ready → sending → accepted / failed / unknown` | `accepted` là nhà cung cấp nhận yêu cầu. Chỉ đánh dấu đã giao nếu có biên nhận tương ứng. `unknown` phải đối soát. |

### Ghi dữ liệu và xử lý lỗi

- Trong một giao dịch tại **DB của workspace**, ghi thay đổi nghiệp vụ, nhật ký và dòng `outbox` (sự kiện chờ phát). Tiến trình nền phát từ đó và quét bù sau lỗi. Không đặt tất cả workspace vào cùng một giao dịch hoặc phụ thuộc vào việc cập nhật đồng thời registry, hàng đợi và kênh. [Mẫu transactional outbox](https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/transactional-outbox.html)
- Sự kiện tối thiểu mang `event_id, workspace_id, aggregate_id, seq, schema_version, correlation_id, causation_id, route_epoch` và tham chiếu dữ liệu. Mỗi bên nhận lưu dấu `(workspace_id, consumer, event_id)`. Số thứ tự do hệ thống cấp theo từng luồng, tách khỏi thời gian do thiết bị gửi. Gặp khoảng trống thì giữ sự kiện sau và đọc bù. [Cloudflare Queues có thể giao lặp](https://developers.cloudflare.com/queues/reference/delivery-guarantees/) và [không bảo đảm đúng thứ tự](https://developers.cloudflare.com/queues/reference/how-queues-works/).
- Khi duyệt, chỉ một bản ghi `pending` đúng phiên bản mới được thay đổi. Khi lấy lệnh để gửi, kiểm lại `owner_rev`, quyền, phiên bản nội dung, thời hạn, cờ tạm dừng và tuyến ghi. Tạo sự kiện có điều kiện theo thay đổi thực sự. Trên [D1, `batch()` chạy trong một giao dịch](https://developers.cloudflare.com/d1/worker-api/d1-database/), nhưng `UPDATE` khớp 0 dòng vẫn có thể thành công về mặt SQL. Ghi `INSERT` vô điều kiện tiếp theo có thể phát lệnh giả.
- Lỗi trước khi gọi kênh có thể thử lại có giới hạn và khoảng chờ tăng dần. Nếu kênh có hỗ trợ chống trùng, gửi cùng `action_id`. Nếu mất phản hồi sau khi gửi hoặc tiến trình chết ở `sending`, đối soát theo mã nhà cung cấp trước khi thử lại. Thiếu khả năng xác minh thì đưa vào hàng chờ xử lý thủ công. Tách [hàng đợi lỗi](https://developers.cloudflare.com/queues/configuration/dead-letter-queues/) khỏi việc phát lại tự động.
- Nếu đã gọi ra ngoài khi nhân viên tiếp quản, hiển thị “đang xác minh” cho người tiếp quản. Hệ thống không thể thu hồi một lệnh mà nhà cung cấp đã nhận. Tránh hứa gửi đúng một lần xuyên qua API bên ngoài.

### Quy tắc khi nhiều bên cùng thao tác

| Hai thao tác cạnh tranh | Nơi phân xử | Kết quả cần giữ |
|---|---|---|
| Web và mobile cùng duyệt | M04 kiểm tra trạng thái, nội dung và phiên bản trong một lần cập nhật có điều kiện | Chỉ giao dịch đầu tiên khớp điều kiện được phát lệnh. Thiết bị còn lại đọc quyết định đã lưu. |
| Bot sắp gửi và người nhấn tiếp quản | M04 và M05 kiểm tra cùng bản ghi chủ hội thoại trong giao dịch nhận lệnh | Nếu tiếp quản thắng, lệnh cũ bị chặn. Nếu lệnh đã chuyển sang `sending`, đánh dấu khả năng đang gửi và chặn phản hồi xung đột đến khi đối soát. |
| Máy nhân viên mất mạng và tiến trình cloud muốn nhận lại việc | M05 quản lý phiên giữ việc có thời hạn và mã lần nhận tăng dần | Kết quả cũ chỉ được dùng để đối soát. Hết thời hạn không chứng minh công cụ chưa tác động ra ngoài. |
| Khách nhắn tin trong lúc đổi DB | M01 kiểm soát phiên bản tuyến, M03 lưu hộp nhận và M05 kiểm mã hành động | Tin vẫn có thể được tiếp nhận bền vững. Chỉ phát lại vào đích đã xác minh, loại bản trùng xuyên qua lần chuyển. |

**Điểm cam kết** là lần ghi chuyển lệnh thành `sending` trên DB có thẩm quyền. Không giữ giao dịch DB mở khi chờ HTTP hay LLM. Đối với kênh cần tuần tự, chỉ cho phép một lệnh đang gửi trên mỗi hội thoại. Nếu tiến trình chết sau khi nhận lệnh thì xử lý như kết quả chưa rõ.

## 5. Cấu trúc mã và cách chạy

Lõi chỉ phụ thuộc vào hợp đồng nghiệp vụ. Mỗi module xuất các lệnh, truy vấn và sự kiện có phiên bản. Quy tắc CI nên chặn truy cập bảng của module khác ngoài lớp giao dịch được quy định. Các gói hạ tầng hiện thực hợp đồng, còn chương trình khởi động chọn đúng bộ tích hợp.

```text
apps/
  api-worker/          HTTP, webhook, WebSocket trên cloud
  jobs-worker/         Sự kiện, đối soát, công việc có thử lại
  server-native/       Máy chủ tự vận hành, cùng hợp đồng HTTP
  web/  desktop/  mobile/
crates/
  contracts/           ID, lệnh, kết quả, sự kiện và mã lỗi
  domain/              workspace/ crm/ agents/ care/ tools/ team/ knowledge/
  application/         Ca sử dụng, ranh giới giao dịch và cổng tích hợp
  adapters/            d1/ postgres/ channels/ models/ devices/ object_store/
migrations/            d1/ và postgres/ có kiểm thử cùng hành vi
tests/                 contracts/ isolation/ recovery/ scenarios/
```

Đây là cây thư mục đề xuất. Ban đầu bảy module có thể là bảy thư mục trong cùng crate. Tách crate khi cần cưỡng chế phụ thuộc hoặc có nhịp thay đổi riêng. Không cần bảy bộ API, bảy DB nghiệp vụ và bảy chuỗi phát hành.

| Môi trường | Nơi thực thi và lưu trạng thái | Việc phải xác minh |
|---|---|---|
| Cloud theo bản 23/12 | Web và Tauri dùng HTTPS, WebSocket. Worker Rust/Wasm nhận lệnh và xử lý sự kiện. R2 cho tệp, Queues cho việc nền. | Kiểm tra thư viện hỗ trợ đích Wasm, thời gian xử lý, kết nối PostgreSQL và khả năng phục hồi khi Worker kết thúc. [Rust trên Workers](https://developers.cloudflare.com/workers/languages/rust/) |
| Tự vận hành theo README | Đề xuất tiến trình Rust native, PostgreSQL, bộ lưu tệp nội bộ và bộ xử lý outbox tại máy chủ. Dùng cùng hợp đồng với web, desktop, mobile. | Cần chốt SSO, cấp gói khi mất mạng và phương thức nhận webhook. Chọn một nơi ghi chính cho mỗi workspace. Dùng model cloud có thể đưa dữ liệu ra khỏi máy. |
| Thiết bị chạy công cụ | Desktop ghép cặp, nhận việc có thời hạn, khai báo năng lực và phiên bản. Mobile xem, duyệt và đồng bộ. | Kiểm tra quyền theo thiết bị, giới hạn lệnh và thư mục, ghi nhật ký, từ chối kết quả từ lượt chạy hết hạn. Tauri giới hạn lệnh phía ứng dụng qua [capabilities](https://v2.tauri.app/security/capabilities/). |

Cài desktop chỉ đồng nghĩa có client chạy tại máy. Để đáp ứng cam kết tự vận hành, cần chạy thử khi các dịch vụ quản lý của nhà cung cấp không có mặt, xác định dữ liệu nào rời máy và công bố phần nào cần mạng. Bản pilot có thể chứng minh một luồng trên cả hai môi trường trước khi cam kết tính năng tương đương.

## 6. Dữ liệu theo workspace và nâng gói

**Tách danh mục định tuyến khỏi dữ liệu khách.** Danh mục chung của M01 tối thiểu lưu `workspace_id, plan, target_ref, route_epoch, schema_version, state`. `target_ref` trỏ tới cấu hình đã cấp ở máy chủ. Mỗi DB nghiệp vụ giữ định danh workspace và bản ghi chặn ghi cục bộ gồm phiên bản tuyến, trạng thái ghi, quyền và phiên bản chính sách cần kiểm tra. Một truy vấn registry trước lúc ghi chưa đủ để ngăn tiến trình dùng thông tin cũ.

| Bản vẽ 23/12 | Khả năng và rủi ro | Phương án thử trước |
|---|---|---|
| Free dùng D1 riêng từng workspace | Với Workers thông thường, tên binding trong `env` phải có cấu hình. Một ID trong danh mục chưa cấp quyền truy cập DB. [Giới hạn D1](https://developers.cloudflare.com/d1/platform/limits/) xấp xỉ 5.000 binding cho một script tùy kích thước metadata. Mỗi D1 xử lý truy vấn lần lượt. | Cấp trước một nhóm DB nhỏ cùng binding. Nếu giữ mô hình này khi tăng quy mô, chia theo nhóm Worker có sức chứa hữu hạn, kiểm tra thêm tenant, cập nhật schema và khôi phục từng nhóm. [Cơ chế binding](https://developers.cloudflare.com/workers/runtime-apis/bindings/) |
| Pro và Business dùng chung cụm PostgreSQL, mỗi workspace một DB và role riêng | [Hyperdrive](https://developers.cloudflare.com/hyperdrive/platform/limits/) nêu giới hạn cấu hình mặc định 10 DB trên tài khoản Free và 100 DB trên Paid. Đây là gói hạ tầng Cloudflare, khác với gói bán của 9BIZ. Nếu mỗi DB cần một cấu hình, 101 workspace sẽ vượt mức 100 ngay cả trước khi tính môi trường thử. | Đo số DB, pool, số kết nối và thời gian tạo mới. Thử hai DB với hai role riêng, kiểm tra chặn truy cập chéo. So sánh tăng hạn mức với một cổng kết nối quản lý pool hoặc driver tương thích nhà cung cấp. |
| Enterprise dùng cụm PostgreSQL riêng | Cho phép tách tài nguyên và kế hoạch khôi phục. Tăng chi phí vận hành, nâng schema và giám sát. | Giữ hợp đồng ứng dụng như các gói khác. Chỉ hứa thời gian phục hồi sau khi đo diễn tập trên một workspace mẫu. |

**Điểm quyết định hạ tầng.** Trong pilot, dùng đúng cơ chế tách DB trên một tập nhỏ và đo chi phí trên mỗi workspace hoạt động. Nếu chưa cần vận hành song song hai loại DB, có thể ưu tiên PostgreSQL cho pilot và giữ D1 ở nhánh kiểm chứng kỹ thuật. Chuyển sang bảng chung có `workspace_id` thay đổi mức cô lập trong đề xuất ban đầu, cần quyết định riêng. Với [Hyperdrive](https://developers.cloudflare.com/hyperdrive/concepts/query-caching/), tránh cache khi kiểm tra quyền, tạm dừng và tuyến ghi. Trên D1 cần kiểm tra điều kiện ghi ngay tại đích, tránh dựa vào [bản sao đọc có thể trễ](https://developers.cloudflare.com/d1/best-practices/read-replication/).

### Chuyển D1 sang PostgreSQL mà giữ nguyên mã workspace

1. **Chuẩn bị.** Đối soát mã giao dịch, đơn mua gói, số tiền, đơn vị tiền, gói và workspace với Merchant. Lưu khóa chống lặp. Tách trạng thái đã thanh toán và trạng thái dữ liệu sẵn sàng. Tạo DB và role đích, chạy migration, giữ đích khóa ghi.
2. **Đóng ghi có kiểm soát.** Đưa workspace vào `migrating`. Chặn ghi mới cả tại nguồn, dừng nhận lệnh mới, chờ hoặc đối soát việc đang gửi. Giữ webhook đến trong hộp nhận bền vững tách khỏi DB bị đóng ghi. Chỉ xác nhận về kênh sau khi lưu được. Định danh chống trùng phải sống qua lần chuyển.
3. **Sao chép và kiểm.** So số lượng, tập khóa, tổng tiền theo đơn vị nhỏ nhất, liên kết khách và hội thoại, múi giờ, dữ liệu tệp, phiên bản quyền, lịch sử duyệt, các lệnh chưa rõ kết quả và số thứ tự sự kiện. Chặn chuyển khi có sai lệch.
4. **Đổi đích.** Cập nhật registry bằng điều kiện `epoch = n`, tăng lên `n+1`, chỉ mở ghi ở đích đúng phiên bản. Nguồn vẫn đóng. Nạp bù hộp nhận, tra lại đích của các việc cũ và kiểm tra trạng thái lệnh trước khi chạy. Thử trên web và thiết bị cũ.
5. **Phục hồi.** Trước lần ghi nghiệp vụ đầu ở đích có thể hủy chuyển và mở lại nguồn với phiên bản tuyến mới. Khi đích đã nhận ghi, ưu tiên sửa tiếp trên đích. Nếu phải quay về thì đóng ghi, đồng bộ ngược phần chênh lệch, đối soát, đổi phiên bản một lần nữa rồi mới mở nguồn. Quay lại bản ứng dụng và quay lại DB là hai thao tác riêng.

## 7. Quyền hạn, tri thức và vận hành

- **Quyền có hiệu lực** là phần giao của quyền tác nhân, quyền workspace, phạm vi công cụ, tài nguyên, kênh, hạn mức và điều kiện duyệt. Kiểm tra ở API và nơi thực thi. Không lấy `workspace_id` hoặc người duyệt từ văn bản do LLM tạo. Áp dụng cùng ràng buộc cho tệp, cache, kết quả tìm kiếm, hàng đợi, WebSocket và báo cáo. [OWASP về cô lập tenant](https://cheatsheetseries.owasp.org/cheatsheets/Multi_Tenant_Security_Cheat_Sheet.html)
- **Đào tạo có kiểm duyệt.** Tin của khách, tài liệu tải lên và nhận xét nội bộ có thể chứa chỉ dẫn sai. M07 lưu nháp đã lọc thông tin riêng, nguồn, người duyệt và phạm vi bot. M03 chỉ truy hồi nội dung đang được công bố cho đúng workspace. Khi thu hồi, vô hiệu hóa chỉ mục và bộ nhớ đệm liên quan. Đánh giá bằng tập câu hỏi chuẩn trước khi phát hành phiên bản mới. [OWASP về an toàn agent](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html)
- **Dữ liệu gửi cho model.** Gửi tối thiểu trường cần thiết, theo chính sách dữ liệu của workspace. Bản ghi kiểm toán dùng mã tham chiếu, phiên bản prompt, model, tri thức, chính sách, tác nhân, thời điểm và kết quả. Không đưa bí mật, token hoặc toàn bộ hội thoại vào log vận hành.
- **Đo để quyết định.** Theo dõi độ trễ p95 từ nhận tin tới bản nháp, thời gian chờ người duyệt, độ tuổi việc cũ nhất chưa phát, số lệnh `unknown` chưa đối soát, số yêu cầu bị chặn vì sai workspace, chi phí model trên một việc đã xử lý và tỷ lệ phải mở lại. Chốt mục tiêu sau pilot, tách thời gian người chờ khỏi thời gian máy xử lý.

## 8. Trình tự triển khai và bằng chứng cần có

Lộ trình dưới đây ánh xạ bốn giai đoạn của README. Đây là thứ tự phụ thuộc để lập backlog. Chưa có căn cứ ước lượng thời gian hoặc chốt Sprint.

| Giai đoạn | Phạm vi và điều kiện vào | Demo để được chuyển tiếp |
|---|---|---|
| **1 · Nền tảng** | M01, M02, phần Work của M04. Hợp đồng chung, nhật ký, outbox. Làm mẫu đường đi qua M03 và M05 bằng kênh giả. | Tạo hai workspace có cùng mã khách ngoài. Hai hồ sơ tách biệt. Tạo, giao việc, truyền lại sự kiện, thu hồi quyền, kiểm tra lịch sử. |
| **2 · CSKH và Sales** | Một kênh đã được cấp quyền, M03, M04, M05. Web duyệt, chuyển người và tạm dừng. M06 có thể nhận tham chiếu việc. | Tin trùng chỉ sinh một yêu cầu. Giảm vượt ngưỡng bị chặn. Duyệt đúng nội dung mới được gửi. Người tiếp quản vô hiệu hóa đề xuất cũ. Đối soát được khi kênh mất phản hồi. |
| **3 · Tăng trưởng** | M06 và M07 đầy đủ, Marketing, Operations, mobile, trang bán hàng, xuất bản và số liệu theo nhiệm vụ. | Người trong nhóm chỉ thấy dữ liệu có quyền. Nháp đào tạo chưa duyệt không vào trả lời. Thu hồi bản sai có hiệu lực. Mobile nối lại và đồng bộ đúng. |
| **4 · Hệ sinh thái** | SDK và Agent Store, kênh bổ sung, model local. Dựa trên hợp đồng và quyền đã ổn định. | Một gói agent cài được với quyền giới hạn. Nâng phiên bản xin thêm quyền phải qua duyệt. Gỡ gói chặn lượt gọi mới. |

### Phân công kiểm chứng theo cấu trúc Orca

| Người phụ trách | Bằng chứng nên gắn cùng Item |
|---|---|
| PO, ORC và PM | Một mục tiêu demo, phạm vi, phụ thuộc, thứ tự, quyết định treo và người chịu trách nhiệm. |
| BA và Design | Mã tiêu chí, mẫu giảm giá, người được duyệt, màn hình chờ, từ chối, hết hạn, tiếp quản và mất mạng. |
| Dev | Phiên bản mã, kiểm thử hợp đồng, bằng chứng cùng một luồng trên bộ lưu trữ được chọn. |
| QA và Security | Kết quả độc lập từng tiêu chí trên đúng phiên bản. Thử lẫn tenant, chạy lại, đổi quyền khi đang chờ và chèn chỉ dẫn qua DM. |
| DevOps | Diễn tập migration, ngắt mạng, khôi phục, giám sát, khả năng tương thích client cũ. Phát hành theo nhóm nhỏ sau khi có phê duyệt. |

**Bằng chứng hiện có.** [Mô hình SQLite chạy lại được](check_invariants.py) dùng dữ liệu giả, chỉ cần Python 3.10 trở lên và thư viện chuẩn.

```shell
python -B docs/architecture/check_invariants.py
```

Đã qua 16 ca trên Python 3.12 và 3.13. Khi lặp riêng 100 lần bài thử hai người cùng duyệt trên hai kết nối SQLite, mỗi lần có đúng một quyết định được ghi và một sự kiện gửi. Mô hình cũng kiểm tra khóa chống trùng, sai workspace, thay giá, hết hạn, hủy giao dịch, chuyển người, thu hồi quyền, đổi chính sách, tạm dừng, chặn tuyến cũ, trạng thái gửi chưa rõ và thứ tự sự kiện.

| Tình huống phục hồi trên dữ liệu giả | Kết quả quan sát |
|---|---|
| Ngắt tiến trình con trước khi giao dịch duyệt được chốt, mở lại tệp SQLite | Không có lệnh gửi từ giao dịch dở dang. Duyệt lại tạo đúng một sự kiện. |
| Ngắt tiến trình sau khi đã ghi trạng thái `sending` nhưng chưa có biên nhận | Mở lại vẫn thấy `sending`. Không thể nhận lại cùng lệnh. Biên nhận giả lập đến hai lần chỉ cập nhật một lần. |
| Một phản hồi đang gửi hoặc chưa rõ kết quả | Phản hồi sau cùng hội thoại bị chặn đến khi đối soát. Hội thoại cùng mã tại workspace khác vẫn xử lý được. |

Mô hình rút gọn gộp trạng thái duyệt và gửi vào một bảng để thử điều kiện ghi. Thiết kế sản phẩm tách hai vòng đời. Chưa kiểm thử Cloudflare, PostgreSQL, chuyển DB thật, hiệu năng, bảo mật đầu cuối hoặc gửi ra kênh thật.

### Quyết định còn mở cho PO và nhóm kỹ thuật

| Cần chốt | Khuyến nghị ban đầu | Điều sẽ thay đổi nếu chọn khác |
|---|---|---|
| Bộ module và tên dự án chính thức | Đối chiếu bản vẽ 23/12 với Drive trước khi chốt backlog | Phạm vi M03, M05, M07, tên và thứ tự phát hành có thể đổi. |
| Kênh và nguồn giá của pilot | Một kênh có tài khoản thử, danh mục có phiên bản, chỉ ghi nhận đề nghị khi chưa có API đơn hàng | Tác động đến phê duyệt, trạng thái giao nhận và cách đo doanh thu. |
| Cam kết tự vận hành | Chứng minh một luồng trên máy chủ nội bộ, ghi rõ phụ thuộc SSO, model và kết nối kênh | Nếu cần chạy hoàn toàn ngoại tuyến, phải bổ sung danh tính, model và cơ chế đồng bộ phù hợp. |
| Quy mô và mức cô lập | Đo số workspace, tải giờ cao điểm, số DB, thời gian khôi phục và ngân sách trước khi tự động cấp gói | Quyết định nên duy trì DB riêng, phân nhóm Worker hay đổi phương án kết nối. |

**Đề nghị chốt đầu tiên** là một kịch bản có thể nghiệm thu xuyên suốt từ tin khách đến bằng chứng gửi và cập nhật CRM. Kịch bản này kiểm tra được ranh giới giữa quyền, hội thoại, công việc và thực thi trước khi mở rộng kênh và đội agent.
