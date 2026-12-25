import { useState, type FormEvent } from 'react';
import { ShieldCheck } from 'lucide-react';
import { Api, friendlyError, type SessionInfo } from './client';
import { useI18n } from './i18n';
import { LanguageSwitch } from './i18n/LanguageSwitch';

interface Props {
  onSignedIn: (session: SessionInfo) => void;
  bootError?: string | null;
}

export function LoginScreen({ onSignedIn, bootError }: Props) {
  const { t } = useI18n();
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
      setError(friendlyError(err, t));
    } finally {
      setBusy(false);
    }
  };

  return (
    <main className="auth-shell">
      <section className="auth-card">
        <div className="auth-top">
          <div className="brand-mark" aria-hidden="true"><ShieldCheck size={22} /></div>
          <LanguageSwitch />
        </div>
        <p className="eyebrow">{t('login.eyebrow')}</p>
        <h1>{t('login.title')}</h1>
        <p className="muted">{t('login.subtitle')}</p>
        <form className="stack" onSubmit={submit}>
          <label>
            {t('login.email')}
            <input
              type="email" required autoComplete="username" value={email}
              onChange={(e) => setEmail(e.target.value)} placeholder="owner@example.invalid"
            />
          </label>
          <label>
            {t('login.password')}
            <input
              type="password" required autoComplete="current-password" value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </label>
          {bootError && !error && <p className="error-box" role="status">{bootError}</p>}
          {error && <p className="error-box" role="alert">{error}</p>}
          <button className="button primary wide" disabled={busy} type="submit">
            {busy ? t('login.signingIn') : t('login.signIn')}
          </button>
        </form>
        <p className="fine-print">{t('login.finePrint')}</p>
      </section>
    </main>
  );
}
