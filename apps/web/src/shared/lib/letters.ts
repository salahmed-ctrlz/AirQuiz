const LATIN = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const ARABIC = 'أبجدهوزحطيكلمنسعفصقرشتثخذضظغ';

/**
 * The letter printed in an option's circle. The question's own script decides, not
 * the device's language, so "B" on the projector is "B" on every phone.
 */
export function letterFor(index: number, prompt: string): string {
  const first = prompt.match(/\p{L}/u)?.[0] ?? '';
  const alphabet = /\p{Script=Arabic}/u.test(first) ? ARABIC : LATIN;
  return alphabet[index] ?? String(index + 1);
}
