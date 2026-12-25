import { en, type MessageKey, type MessageVars } from './messages/en';
import { vi } from './messages/vi';

export type { MessageKey, MessageVars };

export type Locale = 'en' | 'vi';
export type Translator = (key: MessageKey, vars?: MessageVars) => string;

export const SUPPORTED_LOCALES: readonly Locale[] = ['en', 'vi'];
export const DEFAULT_LOCALE: Locale = 'en';
export const LOCALE_STORAGE_KEY = '9biz.locale';

const CATALOGS: Record<Locale, Record<MessageKey, string>> = { en, vi };

export const ROLE_KEYS: Record<'owner' | 'manager' | 'sales' | 'care' | 'trainer', MessageKey> = {
  owner: 'role.owner',
  manager: 'role.manager',
  sales: 'role.sales',
  care: 'role.care',
  trainer: 'role.trainer',
};

export function isLocale(value: unknown): value is Locale {
  return value === 'en' || value === 'vi';
}

export function hasMessage(key: string): key is MessageKey {
  return Object.prototype.hasOwnProperty.call(en, key);
}

export function errorKey(code: string): MessageKey {
  const key = `error.${code}`;
  return hasMessage(key) ? key : 'error.unknown';
}

export function translate(locale: Locale, key: MessageKey, vars?: MessageVars): string {
  const template = CATALOGS[locale][key] ?? en[key] ?? key;
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = vars[name];
    return value === undefined ? match : String(value);
  });
}

/**
 * Explicit stored choice wins; otherwise match the browser's primary language
 * (`vi*` -> `vi`), falling back to English.
 */
export function resolveLocale(
  stored: string | null | undefined,
  browserLanguage?: string | null,
): Locale {
  if (isLocale(stored)) return stored;
  if (browserLanguage && browserLanguage.toLowerCase().startsWith('vi')) return 'vi';
  return DEFAULT_LOCALE;
}

export function formatDateValue(locale: Locale, value: string | null): string {
  if (!value) return '—';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString(locale === 'vi' ? 'vi-VN' : 'en-US');
}
