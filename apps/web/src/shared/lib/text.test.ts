import { describe, expect, it } from 'vitest';
import { asciiDigits, charCount, parseBlocks, parseInline, parseNumber } from './text';

const plain = (text: string) => [{ type: 'text', text }];

describe('formatting', () => {
  it('reads bold, italic and code', () => {
    expect(parseInline('a **b** *c* `d`')).toEqual([
      { type: 'text', text: 'a ' },
      { type: 'bold', children: plain('b') },
      { type: 'text', text: ' ' },
      { type: 'italic', children: plain('c') },
      { type: 'text', text: ' ' },
      { type: 'code', text: 'd' },
    ]);
  });

  it('leaves arithmetic and lone markers alone', () => {
    for (const source of ['2*3*4', '2 * 3 * 4', 'x**2**', '5 * (a)', 'a ** b', '*', '`']) {
      expect(parseInline(source), source).toEqual(plain(source));
    }
  });

  it('does not format inside code', () => {
    expect(parseInline('`**a**`')).toEqual([{ type: 'code', text: '**a**' }]);
  });

  it('works in Arabic', () => {
    expect(parseInline('ما **ناتج** ذلك')[1]).toEqual({ type: 'bold', children: plain('ناتج') });
  });

  it('splits lines and fenced blocks, keeping code as written', () => {
    expect(parseBlocks('Look:\r\n```py\nif a:\n  **b**\n```\n\nWhy?')).toEqual([
      { type: 'lines', lines: [plain('Look:')] },
      { type: 'code', text: 'if a:\n  **b**' },
      { type: 'lines', lines: [plain('Why?')] },
    ]);
  });

  it('shows an unclosed fence as text', () => {
    expect(parseBlocks('```\nx')).toEqual([{ type: 'lines', lines: [plain('```'), plain('x')] }]);
  });

  it('never produces markup from markup', () => {
    expect(parseInline('<img src=x onerror=alert(1)>')).toEqual(
      plain('<img src=x onerror=alert(1)>'),
    );
  });
});

describe('numbers', () => {
  it.each([
    ['10', 10],
    [' 3,5 ', 3.5],
    ['3.5', 3.5],
    ['-2', -2],
    ['\u22122', -2],
    ['+.5', 0.5],
    ['7,', 7],
    ['1e3', 1000],
    ['1 000', 1000],
    ['١٢٫٥', 12.5],
    ['۴۲', 42],
    ['\u200f-٣', -3],
  ])('reads %j', (input, expected) => {
    expect(parseNumber(input)).toBe(expected);
  });

  it.each(['', '-', '.', 'abc', '12a', '1.234,5', '1,2,3', '0x10', 'Infinity', '1e999', '--1'])(
    'rejects %j',
    (input) => {
      expect(parseNumber(input)).toBeNull();
    },
  );

  it('normalises digits and counts characters, not code units', () => {
    expect(asciiDigits('٤٨٢٩١٣')).toBe('482913');
    expect(charCount('a😀é')).toBe(3);
  });
});
