import { formatDuration } from '@shared/lib/clock';
import { useEffect, useRef, useState } from 'preact/hooks';
import { type MessageKey, t } from '../i18n';

const SPOKEN: [number, MessageKey][] = [
  [10, 'exam.announce10'],
  [60, 'exam.announce1'],
  [300, 'exam.announce5'],
];

/** The clock in the corner. Spoken at three moments only, never every second. */
export function Timer({ seconds }: { seconds: number }) {
  const before = useRef(seconds);
  const [said, setSaid] = useState<MessageKey | null>(null);

  useEffect(() => {
    const crossed = SPOKEN.find(([at]) => before.current > at && seconds <= at);
    before.current = seconds;
    if (crossed) setSaid(crossed[1]);
  }, [seconds]);

  return (
    <>
      <span
        class={seconds <= 60 ? 'timer figures timer--low' : 'timer figures'}
        role="timer"
        aria-label={`${t('exam.timeLeft')}: ${formatDuration(seconds * 1000)}`}
      >
        {formatDuration(seconds * 1000)}
      </span>
      <span class="sr-only" aria-live="assertive">
        {said && t(said)}
      </span>
    </>
  );
}
