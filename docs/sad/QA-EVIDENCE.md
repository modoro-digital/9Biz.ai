# Phiếu kiểm thử 9BIZ Local

Bản trắng để người kiểm tra sao chép cho từng build. Tất cả các ca thực tế dưới đây đều chờ chạy. Kết quả mô hình ở trang 41 của SAD không thay thế kết quả phần mềm.

## Mỗi lần kiểm dùng một định danh riêng

| Trường | Giá trị cần nhập |
|---|---|
| Ca, mã việc, lần chạy | Mã ca bên dưới, mã thẻ, mã build, SHA commit và hash bộ cài |
| Môi trường | OS, bản dịch vụ và schema, máy thử, trình duyệt, mạng, hostname đã ẩn, giờ VN |
| Người chịu trách nhiệm | Người chạy và người xác nhận độc lập theo tab Công việc |
| Đầu vào | Mã Workspace, lead, thành viên giả và sự kiện. Không ghi link mời, mật khẩu, cookie, token hoặc dữ liệu thật. |
| Quan sát | Trạng thái trước, bước tái hiện, HTTP, WSS, số dòng thay đổi, audit request_id và thời gian |
| Minh chứng | Link nội bộ có quyền đọc đúng người, video hoặc ảnh đã che bí mật, log cắt gọn |
| Kết luận | Chưa chạy, đạt, chưa đạt hoặc bị chặn. Nêu sai khác, mã lỗi, người xử lý và mốc thử lại. |

## Dữ liệu chuẩn

A và B có hostname khác nhau. Mỗi nhóm có L1 cùng ID nhưng tên mẫu phân biệt được. Trong A, U1 là Sales nhận L1, U2 giữ L2. Tạo lời mời riêng cho từng kịch bản, không dùng chung mã thật. Đặt lại dữ liệu trước mỗi ca, bảo đảm L1 chưa có người khi mời. I1 dùng cho ca thành công, I2 cho hết hạn, I3 cho thu hồi và I4 cho tranh chấp. Ghi mã nội bộ, không dán URL. Hai trình duyệt cần cookie tách biệt.

| Ca | Thẻ | Tiêu chí cần làm trên ứng dụng | Trạng thái |
|---|---|---|---|
| QA01 | DO01, DO02 | Tách build sạch và cài MSI trên VM khác, service khởi động sau reboot khi chưa mở Tauri. Web không truy cập đường quản trị máy. | Chưa chạy |
| QA02 | RD01, DO02 | Mở hostname thật từ 4G, thử không đăng nhập. Khởi động lại Tunnel, xác nhận cùng hostname và quyền. | Chưa chạy |
| QA03 | DO03 | Đóng cửa sổ Owner, nhận I1 bằng điện thoại ngoài mạng, đăng nhập và tải đúng L1. Quay trọn luồng, kiểm request mới. | Chưa chạy |
| QA04 | DO04 | Hai trình duyệt gửi I4 đồng thời, đúng một 201. Xem trước không tiêu hao. Tái dùng I1, I2 và I3 bị chặn. Thử đổi role trong body. | Chưa chạy |
| QA05 | DO04 | Thử L2, host B, WSS sai Origin, revoke phiên ở 2 máy. Kiểm cả search, tệp, phân trang, cache, kết nối mở và bản ghi thay đổi. | Chưa chạy |
| QA06 | MD02 | Lặp C1/E1, sửa nội dung với cùng mã, C2/E1 độc lập, mua lại mở cơ hội mới. Không có lead hoặc tác vụ thừa. | Chưa chạy |
| QA07 | DO03 | Mất mạng rồi nối lại, thử 410 cursor cũ, tắt host, khởi động lại. Không lặp sự kiện và không đọc được sau thu hồi. | Chưa chạy |
| QA08 | MD03–MD05 | Ngắt A, B vẫn hoạt động. Từ chối sửa giá và vượt ngân sách. Ba lý do chuyển, một người nhận. Chặn kết quả đến muộn sau trả bot. | Chưa chạy |
| QA09 | MD06–MD07 | Tin nhóm không ra ngoài. Quy tắc có hạn và hoàn tác. So sánh đúng 29, 30 chiếc, bot B khác, ưu đãi A không lan sang B. | Chưa chạy |
| QA10 | Ngày 14 | Khôi phục ở máy khác, đối chiếu bản ghi và tệp, cấp lại bí mật, buộc đăng nhập lại, chứng minh một host được gửi. | Chưa chạy |

## Điều kiện xuất phát

Dùng VM và hostname được phép, dữ liệu tổng hợp, kênh giả và mã thử riêng theo từng lần chạy. Tắt kênh thật. Ghi đúng build và schema. Chọn người kiểm độc lập. Rà soát cổng ứng dụng, ranh giới IPC, che bí mật trước khi mở đường thử từ mạng khác. Chỉ mở trong khoảng thời gian đã chốt. Ngắt truy cập khi thử xong. Chưa dùng dữ liệu thật cho đến khi có kết quả điều kiện an toàn và phục hồi.

## Phép kiểm có thể tái lập

### QA01–QA03 · Từ máy sạch tới điện thoại

1. **DO01**. Từ commit và lockfile trên máy build sạch, ghi lại công cụ, lệnh, mã thoát, phiên bản schema và SHA-256 của MSI. Cài chính tệp đó lên VM sạch, không kèm công cụ lập trình. Thử thiếu WebView2, phải có đường cài ngoại tuyến đã duyệt hoặc dừng an toàn trước khi tạo dịch vụ. Kiểm sau cài, sau đóng Desktop và sau đăng xuất.
2. **KT01, DO02**. Dùng hai tài khoản Windows. Người được chỉ định có SID khác người thực hiện UAC. Chỉ đúng SID được tạo Workspace lần đầu. IPC từ xa, gọi sai danh tính hoặc giả mạo cờ local đều bị chặn. HTTP trả 404 cho lệnh quản trị. Hai yêu cầu trùng trả một workspaceId. Dừng sau đổi tên, phục hồi chỉ một Owner và một thư mục. Nếu DB không trùng ID, không có route hoạt động. Cắt phản hồi sau ready rồi mở lại Desktop khi chưa có phiên Owner. Yêu cầu gốc đúng SID và dấu đầu vào được đọc lại 200 đúng workspaceId, không ghi và không cấp phiên. Sai SID trả 403, khác nội dung cùng khóa trả 409, lệnh đặc quyền mới phải xác thực.
3. **RD01**. Gắn hostname đã xác minh của Owner. Thử trước và sau khi dừng connector, sau reboot khi Windows chưa có phiên đăng nhập. Trên 4G, trang đăng nhập hoạt động và API riêng trả 401. Ghi trạng thái NineBizLocal, NineBizTunnel, cloudflared và mã yêu cầu đã che. Xoay token thử, chặn replica cũ. Kiểm tệp tạm có ACL đúng và không tồn tại sau khi kết nối. Nếu chỉ dùng Quick Tunnel thì chưa đạt địa chỉ cố định.
4. **DO03**. Tắt Wi-Fi trên điện thoại. Tạo I1 mới qua tài khoản Owner trước khi đóng Desktop. Nhận lời mời, dùng email mới, đặt mật khẩu, đăng nhập. Làm mới yêu cầu và đối chiếu response 200 của L1 có tên GH-01 Demo A. Dùng yêu cầu mới sau reboot trước lần đăng nhập Windows. Không dùng cache hoặc ảnh cũ. Lưu video đã che dữ liệu, hash MSI và dấu thời gian của yêu cầu.
5. **Bí mật**. Dùng giá trị giả dễ nhận ra để dò bằng mắt trong log ứng dụng, proxy, lịch sử và ảnh. Không được thấy mật khẩu, URL chứa mã, cookie, token hoặc header cấp quyền. Kiểm tiêu đề Cache-Control no-store kể cả phản hồi phát lời mời 201.

### QA04–QA06 · Giao dịch và phân quyền

| Tình huống | Kỳ vọng trên cùng bản cài |
|---|---|
| Mã I1 xem trước hai lần, sau đó nhận. Mã I2 hết hạn, I3 đã thu hồi | Preview không tiêu hao. Mã hết hiệu lực hoặc thuộc nhóm khác trả 410 cả khi preview lẫn accept. Không lộ tên nhóm, email hoặc lý do nhạy cảm. |
| Hai trình duyệt đồng bộ thời điểm nhận I4 trên dữ liệu đã đặt lại | Một 201, một 410. Chỉ thêm một member, đúng một lần đổi assigned_to và version, một audit nhận mã, một member.created và một lead.changed. Trường hợp không giao mẫu chỉ có member.created. |
| Hai mã khác nhau dành cùng L1 | Một mã giữ chỗ, mã còn lại 409 LEAD_CONFLICT. Hết hạn hoặc thu hồi giải phóng chỗ. Nếu mẫu đã bị đổi lúc nhận, hủy mã, ghi lý do, trả 409 và không thêm thành viên. |
| DB bận, lỗi trước commit hoặc mất phản hồi sau commit | Bận kéo dài trả 503, ghi lỗi thì rollback. Khi mất phản hồi, thử đăng nhập. Gửi lại mã đã dùng trả 410, dữ liệu không tăng lần hai. |
| Email có sẵn và mã còn hiệu lực | 409 LOGIN_REQUIRED. Đăng nhập bằng tài khoản cũ không đổi quyền hay tự nhận L1. Mã chưa tiêu hao. Owner thu hồi khi không dùng. |
| Quyền đọc dương tính và âm tính | Phiên độc lập tại A và B trả đúng tên GH-01 Demo A và GH-01 Demo B dù cùng ID L1. Tại A, Owner và quản lý thấy cả L1, L2. Mai chỉ thấy L1. Lan chỉ thấy L2. Trainer mặc định không thấy, grant đọc L2 chỉ hiệu lực đúng phạm vi và đúng hạn. Phiên A ở B trả 401. Đọc ngoài quyền trả 404. |
| Quản lý mời và khóa | Không có grant trả 403. Cấp invite.manage trong A cho phép mời Sales hoặc CSKH. Không cho mời quản lý hoặc Owner. member.lock chỉ áp dụng cho ID đích được cấp. Thử sai ID, hết hạn, thu hồi, cấp lại. Mã cũ của người mất quyền trả 410 tại cả hai điểm vào. Để grant tự hết hạn trước link, chưa chạy dọn nền. Thử hai nhánh độc lập là phát ngay mã mới cho L1 và gia hạn trước khi phát. Trong cả hai nhánh mã cũ vẫn vô hiệu, không thêm người hay sự kiện, mã mới giữ được L1. |
| Cổng web | Từ chối host lạ trước khi tra phiên, bỏ qua X-Forwarded-Host không tin cậy, so registry với ID trong DB. Chèn role vào accept bị từ chối 400 hoặc 422. Origin thiếu, sai hoặc CSRF khác phiên trên lệnh có phiên trả 403. So DB trước và sau, không có thay đổi nghiệp vụ. |
| Sự kiện C1/E1 | Hai lượt đồng thời cùng payload trả cùng lead. Một dòng crm_inbox, một lead mới, một lead.created, không nhân đôi tác vụ. Cùng khóa khác nội dung bị cách ly. C2/E1 độc lập. Khách mua lại mở cơ hội mới. |

Điền số thực vào bảng sau cho từng ca độc lập. Không cộng log từ chối vào audit thành công.

| Ca | Bảng hoặc trạng thái | Trước | Sau | Chênh lệch mong đợi |
|---|---|---|---|---|
| I4 | member và invitation.used | … | … | +1 và +1 |
| I4 có L1 | Số lần giao và version L1 | … | … | +1 và +1 |
| I4 có L1 | audit nhận, member.created, lead.changed | … | … | +1 mỗi loại |
| C1/E1 | crm_inbox, lead và lead.created | … | … | +1 mỗi loại |
| C1/E1 lặp khác dữ liệu | Số lead và version ban đầu | … | … | 0 và 0 |

### QA05, QA07 · Kết nối đang mở và dữ liệu cũ

- Thử WSS thiếu hoặc sai Origin. Phải trả 403. Mở hai thiết bị hợp lệ rồi xếp sự kiện chờ. Thu hồi quyền trong lúc đọc bù. Không để lộ cả ID tài nguyên sau khi việc thu hồi có hiệu lực. Kiểm thêm chi tiết, tìm kiếm, tệp, phân trang và dữ liệu đã đệm.
- Mở L2 bằng tài khoản Trainer trên hai thiết bị với grant có hạn. Khi tới scopeValidUntil, không chờ dọn nền, giữ phiên nhưng dùng cursor cũ phải trả 410 CURSOR_RESET. Hai thiết bị xóa L2 khỏi cache, chi tiết trả 404, luồng không gửi thêm ID L2. Đồng bộ bằng mốc mới trả 200 không có L2.
- Chuyển người nhận hoặc để ủy quyền hết hạn. Nếu phiên còn hiệu lực mà mốc đã cũ, phải có 410 CURSOR_RESET rồi đồng bộ lại. Khóa tài khoản phải ngắt WSS, trả 401 trên API. Mở khóa không làm phiên cũ hợp lệ trở lại.
- Chèn một lần ghi giữa hai câu đọc trang đầu và mốc trong giao dịch đọc. Ngắt trong lúc đọc bù, tiếp tục từ mốc đã áp dụng. Sau khi kết nối lại, dữ liệu phải hội tụ theo version, không có ID trùng hoặc hồ sơ ngoài quyền. Nếu dùng journal chặn ghi, xác minh commit đợi kết thúc lần đọc. Dùng WAL chỉ trên phiên bản đã vá khi thử commit xen giữa.
- Chặn đường truyền, đóng Desktop, rồi tắt hẳn máy chủ. Kết quả ba tình huống phải khác nhau. U09 ngoại tuyến không báo 200. Mất phản hồi sau khóa thì GET /members/{id} để xác nhận. U08 gặp 401 chuyển về U06 và xóa dữ liệu riêng. U07 phân biệt danh sách thực sự trống với mất mạng.
- Khi U05 đang gửi, nút không thể bấm hai lần. 422 giữ email và xóa trường mật khẩu. U04 sau tải lại yêu cầu mở link gốc nếu mất mã trong bộ nhớ. Kiểm bằng bàn phím, điện thoại và trình duyệt thực.

### QA08–QA10 · Sau mốc 72 giờ

- **QA08**. Ngày 7, dùng kênh giả, tách hai tài khoản và hai Workspace. Kiểm hết ngân sách, quyền đọc và từ chối sửa giá. Thiếu giá, hai nguồn mâu thuẫn, khách cần người hoặc cảnh báo đều dừng bot đúng lúc. Hai nhân viên nhận đồng thời chỉ có một người giữ ca. Trả bot không phục hồi nháp cũ. Khi mất biên nhận, đối soát, xác nhận chỉ một phản hồi ra đúng tài khoản và đúng khách.
- **QA09**. Tháng 1/2027 giờ Việt Nam, bộ G cho bot Sales A có giá r1 bằng 400.000 đồng. r2 áp 5% từ 30 chiếc, 29 chiếc là 11.600.000 đồng, 30 là 11.400.000 đồng. Hết kỳ hoặc r3 hoàn tác trả 12.000.000 đồng cho 30 chiếc. Nháp chưa gửi ở r2 bị vô hiệu. Bot của Workspace B giữ nguyên phiên bản, giá và nội dung. Bộ P bắt đầu lại từ r1, chỉ khách A được giảm, khách B trả đủ. Cả hai ưu đãi cùng khớp thì chuyển người. Kiểm biên nhận, revision và audit. Nội dung phòng và DM không sang kênh khách. Rút quyền phòng phải ngắt đường xem cũ.
- **QA10**. Dự kiến ngày 14 và trước khi dùng dữ liệu thật. Phục hồi trên máy sạch đã cách ly, so registry, schema, DB và tệp theo cùng snapshot. Ghi khoảng mất dữ liệu so với mốc đề xuất 24 giờ và thời gian phục hồi so với mốc 2 giờ. Chặn host cũ, cấp lại bí mật, hủy mọi mã đang chờ trước ready. Mã trong snapshot trả 410 khi xem và nhận, mã reset cũ bị từ chối, phiên cũ 401. Chỉ một host được ghi và gửi sau chuyển đổi.



## Kết luận tại DH03

Người kiểm đọc chứng cứ trên cùng phiên bản hoặc ghi rõ các ca đã chạy lại sau thay đổi. Đối chiếu 19 P0 còn lại và DO03, DO04. Ghi kết quả và kế hoạch thử lại vào DH03, để người kiểm của thẻ xác nhận và kiểm lại 20 P0. Nếu phục hồi, phân quyền hoặc chống lặp còn sai, dừng mở rộng. Chỉ định người theo dõi mỗi việc P1 chuyển ngày 7.

