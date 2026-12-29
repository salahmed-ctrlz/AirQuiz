import { describe, expect, it } from 'vitest';
import { wifiQrText } from './wifi';

describe('wifiQrText', () => {
  it('escapes the characters that would end a field early', () => {
    expect(wifiQrText('Lab;2', 'a:b\\c"')).toBe('WIFI:T:WPA;S:Lab\\;2;P:a\\:b\\\\c\\";;');
  });

  it('marks an open network', () => {
    expect(wifiQrText('Cafe', '')).toBe('WIFI:T:nopass;S:Cafe;;');
  });
});
