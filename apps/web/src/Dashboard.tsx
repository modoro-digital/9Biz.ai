import { useCallback, useEffect, useMemo, useRef, useState, type FormEvent } from 'react';
import {
  Check, Copy, Lock, LogOut, RefreshCw, ShieldCheck, UserPlus, Wifi, WifiOff,
} from 'lucide-react';
import {
  Api, applyChangePage, canManage, emptySync, friendlyError,
  isCursorReset, isSessionExpired, makeIdempotencyKey,
  type IssuedInvite, type Lead, type MemberState, type SessionInfo, type SyncCursor,
} from './client';
import { ROLE_KEYS, useI18n } from './i18n';
import { LanguageSwitch } from './i18n/LanguageSwitch';

interface Props {
  session: SessionInfo;
  onSessionExpired: () => void;
  onLogout: () => Promise<void>;
}

type SyncStatus = 'connecting' | 'live' | 'offline';
type InviteRole = 'sales' | 'care' | 'manager' | 'trainer';

export function Dashboard({ session, onSessionExpired, onLogout }: Props) {
  const { t, formatDate } = useI18n();
  const api = useMemo(() => new Api(() => session.csrf), [session.csrf]);
  const [leads, setLeads] = useState<Lead[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [scopeUntil, setScopeUntil] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [syncStatus, setSyncStatus] = useState<SyncStatus>('connecting');
  const [ready, setReady] = useState(false);
  const [wsEpoch, setWsEpoch] = useState(0);
  const [loggingOut, setLoggingOut] = useState(false);

  const aliveRef = useRef(true);
  const cursorRef = useRef<string | null>(null);
  const syncRef = useRef<SyncCursor>(emptySync());
  const leadsRef = useRef<Lead[]>([]);
  const catchUpBusy = useRef(false);
  const catchUpPending = useRef(false);

  useEffect(() => {
    leadsRef.current = leads;
  }, [leads]);

  useEffect(() => {
    aliveRef.current = true;
    return () => { aliveRef.current = false; };
  }, []);

  const loadSnapshot = useCallback(async (keepSelection = true) => {
    try {
      const page = await api.allLeads();
      if (!aliveRef.current) return;
      setLeads(page.items);
      setScopeUntil(page.scopeValidUntil);
      cursorRef.current = page.cursor;
      syncRef.current = emptySync(page.cursor);
      if (!keepSelection) setSelectedId(null);
      setReady(true);
      setError(null);
    } catch (err) {
      if (!aliveRef.current) return;
      if (isSessionExpired(err)) { onSessionExpired(); return; }
      setError(friendlyError(err, t));
    }
  }, [api, onSessionExpired, t]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    void loadSnapshot(true).finally(() => {
      if (active) setLoading(false);
    });
    return () => { active = false; };
  }, [loadSnapshot]);

  const refreshNow = async () => {
    setRefreshing(true);
    setError(null);
    await loadSnapshot(true);
    setRefreshing(false);
    setWsEpoch((value) => value + 1);
  };

  const catchUp = useCallback(async () => {
    if (catchUpBusy.current) {
      catchUpPending.current = true;
      return;
    }
    catchUpBusy.current = true;
    try {
      do {
        catchUpPending.current = false;
        let cursor = cursorRef.current;
        if (!cursor) {
          await loadSnapshot(true);
          break;
        }
        let changedAny = false;
        for (let guard = 0; guard < 200; guard += 1) {
          const page = await api.changes(cursor);
          if (!aliveRef.current) return;
          const result = applyChangePage(
            syncRef.current,
            page,
            (id) => leadsRef.current.find((lead) => lead.id === id)?.version,
          );
          syncRef.current = result.state;
          cursor = result.cursor;
          if (result.changedIds.length > 0) changedAny = true;
          if (!page.more) break;
        }
        cursorRef.current = cursor;
        if (changedAny) {
          // Re-read only the permitted list after events; /changes has no payload.
          const snapshot = await api.allLeads();
          if (!aliveRef.current) return;
          setLeads(snapshot.items);
          setScopeUntil(snapshot.scopeValidUntil);
          cursorRef.current = snapshot.cursor;
          syncRef.current = emptySync(snapshot.cursor);
        }
      } while (catchUpPending.current);
    } catch (err) {
      if (!aliveRef.current) return;
      if (isSessionExpired(err)) { onSessionExpired(); return; }
      if (isCursorReset(err)) {
        try {
          const snapshot = await api.allLeads();
          if (!aliveRef.current) return;
          setLeads(snapshot.items);
          setScopeUntil(snapshot.scopeValidUntil);
          cursorRef.current = snapshot.cursor;
          syncRef.current = emptySync(snapshot.cursor);
          setNotice(t('dashboard.syncNotice'));
          setWsEpoch((value) => value + 1);
        } catch (inner) {
          if (isSessionExpired(inner)) onSessionExpired();
          else setError(friendlyError(inner, t));
        }
      } else {
        setError(friendlyError(err, t));
      }
    } finally {
      catchUpBusy.current = false;
    }
  }, [api, loadSnapshot, onSessionExpired, t]);

  useEffect(() => {
    if (!ready) return;
    let disposed = false;
    let socket: WebSocket | null = null;
    let retryTimer: number | undefined;
    let intentionalClose = false;

    const connect = () => {
      if (disposed) return;
      const after = cursorRef.current;
      if (!after) {
        retryTimer = window.setTimeout(connect, 400);
        return;
      }
      setSyncStatus('connecting');
      const scheme = window.location.protocol === 'https:' ? 'wss' : 'ws';
      const url = `${scheme}://${window.location.host}/v1/events?after=${encodeURIComponent(after)}`;
      socket = new WebSocket(url);
      socket.onmessage = (event: MessageEvent) => {
        if (disposed) return;
        let message: unknown;
        try {
          message = JSON.parse(String(event.data)) as unknown;
        } catch {
          return;
        }
        if (!message || typeof message !== 'object') return;
        const record = message as Record<string, unknown>;
        if (record['v'] !== 1) return;
        if (record['type'] === 'ready') {
          setSyncStatus('live');
          void catchUp();
          return;
        }
        if (record['type'] === 'sync.required') {
          intentionalClose = true;
          socket?.close();
          setSyncStatus('connecting');
          void loadSnapshot(true).then(() => setWsEpoch((value) => value + 1));
          return;
        }
        if (typeof record['eventId'] === 'string') {
          void catchUp();
        }
      };
      socket.onerror = () => {
        if (!disposed) setSyncStatus('offline');
      };
      socket.onclose = () => {
        if (disposed || intentionalClose) return;
        setSyncStatus('offline');
        retryTimer = window.setTimeout(() => {
          if (disposed) return;
          api.me().then(() => setWsEpoch((value) => value + 1)).catch((err: unknown) => {
            if (isSessionExpired(err)) onSessionExpired();
            else setWsEpoch((value) => value + 1);
          });
        }, 1800);
      };
    };
    connect();
    return () => {
      disposed = true;
      intentionalClose = true;
      if (retryTimer !== undefined) window.clearTimeout(retryTimer);
      socket?.close();
    };
  }, [ready, wsEpoch, api, catchUp, loadSnapshot, onSessionExpired]);

  const selectedLead = leads.find((lead) => lead.id === selectedId) ?? leads[0] ?? null;

  const logout = async () => {
    if (loggingOut) return;
    setLoggingOut(true);
    try {
      await onLogout();
    } catch (err) {
      setError(friendlyError(err, t));
      setLoggingOut(false);
    }
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-brand">
          <span className="brand-mark small" aria-hidden="true"><ShieldCheck size={18} /></span>
          <div>
            <strong>{session.workspaceId}</strong>
            <span className="muted-inline"> · {t(ROLE_KEYS[session.role])}</span>
          </div>
        </div>
        <div className="topbar-actions">
          <span className={`sync-pill ${syncStatus}`} title={t('dashboard.syncTitle')}>
            {syncStatus === 'live' ? <Wifi size={14} /> : <WifiOff size={14} />}
            {syncStatus === 'live'
              ? t('dashboard.syncLive')
              : syncStatus === 'connecting'
                ? t('dashboard.syncConnecting')
                : t('dashboard.syncOffline')}
          </span>
          <LanguageSwitch />
          <button className="button ghost" onClick={() => void refreshNow()} disabled={refreshing}>
            <RefreshCw size={15} className={refreshing ? 'spin' : ''} /> {t('dashboard.reload')}
          </button>
          <button className="button ghost" onClick={() => void logout()} disabled={loggingOut}>
            <LogOut size={15} /> {loggingOut ? t('dashboard.signingOut') : t('dashboard.signOut')}
          </button>
        </div>
      </header>

      <main className="workspace-grid">
        <section className="panel">
          <div className="panel-head">
            <div>
              <p className="eyebrow">{t('dashboard.crmEyebrow')}</p>
              <h2>{t('dashboard.customerRecords')}</h2>
            </div>
            <span className="count-chip">{leads.length}</span>
          </div>
          {loading ? (
            <p className="muted" aria-live="polite">{t('dashboard.loadingRecords')}</p>
          ) : error ? (
            <p className="error-box" role="alert">{error}</p>
          ) : leads.length === 0 ? (
            <p className="muted">{t('dashboard.emptyRecords')}</p>
          ) : (
            <ul className="lead-list">
              {leads.map((lead) => (
                <li key={lead.id}>
                  <button
                    className={`lead-row ${selectedLead?.id === lead.id ? 'active' : ''}`}
                    onClick={() => setSelectedId(lead.id)}
                  >
                    <span className="lead-avatar" aria-hidden="true">{lead.name.trim().slice(0, 1).toUpperCase()}</span>
                    <span className="lead-row-text">
                      <strong>{lead.name}</strong>
                      <span className="muted-inline">{lead.id} · v{lead.version}</span>
                    </span>
                    {lead.sample && <span className="tag">{t('dashboard.sampleTag')}</span>}
                  </button>
                </li>
              ))}
            </ul>
          )}
          <p className="fine-print">
            {t('dashboard.readScopeLabel', {
              scope: session.role === 'trainer'
                ? t('dashboard.scopeTrainer')
                : canManage(session.role) ? t('dashboard.scopeManager') : t('dashboard.scopeAssigned'),
            })}{' '}
            {scopeUntil
              ? t('dashboard.scopeUntil', { date: formatDate(scopeUntil) })
              : t('dashboard.noScopeUntil')}
          </p>
        </section>

        <section className="panel detail-panel">
          <div className="panel-head">
            <div>
              <p className="eyebrow">{t('dashboard.selectedRecord')}</p>
              <h2>{selectedLead ? selectedLead.name : t('dashboard.customerDetail')}</h2>
            </div>
          </div>
          {selectedLead ? (
            <dl className="facts wide-facts">
              <div><dt>{t('dashboard.recordId')}</dt><dd>{selectedLead.id}</dd></div>
              <div><dt>{t('dashboard.version')}</dt><dd>{selectedLead.version}</dd></div>
              <div><dt>{t('dashboard.contact')}</dt><dd>{selectedLead.contact ?? t('dashboard.notSet')}</dd></div>
              <div><dt>{t('dashboard.type')}</dt><dd>{selectedLead.sample ? t('dashboard.sampleRecord') : t('dashboard.realRecord')}</dd></div>
            </dl>
          ) : (
            <p className="muted">{t('dashboard.selectRecord')}</p>
          )}
          {notice && <p className="notice-box" role="status">{notice}</p>}
          <p className="fine-print">{t('dashboard.cursorNote')}</p>
        </section>

        {canManage(session.role) && (
          <>
            <InvitePanel
              api={api}
              csrf={session.csrf}
              leads={leads}
              onSessionExpired={onSessionExpired}
              onNotice={setNotice}
            />
            <LockPanel api={api} csrf={session.csrf} onSessionExpired={onSessionExpired} />
          </>
        )}
      </main>
    </div>
  );
}

interface InvitePanelProps {
  api: Api;
  csrf: string;
  leads: Lead[];
  onSessionExpired: () => void;
  onNotice: (message: string) => void;
}

function InvitePanel({ api, csrf, leads, onSessionExpired, onNotice }: InvitePanelProps) {
  const { t, formatDate } = useI18n();
  const [role, setRole] = useState<InviteRole>('sales');
  const [sampleLeadId, setSampleLeadId] = useState('L1');
  const [issued, setIssued] = useState<IssuedInvite | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState(false);
  const frontline = role === 'sales' || role === 'care';
  const sampleChoices = leads.filter((lead) => lead.sample);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError(null);
    setCopied(false);
    try {
      const result = await api.issueInvite(
        csrf,
        makeIdempotencyKey(),
        role,
        frontline && sampleLeadId.trim() ? sampleLeadId.trim() : undefined,
      );
      setIssued(result);
      onNotice(result.inviteUrl
        ? t('dashboard.inviteIssued')
        : t('dashboard.inviteAlreadyIssued'));
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err, t));
    } finally {
      setBusy(false);
    }
  };

  const copy = async () => {
    if (!issued?.inviteUrl) return;
    try {
      await navigator.clipboard.writeText(issued.inviteUrl);
      setCopied(true);
    } catch {
      setError(t('dashboard.copyBlocked'));
    }
  };

  const revoke = async () => {
    if (!issued || busy) return;
    setBusy(true);
    setError(null);
    try {
      await api.revokeInvite(csrf, issued.id);
      setIssued(null);
      onNotice(t('dashboard.inviteRevoked'));
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err, t));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="panel">
      <div className="panel-head">
        <div>
          <p className="eyebrow">{t('dashboard.inviteEyebrow')}</p>
          <h2>{t('dashboard.inviteTitle')}</h2>
        </div>
        <UserPlus size={18} />
      </div>
      <form className="stack" onSubmit={submit}>
        <div className="form-row">
          <label>
            {t('dashboard.role')}
            <select value={role} onChange={(e) => setRole(e.target.value as InviteRole)}>
              <option value="sales">{t('dashboard.optionSales')}</option>
              <option value="care">{t('dashboard.optionCare')}</option>
              <option value="manager">{t('dashboard.optionManager')}</option>
              <option value="trainer">{t('dashboard.optionTrainer')}</option>
            </select>
          </label>
          <label>
            {t('dashboard.sampleLeadLabel')}
            <input
              list="sample-leads"
              value={sampleLeadId}
              disabled={!frontline}
              onChange={(e) => setSampleLeadId(e.target.value)}
              placeholder={frontline ? 'L1' : t('dashboard.sampleLeadNotApplicable')}
            />
            <datalist id="sample-leads">
              {sampleChoices.map((lead) => <option key={lead.id} value={lead.id}>{lead.name}</option>)}
            </datalist>
          </label>
        </div>
        <p className="fine-print">
          {t('dashboard.inviteNote')}
        </p>
        {error && <p className="error-box" role="alert">{error}</p>}
        <div className="button-row">
          <button className="button primary" type="submit" disabled={busy}>
            {busy ? t('dashboard.issuing') : t('dashboard.issueInvite')}
          </button>
          {issued && (
            <button className="button secondary" type="button" onClick={() => void revoke()} disabled={busy}>
              {t('dashboard.revoke', { id: issued.id })}
            </button>
          )}
        </div>
      </form>
      {issued && (
        <div className="invite-result">
          <div className="invite-meta">
            <span>{t('dashboard.invitationCode')} <strong>{issued.id}</strong></span>
            <span>{t('dashboard.expires', { date: formatDate(issued.expiresAt) })}</span>
          </div>
          {issued.inviteUrl ? (
            <>
              <code className="invite-url">{issued.inviteUrl}</code>
              <button className="button ghost" type="button" onClick={() => void copy()}>
                {copied ? <Check size={15} /> : <Copy size={15} />}
                {copied ? t('dashboard.copied') : t('dashboard.copyLink')}
              </button>
            </>
          ) : (
            <p className="muted">{t('dashboard.inviteSecretNote')}</p>
          )}
        </div>
      )}
    </section>
  );
}

interface LockPanelProps {
  api: Api;
  csrf: string;
  onSessionExpired: () => void;
}

function LockPanel({ api, csrf, onSessionExpired }: LockPanelProps) {
  const { t } = useI18n();
  const [memberId, setMemberId] = useState('');
  const [result, setResult] = useState<MemberState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const lock = async (event: FormEvent) => {
    event.preventDefault();
    const id = memberId.trim();
    if (!id || busy) return;
    setBusy(true);
    setError(null);
    setResult(null);
    try {
      setResult(await api.lockMember(csrf, id));
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err, t));
    } finally {
      setBusy(false);
    }
  };

  const check = async () => {
    const id = memberId.trim();
    if (!id || busy) return;
    setBusy(true);
    setError(null);
    try {
      setResult(await api.memberState(id));
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err, t));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="panel">
      <div className="panel-head">
        <div>
          <p className="eyebrow">{t('dashboard.lockEyebrow')}</p>
          <h2>{t('dashboard.lockTitle')}</h2>
        </div>
        <Lock size={18} />
      </div>
      <form className="stack" onSubmit={lock}>
        <label>
          {t('dashboard.memberId')}
          <input
            value={memberId} onChange={(e) => setMemberId(e.target.value)}
            placeholder={t('dashboard.memberIdPlaceholder')}
          />
        </label>
        {error && <p className="error-box" role="alert">{error}</p>}
        <div className="button-row">
          <button className="button primary" type="submit" disabled={busy || !memberId.trim()}>
            {t('dashboard.lockAccount')}
          </button>
          <button className="button secondary" type="button" onClick={() => void check()} disabled={busy || !memberId.trim()}>
            {t('dashboard.readState')}
          </button>
        </div>
      </form>
      {result && (
        <p className="notice-box" role="status">
          {t('dashboard.memberStateLine', {
            id: result.memberId,
            state: result.state,
            epoch: result.epoch,
          })}
        </p>
      )}
      <p className="fine-print">
        {t('dashboard.lockNote')}
      </p>
    </section>
  );
}
