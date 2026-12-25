import {
  createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode,
} from 'react';
import {
  DEFAULT_LOCALE, LOCALE_STORAGE_KEY, formatDateValue, isLocale, resolveLocale, translate,
  type Locale, type MessageKey, type MessageVars, type Translator,
} from './core';

export * from './core';

interface I18nContextValue {
  locale: Locale;
  setLocale: (locale: Locale) => void;
  t: Translator;
  formatDate: (value: string | null) => string;
}

const I18nContext = createContext<I18nContextValue | null>(null);

function readStoredLocale(): string | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage.getItem(LOCALE_STORAGE_KEY);
  } catch {
    return null;
  }
}

function initialLocale(explicit?: Locale): Locale {
  if (explicit) return explicit;
  if (typeof window === 'undefined') return DEFAULT_LOCALE;
  return resolveLocale(readStoredLocale(), window.navigator.language);
}

interface I18nProviderProps {
  children: ReactNode;
  initialLocale?: Locale;
}

export function I18nProvider({ children, initialLocale: explicit }: I18nProviderProps) {
  const [locale, setLocaleState] = useState<Locale>(() => initialLocale(explicit));

  const setLocale = useCallback((next: Locale) => {
    if (!isLocale(next)) return;
    setLocaleState(next);
    try {
      if (typeof window !== 'undefined') window.localStorage.setItem(LOCALE_STORAGE_KEY, next);
    } catch {
      // Storage can be disabled (private mode); the in-memory choice still works.
    }
  }, []);

  const t = useCallback<Translator>(
    (key: MessageKey, vars?: MessageVars) => translate(locale, key, vars),
    [locale],
  );

  const formatDate = useCallback(
    (value: string | null) => formatDateValue(locale, value),
    [locale],
  );

  useEffect(() => {
    if (typeof document !== 'undefined') document.documentElement.lang = locale;
  }, [locale]);

  const value = useMemo<I18nContextValue>(
    () => ({ locale, setLocale, t, formatDate }),
    [locale, setLocale, t, formatDate],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  const value = useContext(I18nContext);
  if (!value) throw new Error('useI18n must be used inside I18nProvider');
  return value;
}
