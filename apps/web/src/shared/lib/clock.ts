/** The server's clock as seen from this device. Device clocks are often wrong. */

export interface Clock {
  /** Current server time in milliseconds. */
  now(): number;
  /** `sentAt` is the device time the request left, when the message answers one. */
  sample(serverTime: number, sentAt?: number): void;
}

interface Sample {
  offset: number;
  trip: number;
}

const KEPT = 8;
/** A change in offset larger than this means the device clock was moved. */
const JUMP_MS = 5_000;

export function createClock(deviceNow: () => number = Date.now): Clock {
  let samples: Sample[] = [];
  let offset = 0;

  return {
    now: () => deviceNow() + offset,
    sample(serverTime, sentAt) {
      const received = deviceNow();
      if (sentAt === undefined) {
        // One-way messages carry the network delay, so they only fill a gap.
        if (samples.length === 0) offset = serverTime - received;
        return;
      }
      const trip = received - sentAt;
      if (trip < 0) return;
      const next = { offset: serverTime + trip / 2 - received, trip };
      if (Math.abs(next.offset - offset) > JUMP_MS + trip) samples = [];
      samples = [...samples.slice(-(KEPT - 1)), next];
      // The shortest round trip leaves the least room for error.
      offset = samples.reduce((best, s) => (s.trip < best.trip ? s : best)).offset;
    },
  };
}

/** `4:05`, or `1:02:09` from an hour up. Rounds up, so 0:00 means time is over. */
export function formatDuration(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  const two = (n: number) => String(n).padStart(2, '0');
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total / 60) % 60;
  const seconds = total % 60;
  return hours > 0 ? `${hours}:${two(minutes)}:${two(seconds)}` : `${minutes}:${two(seconds)}`;
}
