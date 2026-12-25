import { useCallback, useEffect, useMemo, useState } from 'react';
import { Api, friendlyError, isSessionExpired, type SessionInfo } from './client';
import { Dashboard } from './Dashboard';
import { useI18n } from './i18n';
import { JoinScreen } from './JoinScreen';
import { LoginScreen } from './LoginScreen';

function joinTokenFromLocation(): string | null {
  if (window.location.pathname === '/join' || window.location.pathname === '/join/') {
    return window.location.hash.replace(/^#/, '');
  }
  return null;
}

export function App() {
  const { t } = useI18n();
  const [joinToken, setJoinToken] = useState<string | null>(() => joinTokenFromLocation());
  const [session, setSession] = useState<SessionInfo | null>(null);
  const [booting, setBooting] = useState(true);
  const [bootError, setBootError] = useState<string | null>(null);
  const api = useMemo(() => new Api(() => session?.csrf), [session?.csrf]);

  useEffect(() => {
    document.title = t('app.documentTitle');
  }, [t]);

  useEffect(() => {
    if (joinToken !== null) {
      setBooting(false);
      return;
    }
    let active = true;
    api.me().then((current) => {
      if (active) setSession(current);
    }).catch((error: unknown) => {
      if (!active) return;
      if (!isSessionExpired(error)) setBootError(friendlyError(error, t));
    }).finally(() => {
      if (active) setBooting(false);
    });
    return () => { active = false; };
  }, [api, joinToken, t]);

  const goToLogin = useCallback(() => {
    window.history.replaceState(null, '', '/');
    setJoinToken(null);
    setBootError(null);
  }, []);

  const onSessionExpired = useCallback(() => {
    setSession(null);
    setBootError(t('app.sessionExpired'));
  }, [t]);

  const logout = useCallback(async () => {
    if (!session) return;
    await api.logout(session.csrf);
    setSession(null);
    setBootError(null);
  }, [api, session]);

  if (joinToken !== null) {
    return <JoinScreen token={joinToken} onGoToLogin={goToLogin} />;
  }
  if (booting) {
    return (
      <main className="auth-shell">
        <section className="auth-card">
          <p className="muted" aria-live="polite">{t('app.restoring')}</p>
        </section>
      </main>
    );
  }
  if (!session) {
    return <LoginScreen onSignedIn={setSession} bootError={bootError} />;
  }
  return (
    <Dashboard
      key={session.memberId}
      session={session}
      onSessionExpired={onSessionExpired}
      onLogout={logout}
    />
  );
}
