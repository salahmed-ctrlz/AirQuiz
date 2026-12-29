import { describe, expect, it } from 'vitest';
import { createClock, formatDuration } from './clock';

describe('clock', () => {
  it('corrects a wrong device clock using half the round trip', () => {
    let device = 1_000;
    const clock = createClock(() => device);
    const sent = device;
    device += 200;
    clock.sample(500_100, sent);
    expect(clock.now()).toBe(500_200);
  });

  it('prefers the shortest round trip', () => {
    let device = 0;
    const clock = createClock(() => device);
    device = 100;
    clock.sample(10_050, 0);
    const sent = device;
    device += 4_000;
    // Slow and lopsided: it claims a different offset and must lose.
    clock.sample(13_000, sent);
    expect(clock.now() - device).toBe(10_000);
  });

  it('uses a one-way message only until a round trip is known', () => {
    let device = 0;
    const clock = createClock(() => device);
    clock.sample(900);
    expect(clock.now()).toBe(900);
    device = 10;
    clock.sample(2_005, 0);
    clock.sample(99_999);
    expect(clock.now()).toBe(2_010);
  });

  it('starts over when the device clock is moved', () => {
    let device = 0;
    const clock = createClock(() => device);
    device = 20;
    clock.sample(1_010, 0);
    device = 3_600_000;
    clock.sample(31_010 + 50, device - 100);
    expect(clock.now()).toBe(31_110);
  });

  it('formats time left, rounding up', () => {
    expect(formatDuration(0)).toBe('0:00');
    expect(formatDuration(-5_000)).toBe('0:00');
    expect(formatDuration(1)).toBe('0:01');
    expect(formatDuration(59_001)).toBe('1:00');
    expect(formatDuration(3_729_000)).toBe('1:02:09');
  });
});
