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
      setLoadError('The link has no valid invitation token.');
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
        <p className="eyebrow">9BIZ.AI · Member invitation</p>
        {accepted ? (
          <>
            <h1>Account created</h1>
            <p className="muted">
              Role <strong>{ROLE_LABELS[accepted.role]}</strong> has been recorded. Sign in to
              open the records assigned to you.
            </p>
            <button className="button primary wide" onClick={onGoToLogin}>Go to sign in</button>
          </>
        ) : loadError ? (
          <>
            <h1>Could not open invitation</h1>
            <p className="error-box" role="alert">{loadError}</p>
            <p className="muted">The code is single-use and may have expired or been revoked.</p>
            <button className="button secondary wide" onClick={onGoToLogin}>Open sign-in page</button>
          </>
        ) : !preview ? (
          <p className="muted" aria-live="polite">Checking invitation…</p>
        ) : (
          <>
            <h1>Join {preview.workspaceName}</h1>
            <dl className="facts">
              <div><dt>Role</dt><dd>{ROLE_LABELS[preview.role]}</dd></div>
              <div><dt>Expires</dt><dd>{new Date(preview.expiresAt).toLocaleString('en-US')}</dd></div>
            </dl>
            <form className="stack" onSubmit={submit}>
              <label>
                Email
                <input
                  type="email" required autoComplete="email" value={email}
                  onChange={(e) => setEmail(e.target.value)} placeholder="you@company.com"
                />
              </label>
              <label>
                New password (minimum 15 characters)
                <input
                  type="password" required minLength={15} maxLength={128} autoComplete="new-password"
                  value={password} onChange={(e) => setPassword(e.target.value)}
                />
              </label>
              {submitError && <p className="error-box" role="alert">{submitError}</p>}
              <button className="button primary wide" disabled={busy} type="submit">
                {busy ? 'Creating account…' : 'Create account'}
              </button>
            </form>
            <p className="fine-print">
              Invitations are only for creating a new account. If the email already belongs to the
              team, sign in instead of reusing this link.
            </p>
          </>
        )}
      </section>
    </main>
  );
}
