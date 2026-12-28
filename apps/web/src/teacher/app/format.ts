import { locale } from '@shared/i18n';

/** Western digits in every language, so codes, scores and clocks match the students' screens. */
const tag = () => `${locale.value}-u-nu-latn`;

export function formatDate(millis: number, now = Date.now()): string {
  const sameYear = new Date(millis).getFullYear() === new Date(now).getFullYear();
  return new Intl.DateTimeFormat(tag(), {
    day: 'numeric',
    month: 'short',
    year: sameYear ? undefined : 'numeric',
  }).format(millis);
}

export function formatDateTime(millis: number): string {
  return new Intl.DateTimeFormat(tag(), { dateStyle: 'medium', timeStyle: 'short' }).format(millis);
}

export function formatNumber(value: number, digits = 2): string {
  return new Intl.NumberFormat(tag(), { maximumFractionDigits: digits }).format(value);
}

/** `null` means there is nothing to average yet. */
export const formatPercent = (value: number | null) =>
  value === null ? '–' : `${formatNumber(value, 0)}%`;
