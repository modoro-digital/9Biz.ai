export function App() {
  const base = `${window.location.protocol}//${window.location.hostname || 'localhost'}:8787`;
  return (
    <main className="desktop-shell">
      <section className="desktop-card">
        <p className="eyebrow">9BIZ.AI · Ứng dụng máy chủ</p>
        <h1>Bảng điều khiển Owner</h1>
        <p>
          Ứng dụng này là vỏ máy tính để mở bảng điều khiển do máy chủ nội bộ phục vụ. Dữ liệu
          doanh nghiệp nằm trong thư mục dữ liệu của tiến trình <code>9bizd</code>, không nằm
          trong WebView.
        </p>
        <ol>
          <li>Chạy <code>npm run dev</code> hoặc <code>9bizd demo</code> tại máy chủ.</li>
          <li>Mở <code>{base}/</code> trên trình duyệt cùng máy.</li>
          <li>Đăng nhập bằng tài khoản Owner đã tạo khi khởi tạo Workspace.</li>
        </ol>
        <p className="note">
          Bản này chưa đóng gói IPC named pipe, dịch vụ Windows hay Tunnel. Xem
          <code>docs/architecture/9biz-source-architecture.vi.md</code> để biết phần nào đã có
          trong mã nguồn và phần nào còn là ranh giới thiết kế.
        </p>
        <a className="link-button" href={`${base}/`}>Mở bảng điều khiển</a>
      </section>
    </main>
  );
}
