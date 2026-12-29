import type { Clock } from '@shared/lib/clock';
import { useEffect, useState } from 'preact/hooks';

/** Whole seconds until `endsAt` on the server's clock, or null without a limit. */
export function useCountdown(endsAt: number | null | undefined, clock: Clock): number | null {
  const left = () =>
    endsAt == null ? null : Math.max(0, Math.ceil((endsAt - clock.now()) / 1000));
  const [, tick] = useState(0);
  useEffect(() => {
    if (endsAt == null) return;
    const timer = setInterval(() => tick((n) => n + 1), 250);
    return () => clearInterval(timer);
  }, [endsAt]);
  return left();
}
