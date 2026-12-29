import { useEffect } from 'preact/hooks';
import { Exam } from './exam/Exam';
import { Live } from './live/Live';
import { Bye } from './lobby/Bye';
import { Connecting } from './lobby/Connecting';
import { Ended } from './lobby/Ended';
import { Waiting } from './lobby/Waiting';
import { Results } from './results/Results';
import type { Play } from './state/play';

interface Props {
  play: Play;
  onUseThisDevice(): void;
  onLeave(): void;
}

/** Chooses the screen from what the server last said. */
export function Session({ play, onUseThisDevice, onLeave }: Props) {
  const bye = play.bye.value;
  const state = play.state.value;

  // Leaving the page is reported only when the quiz says it counts.
  const watching = state?.track_focus && state.status === 'running' && !state.submitted;
  useEffect(() => {
    if (!watching) return;
    let since: number | null = null;
    const change = () => {
      if (document.visibilityState === 'hidden') since = Date.now();
      else if (since !== null) {
        const away = Date.now() - since;
        since = null;
        if (away >= 1000) play.reportAway(away);
      }
    };
    document.addEventListener('visibilitychange', change);
    return () => document.removeEventListener('visibilitychange', change);
  }, [play, watching]);

  // Typed answers must not wait out their pause if the page is being left.
  useEffect(() => {
    const flush = () => play.flush();
    window.addEventListener('pagehide', flush);
    document.addEventListener('focusout', flush);
    return () => {
      window.removeEventListener('pagehide', flush);
      document.removeEventListener('focusout', flush);
    };
  }, [play]);

  if (bye && bye !== 'unknown_token') {
    return <Bye reason={bye} onUseThisDevice={onUseThisDevice} onLeave={onLeave} />;
  }
  if (play.pending.value) return <Waiting play={play} />;
  if (!play.joined.value || !state) return <Connecting play={play} />;

  const results = play.results.value;
  if (results && state.released) return <Results play={play} result={results} onLeave={onLeave} />;
  if (state.status === 'lobby') return <Waiting play={play} />;
  if (state.submitted || state.status === 'ended') return <Ended play={play} onLeave={onLeave} />;
  if (state.mode === 'live') return <Live play={play} />;
  const paper = play.paper.value;
  if (!paper) return <Connecting play={play} />;
  return <Exam play={play} state={state} paper={paper} />;
}
