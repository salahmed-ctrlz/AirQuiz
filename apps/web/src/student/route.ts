import { asciiDigits } from '@shared/lib/text';

/** The code from `/j/123456`, which is what the teacher's QR code opens. */
export function codeFromPath(path: string): string | null {
  return /^\/j\/(\d{6})\/?$/.exec(path)?.[1] ?? null;
}

export function cleanCode(typed: string): string {
  return asciiDigits(typed).replace(/\D/g, '').slice(0, 6);
}
