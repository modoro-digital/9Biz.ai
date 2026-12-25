// Pure client helpers + typed fetch wrapper. State that must survive reload
// lives in the HttpOnly cookie; CSRF stays in memory only.

export type Role = 'owner' | 'manager' | 'sales' | 'care' | 'trainer';

export interface SessionInfo {
  memberId: string;
  workspaceId: string;
  role: Role;
  expiresAt: string;
  csrf: string;
}

export interface Lead {
  id: string;
  name: string;
  contact: string | null;
  version: number;
  sample: boolean;
}

export interface LeadPage {
  items: Lead[];
  cursor: string;
  nextAfterId: string | null;
  scopeValidUntil: string | null;
}

export type ChangeType =
  | 'lead.changed'
  | 'lead.created'
  | 'access.changed'
  | 'member.created'
  | 'case.changed'
  | 'channel.changed'
  | 'delivery.changed';

export interface Change {
  v: 1;
  eventId: string;
  workspaceId: string;
  type: ChangeType;
  cursor: string;
  resourceId: string;
  revision: number;
}

export interface ChangesPage {
  items: Change[];
  cursor: string;
  more: boolean;
  scopeValidUntil: string | null;
}

export interface Preview {
  workspaceName: string;
  role: Exclude<Role, 'owner'>;
  expiresAt: string;
}

export interface Accepted {
  id: string;
  role: Exclude<Role, 'owner'>;
  emailVerified: boolean;
}

export interface IssuedInvite {
  id: string;
  expiresAt: string;
  inviteUrl?: string;
}

export interface MemberState {
  memberId: string;
  state: 'active' | 'locked';
  epoch: number;
}

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly requestId: string;

  constructor(status: number, code: string, requestId: string) {
    super(code);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
    this.requestId = requestId;
  }
}

export function parseError(status: number, payload: unknown): ApiError {
  if (payload && typeof payload === 'object') {
    const record = payload as Record<string, unknown>;
    const code = typeof record['code'] === 'string' ? record['code'] : 'UNAVAILABLE';
    const requestId = typeof record['requestId'] === 'string' ? record['requestId'] : 'req-unknown';
    return new ApiError(status, code, requestId);
  }
  return new ApiError(status, status === 401 ? 'SESSION_INVALID' : 'UNAVAILABLE', 'req-unknown');
}

export interface SyncCursor {
  cursor: string | null;
  seen: Record<string, number>;
}

export function emptySync(cursor: string | null = null): SyncCursor {
  return { cursor, seen: {} };
}

export interface ApplyResult {
  state: SyncCursor;
  changedIds: string[];
  cursor: string;
}

/**
 * Deduplicate events by eventId and ignore a lead update whose revision is
 * already in the local list. The server cursor is only stored after the page
 * has been accepted; callers persist it for reconnect.
 */
export function applyChangePage(
  state: SyncCursor,
  page: ChangesPage,
  localLeadVersion: (id: string) => number | undefined,
): ApplyResult {
  const seen: Record<string, number> = { ...state.seen };
  const changed = new Set<string>();
  for (const event of page.items) {
    if (seen[event.eventId] !== undefined) continue;
    seen[event.eventId] = event.revision;
    if (event.type === 'lead.changed' || event.type === 'lead.created') {
      const current = localLeadVersion(event.resourceId);
      if (current === undefined || event.revision > current) changed.add(event.resourceId);
    } else {
      changed.add(event.resourceId);
    }
  }
  const keys = Object.keys(seen);
  if (keys.length > 500) {
    for (const key of keys.slice(0, keys.length - 500)) delete seen[key];
  }
  return { state: { cursor: page.cursor, seen }, changedIds: [...changed], cursor: page.cursor };
}

export function isSessionExpired(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401;
}

export function isCursorReset(error: unknown): boolean {
  return error instanceof ApiError && error.status === 410;
}

const MESSAGES: Record<string, string> = {
  INVALID_REQUEST: 'Yêu cầu không hợp lệ.',
  VALIDATION_FAILED: 'Dữ liệu chưa đúng định dạng hoặc quá ngắn.',
  SESSION_INVALID: 'Phiên đã hết hạn. Vui lòng đăng nhập lại.',
  FORBIDDEN: 'Bạn không có quyền thực hiện thao tác này.',
  ORIGIN_DENIED: 'Nguồn gửi yêu cầu không được phép. Hãy mở ứng dụng từ đúng địa chỉ máy chủ.',
  NOT_FOUND: 'Không tìm thấy dữ liệu trong phạm vi được phép.',
  LOGIN_REQUIRED: 'Email này đã có tài khoản. Hãy đăng nhập thay vì dùng lại lời mời.',
  CONFLICT: 'Dữ liệu đã thay đổi hoặc trùng khóa. Hãy tải lại rồi thử lại.',
  LEAD_CONFLICT: 'Hồ sơ mẫu đã được giao. Hãy chọn hồ sơ khác hoặc xin lời mời mới.',
  INVITE_UNAVAILABLE: 'Lời mời không còn hiệu lực. Hãy xin người quản lý phát mã mới.',
  CURSOR_RESET: 'Mốc đồng bộ đã cũ. Danh sách sẽ được tải lại.',
  VERSION_CONFLICT: 'Phiên bản đã thay đổi. Hãy đọc lại trạng thái trước khi làm tiếp.',
  RATE_LIMITED: 'Bạn thao tác quá nhanh. Vui lòng chờ một lát.',
  UNAVAILABLE: 'Dịch vụ tạm thời chưa sẵn sàng. Dữ liệu chưa được ghi nhận.',
};

export function friendlyError(error: unknown): string {
  if (error instanceof ApiError) {
    const base = MESSAGES[error.code] ?? 'Có lỗi xảy ra.';
    return `${base} (${error.code}, mã ${error.requestId})`;
  }
  return 'Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại.';
}

export function makeIdempotencyKey(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return `req-${crypto.randomUUID()}`;
  }
  return `req-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`;
}

type FetchLike = typeof fetch;
let fetchImpl: FetchLike = (...args) => fetch(...args);

export function setFetchForTests(fake: FetchLike): void {
  fetchImpl = fake;
}

export function resetFetchForTests(): void {
  fetchImpl = (...args) => fetch(...args);
}

export class Api {
  private readonly csrf: () => string | undefined;

  constructor(csrf?: () => string | undefined) {
    this.csrf = csrf ?? (() => undefined);
  }

  private async request<T>(path: string, init: RequestInit = {}, csrf?: string): Promise<T> {
    const headers = new Headers(init.headers);
    if (init.body !== undefined) headers.set('content-type', 'application/json');
    const token = csrf ?? this.csrf();
    if (token) headers.set('x-csrf-token', token);
    let response: Response;
    try {
      response = await fetchImpl(path, { ...init, headers, credentials: 'same-origin' });
    } catch {
      throw new ApiError(0, 'NETWORK', 'req-offline');
    }
    if (!response.ok) {
      const text = await response.text();
      let payload: unknown = null;
      if (text.length > 0) {
        try {
          payload = JSON.parse(text) as unknown;
        } catch {
          payload = null;
        }
      }
      throw parseError(response.status, payload);
    }
    if (response.status === 204) return undefined as T;
    const text = await response.text();
    let payload: unknown = null;
    if (text.length > 0) {
      try {
        payload = JSON.parse(text) as unknown;
      } catch {
        payload = null;
      }
    }
    return payload as T;
  }

  me(): Promise<SessionInfo> {
    return this.request<SessionInfo>('/v1/sessions/current');
  }

  login(email: string, password: string): Promise<SessionInfo> {
    return this.request<SessionInfo>('/v1/sessions', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    });
  }

  logout(csrf: string): Promise<void> {
    return this.request<void>('/v1/sessions/current', { method: 'DELETE' }, csrf);
  }

  preview(token: string): Promise<Preview> {
    return this.request<Preview>('/v1/invites/preview', {
      method: 'POST',
      body: JSON.stringify({ token }),
    });
  }

  accept(token: string, email: string, password: string): Promise<Accepted> {
    return this.request<Accepted>('/v1/invites/accept', {
      method: 'POST',
      body: JSON.stringify({ token, email, password }),
    });
  }

  async allLeads(): Promise<{ items: Lead[]; cursor: string; scopeValidUntil: string | null }> {
    const items: Lead[] = [];
    let afterId: string | null = null;
    let cursor = '';
    let scopeValidUntil: string | null = null;
    let guard = 0;
    do {
      if (guard++ > 1000) throw new ApiError(503, 'UNAVAILABLE', 'req-loop');
      const query: string = afterId ? `?afterId=${encodeURIComponent(afterId)}` : '';
      const page: LeadPage = await this.request<LeadPage>(`/v1/leads${query}`);
      items.push(...page.items);
      cursor = page.cursor;
      scopeValidUntil = page.scopeValidUntil;
      afterId = page.nextAfterId;
    } while (afterId);
    return { items, cursor, scopeValidUntil };
  }

  lead(id: string): Promise<Lead> {
    return this.request<Lead>(`/v1/leads/${encodeURIComponent(id)}`);
  }

  changes(after: string): Promise<ChangesPage> {
    return this.request<ChangesPage>(`/v1/changes?after=${encodeURIComponent(after)}`);
  }

  issueInvite(csrf: string, key: string, role: string, sampleLeadId?: string): Promise<IssuedInvite> {
    const body: Record<string, string> = { role };
    if (sampleLeadId) body['sampleLeadId'] = sampleLeadId;
    return this.request<IssuedInvite>('/v1/invites', {
      method: 'POST',
      headers: { 'Idempotency-Key': key },
      body: JSON.stringify(body),
    }, csrf);
  }

  revokeInvite(csrf: string, id: string): Promise<{ id: string; state: 'revoked' }> {
    return this.request<{ id: string; state: 'revoked' }>(
      `/v1/invites/${encodeURIComponent(id)}/revoke`,
      { method: 'POST' },
      csrf,
    );
  }

  lockMember(csrf: string, id: string): Promise<MemberState> {
    return this.request<MemberState>(
      `/v1/members/${encodeURIComponent(id)}/lock`,
      { method: 'POST' },
      csrf,
    );
  }

  memberState(id: string): Promise<MemberState> {
    return this.request<MemberState>(`/v1/members/${encodeURIComponent(id)}`);
  }
}

export const ROLE_LABELS: Record<Role, string> = {
  owner: 'Chủ doanh nghiệp',
  manager: 'Quản lý',
  sales: 'Kinh doanh',
  care: 'Chăm sóc khách hàng',
  trainer: 'Đào tạo',
};

export function canManage(role: Role): boolean {
  return role === 'owner' || role === 'manager';
}

export function formatDate(value: string | null): string {
  if (!value) return '—';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString('vi-VN');
}
