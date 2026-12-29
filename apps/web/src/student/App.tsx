import { useEffect, useState } from 'preact/hooks';
import { Join } from './join/Join';
import { preloadImages } from './preload';
import { codeFromPath } from './route';
import { Session } from './Session';
import { forgetIdentity, type Identity, loadIdentity, saveIdentity } from './state/identity';
import { createPlay, type Play } from './state/play';

/** The identity to resume, unless the link points at a different quiz. */
function resumable(code: string | null): Identity | null {
  const saved = loadIdentity();
  return saved && (!code || saved.code === code) ? saved : null;
}

export function App() {
  const [code, setCode] = useState(() => codeFromPath(location.pathname));
  const [identity, setIdentity] = useState(() => resumable(code));
  const [play, setPlay] = useState<Play | null>(null);
  // Bumped to reconnect with the same identity after `bye: replaced`.
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!identity) return;
    const next = createPlay(identity, {
      onGone(reason) {
        forgetIdentity();
        // An unknown token is stale news: go straight back to the form.
        if (reason === 'unknown_token') setIdentity(null);
      },
    });
    setPlay(next);
    const stopPreload = preloadImages(next);
    return () => {
      stopPreload();
      next.close();
      setPlay(null);
    };
  }, [identity, attempt]);

  function leave() {
    forgetIdentity();
    history.replaceState(null, '', `/${location.search}`);
    setCode(null);
    setIdentity(null);
  }

  if (!identity) {
    return (
      <Join
        code={code}
        onJoined={(joined) => {
          saveIdentity(joined);
          setIdentity(joined);
        }}
      />
    );
  }
  return play ? (
    <Session
      key={attempt}
      play={play}
      onUseThisDevice={() => setAttempt(attempt + 1)}
      onLeave={leave}
    />
  ) : null;
}
