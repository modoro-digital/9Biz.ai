import { useI18n, type Locale } from './index';

const OPTIONS: Array<{ locale: Locale; labelKey: 'language.en' | 'language.vi' }> = [
  { locale: 'en', labelKey: 'language.en' },
  { locale: 'vi', labelKey: 'language.vi' },
];

export function LanguageSwitch({ className = '' }: { className?: string }) {
  const { locale, setLocale, t } = useI18n();
  return (
    <div
      className={`lang-switch ${className}`.trim()}
      role="group"
      aria-label={t('language.label')}
    >
      {OPTIONS.map((option) => (
        <button
          key={option.locale}
          type="button"
          className={locale === option.locale ? 'active' : ''}
          aria-pressed={locale === option.locale}
          onClick={() => setLocale(option.locale)}
        >
          {t(option.labelKey)}
        </button>
      ))}
    </div>
  );
}
