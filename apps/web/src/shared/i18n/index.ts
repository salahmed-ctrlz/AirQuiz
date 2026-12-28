import { signal } from '@preact/signals';

export const LOCALES = ['en', 'fr', 'ar', 'es'] as const;
export type Locale = (typeof LOCALES)[number];
export const LOCALE_NAMES: Record<Locale, string> = {
  en: 'English',
  fr: 'Français',
  ar: 'العربية',
  es: 'Español',
};

/** A plural entry; `other` is required, the rest follow CLDR (Arabic uses all six). */
export type Plural = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };
export type Message = string | Plural;
export type Messages = Record<string, Message>;
type Values = Record<string, string | number>;

const KEY = 'airquiz.locale';
export const locale = signal<Locale>('en');

function preferred(): Locale {
  const known = (v: string | null | undefined): v is Locale => LOCALES.includes(v as Locale);
  try {
    const saved = localStorage.getItem(KEY);
    if (known(saved)) return saved;
  } catch {
    // Storage can be blocked; fall through to the browser language.
  }
  return navigator.languages.map((l) => l.slice(0, 2)).find(known) ?? 'en';
}

/**
 * Each app owns its strings. English is bundled; the others load on demand.
 * `t('key', { count: 3, name: 'Lina' })` fills `{name}` and picks a plural by `count`.
 */
export function createI18n<M extends Messages>(
  en: M,
  loaders: Record<Exclude<Locale, 'en'>, () => Promise<{ default: Record<keyof M, Message> }>>,
) {
  const table = signal<Record<keyof M, Message>>(en);

  async function setLocale(next: Locale, remember = true) {
    try {
      table.value = next === 'en' ? en : (await loaders[next]()).default;
    } catch {
      return; // Offline with the language not cached: keep the current one.
    }
    locale.value = next;
    document.documentElement.lang = next;
    document.documentElement.dir = next === 'ar' ? 'rtl' : 'ltr';
    if (remember) {
      try {
        localStorage.setItem(KEY, next);
      } catch {
        // Not remembered; the page still works.
      }
    }
  }

  function t(key: keyof M & string, values: Values = {}): string {
    const message = table.value[key] ?? en[key] ?? key;
    const text =
      typeof message === 'string'
        ? message
        : (message[new Intl.PluralRules(locale.value).select(Number(values.count ?? 0))] ??
          message.other);
    return text.replace(/\{(\w+)\}/g, (whole, name: string) =>
      name in values ? String(values[name]) : whole,
    );
  }

  return { t, setLocale, init: () => setLocale(preferred(), false) };
}
