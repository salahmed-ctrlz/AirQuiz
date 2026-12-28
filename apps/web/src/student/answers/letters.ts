import { locale } from '@shared/i18n';

const LATIN = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const ARABIC = 'أبجدهوزحطيكلمنسعفصقرشتثخذضظغ';

/** The letter printed in an option's circle. */
export function letter(index: number): string {
  const alphabet = locale.value === 'ar' ? ARABIC : LATIN;
  return alphabet[index % alphabet.length] ?? '';
}
