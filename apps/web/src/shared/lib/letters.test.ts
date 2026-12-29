import { expect, test } from 'vitest';
import { letterFor } from './letters';

test('the question decides which alphabet is used', () => {
  expect([0, 1, 2, 3].map((i) => letterFor(i, 'أي شريط لُوِّن منه ثلاثة أرباع؟')).join('')).toBe(
    'أبجد',
  );
  expect(letterFor(1, '1. Which part?')).toBe('B');
  expect(letterFor(0, '3/4 ؟ كم')).toBe('أ');
  expect(letterFor(0, '')).toBe('A');
  expect(letterFor(30, 'x')).toBe('31');
});
