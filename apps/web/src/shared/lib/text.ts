/** Plain-text helpers: the question formatting subset, digits and numbers. */

export type Inline =
  | { type: 'text'; text: string }
  | { type: 'code'; text: string }
  | { type: 'bold' | 'italic'; children: Inline[] };

export type Block = { type: 'code'; text: string } | { type: 'lines'; lines: Inline[][] };

const MARKERS = /(`[^`]+`)|(\*\*)(?=\S)(.*?\S)\*\*|(\*)(?=[^\s*])([^*]*[^\s*])\*/;
const LETTER_OR_DIGIT = /[\p{L}\p{N}]/u;

/** `2*3*4` and `x**2**` are arithmetic, not formatting. */
function insideWord(source: string, start: number, end: number): boolean {
  return LETTER_OR_DIGIT.test(source.charAt(start - 1)) || LETTER_OR_DIGIT.test(source.charAt(end));
}

export function parseInline(source: string): Inline[] {
  const out: Inline[] = [];
  let plain = '';
  let rest = source;
  const flush = () => {
    if (plain) out.push({ type: 'text', text: plain });
    plain = '';
  };
  for (let match = MARKERS.exec(rest); match; match = MARKERS.exec(rest)) {
    const [whole, code, bold, boldBody, , italicBody] = match;
    const end = match.index + whole.length;
    if (!code && insideWord(rest, match.index, end)) {
      // Skip the whole marker, or half of `**` would open an italic.
      const skip = match.index + (bold ? 2 : 1);
      plain += rest.slice(0, skip);
      rest = rest.slice(skip);
      continue;
    }
    plain += rest.slice(0, match.index);
    flush();
    if (code) out.push({ type: 'code', text: code.slice(1, -1) });
    else {
      const body = (bold ? boldBody : italicBody) ?? '';
      out.push({ type: bold ? 'bold' : 'italic', children: parseInline(body) });
    }
    rest = rest.slice(end);
  }
  plain += rest;
  flush();
  return out;
}

export function parseBlocks(source: string): Block[] {
  const blocks: Block[] = [];
  const lines = source.replace(/\r\n?/g, '\n').split('\n');
  let pending: string[] = [];
  const flush = () => {
    while (pending.length && !pending[0]?.trim()) pending.shift();
    while (pending.length && !pending[pending.length - 1]?.trim()) pending.pop();
    if (pending.length) blocks.push({ type: 'lines', lines: pending.map(parseInline) });
    pending = [];
  };
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i] ?? '';
    if (line.trimStart().startsWith('```')) {
      const close = lines.findIndex((l, j) => j > i && l.trim() === '```');
      if (close > i) {
        flush();
        blocks.push({ type: 'code', text: lines.slice(i + 1, close).join('\n') });
        i = close;
        continue;
      }
    }
    pending.push(line);
  }
  flush();
  return blocks;
}

/** Arabic-Indic and Persian digits to ASCII. */
export function asciiDigits(value: string): string {
  return value.replace(/[\u0660-\u0669\u06f0-\u06f9]/g, (d) => String(d.charCodeAt(0) & 0xf));
}

/**
 * Reads a typed number with a comma, point or Arabic decimal separator.
 * Returns null for anything else, including thousands separators mixed in.
 */
export function parseNumber(input: string): number | null {
  const value = asciiDigits(input)
    .replace(/[\s\u00a0\u202f\u200e\u200f\u061c]/g, '')
    .replace(/\u2212/g, '-')
    .replace(/[,\u066b]/g, '.');
  if (!/^[+-]?(\d+(\.\d*)?|\.\d+)(e[+-]?\d+)?$/i.test(value)) return null;
  const number = Number(value);
  return Number.isFinite(number) ? number : null;
}

/** Length in characters as the server counts them, not in UTF-16 units. */
export function charCount(value: string): number {
  return Array.from(value).length;
}
