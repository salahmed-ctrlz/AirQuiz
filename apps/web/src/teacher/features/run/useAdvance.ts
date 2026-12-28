import type { LivePhase } from '@shared/api/types/LivePhase';
import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { useEffect } from 'preact/hooks';
import { t } from '../../i18n';
import { act } from './actions';
import { confirmEnd } from './ExamBoard';
import type { LiveMessage, SessionStore } from './useSession';

/** The one button that moves a live session on, and what it says. */
export function useAdvance(detail: SessionDetail, store: SessionStore, live: LiveMessage | null) {
  const { session } = detail;
  const phase: LivePhase | null = live?.view.phase ?? session.live?.phase ?? null;
  const index = live?.view.index ?? session.live?.index ?? 0;
  const total = live?.view.total ?? detail.questions.length;
  const last = index >= total - 1;
  const step = (action: 'live_next' | 'live_reveal' | 'live_leaderboard') => () =>
    act(session.id, { action }, store.setSession);

  let primary: { label: string; run: () => void };
  if (phase === null) primary = { label: t('live.first'), run: step('live_next') };
  else if (phase === 'open') primary = { label: t('live.reveal'), run: step('live_reveal') };
  else if (last) primary = { label: t('live.finish'), run: () => confirmEnd(detail, store) };
  else primary = { label: t('live.next'), run: step('live_next') };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement;
      // A focused control keeps its own meaning for Space.
      if (target.closest('button, a, input, select, textarea, dialog, summary')) return;
      if (event.key !== ' ' && event.key !== 'ArrowRight') return;
      event.preventDefault();
      primary.run();
    };
    addEventListener('keydown', onKey);
    return () => removeEventListener('keydown', onKey);
  });

  return {
    primary,
    phase,
    index,
    total,
    leaderboard: phase === 'revealed' && !last ? step('live_leaderboard') : null,
  };
}
