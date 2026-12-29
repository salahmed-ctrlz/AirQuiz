import type { Session } from '@shared/api/types/Session';
import type { Clock } from '@shared/lib/clock';
import { useEffect, useState } from 'preact/hooks';

/** Milliseconds left until `endsAt` on the server's clock, ticking. `null` means no limit. */
export function useCountdown(endsAt: number | null, clock: Clock): number | null {
  const [, tick] = useState(0);
  useEffect(() => {
    if (endsAt === null) return;
    const timer = setInterval(() => tick((n) => n + 1), 250);
    return () => clearInterval(timer);
  }, [endsAt]);
  return endsAt === null ? null : Math.max(0, endsAt - clock.now());
}

export function useExamRemaining(session: Session, clock: Clock): number | null {
  const running = useCountdown(session.status === 'running' ? session.ends_at : null, clock);
  return session.status === 'paused' ? session.paused_remaining_ms : running;
}
