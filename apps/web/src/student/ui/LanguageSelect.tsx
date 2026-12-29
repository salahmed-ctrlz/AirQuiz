import { LOCALE_NAMES, LOCALES, type Locale, locale } from '@shared/i18n';
import { setLocale, t } from '../i18n';

export function LanguageSelect() {
  return (
    <select
      class="language"
      aria-label={t('language')}
      value={locale.value}
      onChange={(e) => setLocale(e.currentTarget.value as Locale)}
    >
      {LOCALES.map((code) => (
        <option key={code} value={code} lang={code}>
          {LOCALE_NAMES[code]}
        </option>
      ))}
    </select>
  );
}
