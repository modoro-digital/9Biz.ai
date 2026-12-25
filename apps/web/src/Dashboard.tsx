import { useCallback, useEffect, useMemo, useRef, useState, type FormEvent } from 'react';
import {
  Check, Copy, Lock, LogOut, RefreshCw, ShieldCheck, UserPlus, Wifi, WifiOff,
} from 'lucide-react';
import {
  Api, ROLE_LABELS, applyChangePage, canManage, emptySync, formatDate, friendlyError,
  isCursorReset, isSessionExpired, makeIdempotencyKey,
  type IssuedInvite, type Lead, type MemberState, type SessionInfo, type SyncCursor,
} from './client';

interface Props {
  session: SessionInfo;
  onSessionExpired: () => void;
  onLogout: () => Promise<void>;
}

type SyncStatus = 'connecting' | 'live' | 'offline';
type InviteRole = 'sales' | 'care' | 'manager' | 'trainer';

export function Dashboard({ session, onSessionExpired, onLogout }: Props) {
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
      setError(friendlyError(err));
    }
  }, [api, onSessionExpired]);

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
          setNotice('The old sync cursor was replaced with a fresh snapshot within the current permissions.');
          setWsEpoch((value) => value + 1);
        } catch (inner) {
          if (isSessionExpired(inner)) onSessionExpired();
          else setError(friendlyError(inner));
        }
      } else {
        setError(friendlyError(err));
      }
    } finally {
      catchUpBusy.current = false;
    }
  }, [api, loadSnapshot, onSessionExpired]);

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
      setError(friendlyError(err));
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
            <span className="muted-inline"> · {ROLE_LABELS[session.role]}</span>
          </div>
        </div>
        <div className="topbar-actions">
          <span className={`sync-pill ${syncStatus}`} title="The WebSocket only signals that changes exist; data is always re-read through the permission-checked API.">
            {syncStatus === 'live' ? <Wifi size={14} /> : <WifiOff size={14} />}
            {syncStatus === 'live' ? 'Live sync' : syncStatus === 'connecting' ? 'Connecting…' : 'Offline, retrying'}
          </span>
          <button className="button ghost" onClick={() => void refreshNow()} disabled={refreshing}>
            <RefreshCw size={15} className={refreshing ? 'spin' : ''} /> Reload
          </button>
          <button className="button ghost" onClick={() => void logout()} disabled={loggingOut}>
            <LogOut size={15} /> {loggingOut ? 'Signing out…' : 'Sign out'}
          </button>
        </div>
      </header>

      <main className="workspace-grid">
        <section className="panel">
          <div className="panel-head">
            <div>
              <p className="eyebrow">M02 · Permission-filtered CRM</p>
              <h2>Customer records</h2>
            </div>
            <span className="count-chip">{leads.length}</span>
          </div>
          {loading ? (
            <p className="muted" aria-live="polite">Loading permitted records…</p>
          ) : error ? (
            <p className="error-box" role="alert">{error}</p>
          ) : leads.length === 0 ? (
            <p className="muted">No records in this account's scope.</p>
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
                    {lead.sample && <span className="tag">Sample</span>}
                  </button>
                </li>
              ))}
            </ul>
          )}
          <p className="fine-print">
            Read scope: {session.role === 'trainer' ? 'granted records only, within their time limit' : canManage(session.role) ? 'the whole workspace' : 'assigned records only'}.
            {scopeUntil ? ` Temporary read access ends at ${formatDate(scopeUntil)}.` : ' No temporary read access.'}
          </p>
        </section>

        <section className="panel detail-panel">
          <div className="panel-head">
            <div>
              <p className="eyebrow">Selected record</p>
              <h2>{selectedLead ? selectedLead.name : 'Customer detail'}</h2>
            </div>
          </div>
          {selectedLead ? (
            <dl className="facts wide-facts">
              <div><dt>Record ID</dt><dd>{selectedLead.id}</dd></div>
              <div><dt>Version</dt><dd>{selectedLead.version}</dd></div>
              <div><dt>Contact</dt><dd>{selectedLead.contact ?? 'Not set'}</dd></div>
              <div><dt>Type</dt><dd>{selectedLead.sample ? 'Sample record' : 'Real record'}</dd></div>
            </dl>
          ) : (
            <p className="muted">Select a record from the list on the left.</p>
          )}
          {notice && <p className="notice-box" role="status">{notice}</p>}
          <p className="fine-print">
            Changing the assignee or locking an account invalidates the old sync cursor. When a
            410 error is returned, the UI reloads the list instead of keeping stale data.
          </p>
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
        ? 'A new invitation was issued. The link is shown only once.'
        : 'This invitation was issued earlier; the secret token cannot be returned again.');
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err));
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
      setError('The browser blocked automatic copying. Select and copy the link below.');
    }
  };

  const revoke = async () => {
    if (!issued || busy) return;
    setBusy(true);
    setError(null);
    try {
      await api.revokeInvite(csrf, issued.id);
      setIssued(null);
      onNotice('Pending invitation revoked.');
    } catch (err) {
      if (isSessionExpired(err)) onSessionExpired();
      else setError(friendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="panel">
      <div className="panel-head">
        <div>
          <p className="eyebrow">M01 · Issue and revoke invitations</p>
          <h2>Invite a member</h2>
        </div>
        <UserPlus size={18} />
      </div>
      <form className="stack" onSubmit={submit}>
        <div className="form-row">
          <label>
            Role
            <select value={role} onChange={(e) => setRole(e.target.value as InviteRole)}>
              <option value="sales">Sales</option>
              <option value="care">Customer care</option>
              <option value="manager">Manager</option>
              <option value="trainer">Trainer</option>
            </select>
          </label>
          <label>
            Sample record to assign
            <input
              list="sample-leads"
              value={sampleLeadId}
              disabled={!frontline}
              onChange={(e) => setSampleLeadId(e.target.value)}
              placeholder={frontline ? 'L1' : 'Not applicable'}
            />
            <datalist id="sample-leads">
              {sampleChoices.map((lead) => <option key={lead.id} value={lead.id}>{lead.name}</option>)}
            </datalist>
          </label>
        </div>
        <p className="fine-print">
          Only Sales and Customer care can be assigned a sample record. Managers can invite only with an active authorization.
        </p>
        {error && <p className="error-box" role="alert">{error}</p>}
        <div className="button-row">
          <button className="button primary" type="submit" disabled={busy}>
            {busy ? 'Issuing…' : 'Issue invitation'}
          </button>
          {issued && (
            <button className="button secondary" type="button" onClick={() => void revoke()} disabled={busy}>
              Revoke {issued.id}
            </button>
          )}
        </div>
      </form>
      {issued && (
        <div className="invite-result">
          <div className="invite-meta">
            <span>Invitation code <strong>{issued.id}</strong></span>
            <span>Expires {formatDate(issued.expiresAt)}</span>
          </div>
          {issued.inviteUrl ? (
            <>
              <code className="invite-url">{issued.inviteUrl}</code>
              <button className="button ghost" type="button" onClick={() => void copy()}>
                {copied ? <Check size={15} /> : <Copy size={15} />}
                {copied ? 'Copied' : 'Copy link'}
              </button>
            </>
          ) : (
            <p className="muted">The secret token is returned only once for a new invitation. If lost, revoke it and issue a new one.</p>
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
      else setError(friendlyError(err));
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
      else setError(friendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="panel">
      <div className="panel-head">
        <div>
          <p className="eyebrow">M01 · Lock and revoke sessions</p>
          <h2>Lock member</h2>
        </div>
        <Lock size={18} />
      </div>
      <form className="stack" onSubmit={lock}>
        <label>
          Member ID
          <input
            value={memberId} onChange={(e) => setMemberId(e.target.value)}
            placeholder="Paste the member ID received after accepting an invitation"
          />
        </label>
        {error && <p className="error-box" role="alert">{error}</p>}
        <div className="button-row">
          <button className="button primary" type="submit" disabled={busy || !memberId.trim()}>
            Lock account
          </button>
          <button className="button secondary" type="button" onClick={() => void check()} disabled={busy || !memberId.trim()}>
            Read state
          </button>
        </div>
      </form>
      {result && (
        <p className="notice-box" role="status">
          <strong>{result.memberId}</strong> · status <strong>{result.state}</strong> · epoch {result.epoch}
        </p>
      )}
      <p className="fine-print">
        Locking increments the auth epoch, revokes current sessions and blocks assigned records. If the
        response is lost, read the state again before reporting completion.
      </p>
    </section>
  );
}
