import { locale } from '@shared/i18n';

/** Points and scores with the reader's decimal mark. */
export function num(value: number): string {
  return new Intl.NumberFormat(locale.value, {
    maximumFractionDigits: 2,
    // Arabic interfaces in the Maghreb and most classrooms read Western digits.
    numberingSystem: 'latn',
  } as Intl.NumberFormatOptions).format(value);
}
