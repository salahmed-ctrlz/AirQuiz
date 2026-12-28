import { createI18n } from '@shared/i18n';
import en from './en';

export const i18n = createI18n(en, {
  fr: () => import('./fr'),
  ar: () => import('./ar'),
  es: () => import('./es'),
});

export const t = i18n.t;
export type MessageKey = keyof typeof en;
