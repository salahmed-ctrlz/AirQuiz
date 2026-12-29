import { ApiFailure } from '@shared/api/client';
import type { Session } from '@shared/api/types/Session';
import type { SessionDetail } from '@shared/api/types/SessionDetail';
import type { TeachServerMessage } from '@shared/api/types/TeachServerMessage';
import { createClock } from '@shared/lib/clock';
import { useCallback, useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../../app/api';
import { watchSession } from '../../app/teachSocket';
import { applyDelta } from './sheetModel';

export type LiveMessage = Extract<TeachServerMessage, { type: 'live' }>;

/** One session, kept current by the teacher socket. */
export function useSession(id: string) {
  const [detail, setDetail] = useState<SessionDetail | null>(null);
  const [live, setLive] = useState<LiveMessage | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [gone, setGone] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const clock = useMemo(() => createClock(), []);

  useEffect(() => {
    let current = true;
    setError(null);
    api.session(id).then(
      // A snapshot from the socket is newer than this, if it got here first.
      (loaded) => current && setDetail((now) => now ?? loaded),
      (cause: unknown) => {
        if (!current) return;
        if (cause instanceof ApiFailure && cause.code === 'not_found') setGone(true);
        else setError(cause);
      },
    );
    const unwatch = watchSession(id, (message) => {
      if (message.type === 'snapshot') {
        clock.sample(message.server_time);
        setDetail(message.detail);
      } else if (message.type === 'delta') {
        clock.sample(message.server_time);
        setDetail((now) => (now ? applyDelta(now, message) : now));
      } else if (message.type === 'live') setLive(message);
      else if (message.type === 'gone') setGone(true);
    });
    return () => {
      current = false;
      unwatch();
    };
  }, [id, attempt]);

  const setSession = useCallback((session: Session) => {
    setDetail((now) => (now ? { ...now, session } : now));
  }, []);

  return {
    detail,
    live,
    error,
    gone,
    clock,
    setSession,
    retry: () => setAttempt((n) => n + 1),
  };
}

export type SessionStore = ReturnType<typeof useSession>;
