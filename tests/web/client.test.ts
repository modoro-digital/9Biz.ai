import assert from 'node:assert/strict';
import test from 'node:test';
import {
  Api, ApiError, applyChangePage, emptySync, isCursorReset, isSessionExpired,
  parseError, setFetchForTests, resetFetchForTests,
  type ChangesPage,
} from '../../apps/web/src/client.ts';

test('parseError keeps the server code and request id', () => {
  const error = parseError(410, { code: 'CURSOR_RESET', requestId: 'req-42' });
  assert.equal(error.status, 410);
  assert.equal(error.code, 'CURSOR_RESET');
  assert.equal(error.requestId, 'req-42');
  assert.equal(isCursorReset(error), true);
  assert.equal(isSessionExpired(error), false);
});

test('parseError falls back without trusting arbitrary payload text', () => {
  const error = parseError(401, { message: 'SQLITE_ERROR /secret/path' });
  assert.equal(error.code, 'UNAVAILABLE');
  assert.equal(error.requestId, 'req-unknown');
  assert.equal(isSessionExpired(error), true);
});

test('applyChangePage deduplicates event ids and ignores stale lead revisions', () => {
  const page: ChangesPage = {
    cursor: 'cursor-2',
    more: false,
    scopeValidUntil: null,
    items: [
      { v: 1, eventId: 'ev-1', workspaceId: 'A', type: 'lead.changed', cursor: 'cursor-1', resourceId: 'L1', revision: 3 },
      { v: 1, eventId: 'ev-2', workspaceId: 'A', type: 'lead.changed', cursor: 'cursor-2', resourceId: 'L2', revision: 2 },
      { v: 1, eventId: 'ev-1', workspaceId: 'A', type: 'lead.changed', cursor: 'cursor-2', resourceId: 'L1', revision: 3 },
      { v: 1, eventId: 'ev-3', workspaceId: 'A', type: 'member.created', cursor: 'cursor-2', resourceId: 'U9', revision: 1 },
    ],
  };
  const result = applyChangePage(emptySync('cursor-0'), page, (id) => (id === 'L1' ? 3 : id === 'L2' ? 1 : undefined));
  assert.deepEqual(result.changedIds, ['L2', 'U9']);
  assert.equal(result.cursor, 'cursor-2');
  assert.equal(result.state.cursor, 'cursor-2');

  // Replaying the same page in a new connection (no seen map) is still safe
  // for an unchanged lead because the local revision wins.
  const replay = applyChangePage(emptySync('cursor-0'), page, (id) => (id === 'L1' ? 3 : id === 'L2' ? 1 : undefined));
  assert.deepEqual(replay.changedIds, ['L2', 'U9']);
  // Replaying with the saved seen map reports nothing new.
  const again = applyChangePage(result.state, page, () => 0);
  assert.deepEqual(again.changedIds, []);
  assert.equal(again.cursor, 'cursor-2');
});

test('applyChangePage does not advance seen state before page acceptance', () => {
  const state = emptySync('cursor-0');
  const page: ChangesPage = {
    cursor: 'cursor-1', more: false, scopeValidUntil: null,
    items: [{ v: 1, eventId: 'ev-9', workspaceId: 'A', type: 'lead.created', cursor: 'cursor-1', resourceId: 'L9', revision: 1 }],
  };
  const result = applyChangePage(state, page, () => undefined);
  assert.deepEqual(result.changedIds, ['L9']);
  assert.equal(state.seen['ev-9'], undefined);
  assert.equal(state.cursor, 'cursor-0');
});

test('Api sends CSRF and idempotency headers and maps errors', async () => {
  const calls: Array<{ url: string; init: RequestInit | undefined }> = [];
  setFetchForTests(async (input, init) => {
    calls.push({ url: String(input), init });
    const url = String(input);
    if (url.startsWith('/v1/invites')) {
      return new Response(JSON.stringify({ id: 'I1', expiresAt: '2027-01-02T00:00:00Z', inviteUrl: 'https://localhost:8787/join#token' }), {
        status: 201, headers: { 'content-type': 'application/json' },
      });
    }
    if (url.startsWith('/v1/changes')) {
      return new Response(JSON.stringify({ code: 'CURSOR_RESET', requestId: 'req-7' }), {
        status: 410, headers: { 'content-type': 'application/json' },
      });
    }
    if (url === '/v1/sessions/current') {
      return new Response(null, { status: 204 });
    }
    return new Response(JSON.stringify({ code: 'NOT_FOUND', requestId: 'req-1' }), { status: 404 });
  });
  try {
    const api = new Api(() => 'csrf-from-memory');
    const issued = await api.issueInvite('csrf-explicit', 'key-1', 'sales', 'L1');
    assert.equal(issued.id, 'I1');
    const headers = new Headers(calls[0]?.init?.headers);
    assert.equal(headers.get('x-csrf-token'), 'csrf-explicit');
    assert.equal(headers.get('idempotency-key'), 'key-1');
    assert.equal(headers.get('content-type'), 'application/json');
    assert.equal(calls[0]?.init?.credentials, 'same-origin');
    assert.deepEqual(JSON.parse(String(calls[0]?.init?.body)), { role: 'sales', sampleLeadId: 'L1' });

    await assert.rejects(() => api.changes('old'), (error: unknown) => {
      assert.ok(error instanceof ApiError);
      assert.equal(error.status, 410);
      assert.equal(error.code, 'CURSOR_RESET');
      assert.equal(error.requestId, 'req-7');
      return true;
    });

    const result = await api.logout('csrf-explicit');
    assert.equal(result, undefined);
    const logoutHeaders = new Headers(calls[2]?.init?.headers);
    assert.equal(logoutHeaders.get('x-csrf-token'), 'csrf-explicit');
    assert.equal(calls[2]?.init?.method, 'DELETE');
  } finally {
    resetFetchForTests();
  }
});
