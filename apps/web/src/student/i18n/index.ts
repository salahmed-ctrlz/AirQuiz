import { createI18n } from '@shared/i18n';
import en from './en';

export const { t, setLocale, init } = createI18n(en, {
  fr: () => import('./fr'),
  ar: () => import('./ar'),
  es: () => import('./es'),
});

export type MessageKey = keyof typeof en;
