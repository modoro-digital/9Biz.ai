import { useEffect } from 'react';
import { useI18n } from '../../../web/src/i18n';
import { LanguageSwitch } from '../../../web/src/i18n/LanguageSwitch';

export function App() {
  const { t } = useI18n();
  const base = `${window.location.protocol}//${window.location.hostname || 'localhost'}:8787`;

  useEffect(() => {
    document.title = t('desktop.documentTitle');
  }, [t]);

  return (
    <main className="desktop-shell">
      <section className="desktop-card">
        <div className="desktop-top"><LanguageSwitch /></div>
        <p className="eyebrow">{t('desktop.eyebrow')}</p>
        <h1>{t('desktop.title')}</h1>
        <p>{t('desktop.body')}</p>
        <ol>
          <li>{t('desktop.step1')}</li>
          <li>{t('desktop.step2', { base })}</li>
          <li>{t('desktop.step3')}</li>
        </ol>
        <p className="note">{t('desktop.note')}</p>
        <a className="link-button" href={`${base}/`}>{t('desktop.openDashboard')}</a>
      </section>
    </main>
  );
}
