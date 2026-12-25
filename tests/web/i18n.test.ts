import assert from 'node:assert/strict';
import test from 'node:test';
import {
  DEFAULT_LOCALE, ROLE_KEYS, errorKey, formatDateValue, resolveLocale, translate,
} from '../../apps/web/src/i18n/core.ts';
import { en } from '../../apps/web/src/i18n/messages/en.ts';
import { vi } from '../../apps/web/src/i18n/messages/vi.ts';

test('locale catalogues cover the same keys and default to English', () => {
  assert.equal(DEFAULT_LOCALE, 'en');
  assert.deepEqual(Object.keys(vi).sort(), Object.keys(en).sort());
  assert.equal(translate('en', 'login.title'), 'Business sign-in');
  assert.equal(translate('vi', 'login.title'), vi['login.title']);
  assert.notEqual(translate('vi', 'login.title'), translate('en', 'login.title'));
  assert.equal(translate('en', ROLE_KEYS.owner), 'Owner');
  assert.equal(translate('vi', ROLE_KEYS.owner), vi[ROLE_KEYS.owner]);
});

test('translate interpolates variables and handles optional vars', () => {
  assert.equal(
    translate('en', 'join.roleRecorded', { role: 'Sales' }),
    'Role Sales has been recorded. Sign in to open the records assigned to you.',
  );
  const localized = translate('vi', 'dashboard.revoke', { id: 'I-1' });
  assert.ok(localized.includes('I-1'));
  assert.notEqual(localized, vi['dashboard.revoke']);
  assert.equal(translate('en', 'app.restoring'), 'Restoring session…');
});

test('locale resolution prefers stored choice, then browser language, then English', () => {
  assert.equal(resolveLocale('vi', 'en-US'), 'vi');
  assert.equal(resolveLocale('en', 'vi-VN'), 'en');
  assert.equal(resolveLocale(null, 'vi-VN'), 'vi');
  assert.equal(resolveLocale(undefined, 'en-US'), 'en');
  assert.equal(resolveLocale('bogus', 'vi-VN'), 'vi');
  assert.equal(resolveLocale(null, undefined), 'en');
});

test('unknown server error codes fall back to a safe message key', () => {
  assert.equal(errorKey('SESSION_INVALID'), 'error.SESSION_INVALID');
  assert.equal(errorKey('SOMETHING_NEW'), 'error.unknown');
  assert.equal(translate('vi', errorKey('SESSION_INVALID')), vi['error.SESSION_INVALID']);
  assert.notEqual(
    translate('vi', errorKey('SESSION_INVALID')),
    translate('en', errorKey('SESSION_INVALID')),
  );
  assert.equal(
    translate('en', 'error.detail', { message: 'Invalid request.', code: 'INVALID_REQUEST', requestId: 'req-1' }),
    'Invalid request. (INVALID_REQUEST, request req-1)',
  );
});

test('formatDateValue handles API dates, missing values and invalid input', () => {
  assert.equal(formatDateValue('en', null), '—');
  assert.equal(formatDateValue('vi', ''), '—');
  assert.equal(formatDateValue('en', 'not-a-date'), 'not-a-date');
  assert.notEqual(formatDateValue('en', '2027-01-02T00:00:00Z'), '—');
});
