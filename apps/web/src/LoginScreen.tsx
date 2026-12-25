import { useState, type FormEvent } from 'react';
import { ShieldCheck } from 'lucide-react';
import { Api, friendlyError, type SessionInfo } from './client';

interface Props {
  onSignedIn: (session: SessionInfo) => void;
  bootError?: string | null;
}

export function LoginScreen({ onSignedIn, bootError }: Props) {
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      const session = await new Api().login(email.trim(), password);
      onSignedIn(session);
    } catch (err) {
      setError(friendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <main className="auth-shell">
      <section className="auth-card">
        <div className="brand-mark" aria-hidden="true"><ShieldCheck size={22} /></div>
        <p className="eyebrow">9BIZ.AI · Bản nội bộ</p>
        <h1>Đăng nhập doanh nghiệp</h1>
        <p className="muted">
          Dữ liệu được tách theo tên miền doanh nghiệp. Mỗi tài khoản chỉ thấy hồ sơ đúng phạm vi được giao.
        </p>
        <form className="stack" onSubmit={submit}>
          <label>
            Email
            <input
              type="email" required autoComplete="username" value={email}
              onChange={(e) => setEmail(e.target.value)} placeholder="owner@example.invalid"
            />
          </label>
          <label>
            Mật khẩu
            <input
              type="password" required autoComplete="current-password" value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </label>
          {bootError && !error && <p className="error-box" role="status">{bootError}</p>}
          {error && <p className="error-box" role="alert">{error}</p>}
          <button className="button primary wide" disabled={busy} type="submit">
            {busy ? 'Đang đăng nhập…' : 'Đăng nhập'}
          </button>
        </form>
        <p className="fine-print">
          Phiên dùng cookie HttpOnly, không lưu khóa truy cập trong localStorage. Tải lại trang sẽ
          khôi phục phiên từ máy chủ.
        </p>
      </section>
    </main>
  );
}
