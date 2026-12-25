import { useEffect, useState, type FormEvent } from 'react';
import { ShieldCheck } from 'lucide-react';
import { Api, friendlyError, ROLE_LABELS, type Accepted, type Preview } from './client';

interface Props {
  token: string;
  onGoToLogin: () => void;
}

const api = new Api();

export function JoinScreen({ token, onGoToLogin }: Props) {
  const [preview, setPreview] = useState<Preview | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [accepted, setAccepted] = useState<Accepted | null>(null);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    if (!token) {
      setLoadError('Liên kết không có mã lời mời hợp lệ.');
      return;
    }
    api.preview(token).then((value) => {
      if (active) setPreview(value);
    }).catch((error: unknown) => {
      if (active) setLoadError(friendlyError(error));
    });
    return () => { active = false; };
  }, [token]);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!preview || busy) return;
    setBusy(true);
    setSubmitError(null);
    try {
      const result = await api.accept(token, email.trim(), password);
      setAccepted(result);
      setPassword('');
    } catch (error) {
      setSubmitError(friendlyError(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <main className="auth-shell">
      <section className="auth-card">
        <div className="brand-mark" aria-hidden="true"><ShieldCheck size={22} /></div>
        <p className="eyebrow">9BIZ.AI · Lời mời thành viên</p>
        {accepted ? (
          <>
            <h1>Tài khoản đã được tạo</h1>
            <p className="muted">
              Vai trò <strong>{ROLE_LABELS[accepted.role]}</strong> đã được ghi nhận. Hãy đăng nhập
              để mở đúng những hồ sơ được giao.
            </p>
            <button className="button primary wide" onClick={onGoToLogin}>Đến trang đăng nhập</button>
          </>
        ) : loadError ? (
          <>
            <h1>Không mở được lời mời</h1>
            <p className="error-box" role="alert">{loadError}</p>
            <p className="muted">Mã chỉ dùng một lần và có thể đã hết hạn hoặc bị thu hồi.</p>
            <button className="button secondary wide" onClick={onGoToLogin}>Mở trang đăng nhập</button>
          </>
        ) : !preview ? (
          <p className="muted" aria-live="polite">Đang kiểm tra lời mời…</p>
        ) : (
          <>
            <h1>Tham gia {preview.workspaceName}</h1>
            <dl className="facts">
              <div><dt>Vai trò</dt><dd>{ROLE_LABELS[preview.role]}</dd></div>
              <div><dt>Hết hạn</dt><dd>{new Date(preview.expiresAt).toLocaleString('vi-VN')}</dd></div>
            </dl>
            <form className="stack" onSubmit={submit}>
              <label>
                Email
                <input
                  type="email" required autoComplete="email" value={email}
                  onChange={(e) => setEmail(e.target.value)} placeholder="ban@congty.vn"
                />
              </label>
              <label>
                Mật khẩu mới (tối thiểu 15 ký tự)
                <input
                  type="password" required minLength={15} maxLength={128} autoComplete="new-password"
                  value={password} onChange={(e) => setPassword(e.target.value)}
                />
              </label>
              {submitError && <p className="error-box" role="alert">{submitError}</p>}
              <button className="button primary wide" disabled={busy} type="submit">
                {busy ? 'Đang tạo tài khoản…' : 'Tạo tài khoản'}
              </button>
            </form>
            <p className="fine-print">
              Lời mời chỉ dùng để tạo tài khoản mới. Nếu email đã có trong nhóm, hãy đăng nhập
              thay vì dùng lại liên kết này.
            </p>
          </>
        )}
      </section>
    </main>
  );
}
