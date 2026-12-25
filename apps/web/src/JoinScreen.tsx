import { useEffect, useState, type FormEvent } from 'react';
import { ShieldCheck } from 'lucide-react';
import { Api, friendlyError, type Accepted, type Preview } from './client';
import { ROLE_KEYS, useI18n } from './i18n';
import { LanguageSwitch } from './i18n/LanguageSwitch';

interface Props {
  token: string;
  onGoToLogin: () => void;
}

const api = new Api();

export function JoinScreen({ token, onGoToLogin }: Props) {
  const { t, formatDate } = useI18n();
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
      setLoadError(t('join.invalidToken'));
      return;
    }
    api.preview(token).then((value) => {
      if (active) setPreview(value);
    }).catch((error: unknown) => {
      if (active) setLoadError(friendlyError(error, t));
    });
    return () => { active = false; };
  }, [token, t]);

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
      setSubmitError(friendlyError(error, t));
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
        <p className="eyebrow">{t('join.eyebrow')}</p>
        {accepted ? (
          <>
            <h1>{t('join.accountCreated')}</h1>
            <p className="muted">
              {t('join.roleRecorded', { role: t(ROLE_KEYS[accepted.role]) })}
            </p>
            <button className="button primary wide" onClick={onGoToLogin}>{t('join.goToLogin')}</button>
          </>
        ) : loadError ? (
          <>
            <h1>{t('join.cannotOpen')}</h1>
            <p className="error-box" role="alert">{loadError}</p>
            <p className="muted">{t('join.singleUseNote')}</p>
            <button className="button secondary wide" onClick={onGoToLogin}>{t('join.openLogin')}</button>
          </>
        ) : !preview ? (
          <p className="muted" aria-live="polite">{t('join.checking')}</p>
        ) : (
          <>
            <h1>{t('join.joinWorkspace', { workspace: preview.workspaceName })}</h1>
            <dl className="facts">
              <div><dt>{t('join.role')}</dt><dd>{t(ROLE_KEYS[preview.role])}</dd></div>
              <div><dt>{t('join.expires')}</dt><dd>{formatDate(preview.expiresAt)}</dd></div>
            </dl>
            <form className="stack" onSubmit={submit}>
              <label>
                {t('join.email')}
                <input
                  type="email" required autoComplete="email" value={email}
                  onChange={(e) => setEmail(e.target.value)} placeholder={t('join.emailPlaceholder')}
                />
              </label>
              <label>
                {t('join.newPassword')}
                <input
                  type="password" required minLength={15} maxLength={128} autoComplete="new-password"
                  value={password} onChange={(e) => setPassword(e.target.value)}
                />
              </label>
              {submitError && <p className="error-box" role="alert">{submitError}</p>}
              <button className="button primary wide" disabled={busy} type="submit">
                {busy ? t('join.creatingAccount') : t('join.createAccount')}
              </button>
            </form>
            <p className="fine-print">{t('join.finePrint')}</p>
          </>
        )}
      </section>
    </main>
  );
}
