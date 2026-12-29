import type { LiveQuestionView } from '@shared/api/types/LiveQuestionView';
import { formatDuration } from '@shared/lib/clock';
import { Prompt, Question } from '../exam/Question';
import { Rejected } from '../exam/Rejected';
import { useCountdown } from '../exam/useCountdown';
import { t } from '../i18n';
import type { Play } from '../state/play';
import { Shell, Statement } from '../ui/Shell';
import { useWakeLock } from '../ui/useWakeLock';
import { Leaderboard } from './Leaderboard';
import { Reveal } from './Reveal';
import '../exam/exam.css';
import './live.css';

/** The teacher sets the pace; the phone follows. */
export function Live({ play }: { play: Play }) {
  const view = play.live.value;
  const state = play.state.value;
  const paused = state?.status === 'paused';
  useWakeLock();

  const title = view ? t('exam.position', { n: view.index + 1, total: view.total }) : state?.title;
  return (
    <Shell
      title={<span dir="auto">{title}</span>}
      trailing={view && !paused && <Clock key={view.question.id} play={play} view={view} />}
      link={play.link.value}
      onRetry={play.reconnect}
    >
      {paused ? (
        <Statement title={t('exam.pausedTitle')}>
          <p>{t('exam.paused')}</p>
        </Statement>
      ) : view ? (
        <Phase key={view.question.id} play={play} view={view} />
      ) : (
        <Statement title={t('live.wait')} />
      )}
    </Shell>
  );
}

function Clock({ play, view }: { play: Play; view: LiveQuestionView }) {
  const seconds = useCountdown(view.phase === 'open' ? view.closes_at : null, play.clock);
  if (seconds === null) return null;
  return (
    <span class={seconds <= 5 ? 'timer figures timer--low' : 'timer figures'} role="timer">
      {formatDuration(seconds * 1000)}
    </span>
  );
}

function Phase({ play, view }: { play: Play; view: LiveQuestionView }) {
  const { question, phase, reveal } = view;
  const answer = play.answers.value[question.id];
  const seconds = useCountdown(phase === 'open' ? view.closes_at : null, play.clock);
  const closed = phase !== 'open' || seconds === 0;

  if (phase === 'leaderboard') return <Leaderboard entries={view.leaderboard} />;

  let status = '';
  if (closed) status = t('live.closed');
  else if (answer) status = t(play.unsent.value ? 'live.sending' : 'live.sent');

  return (
    <>
      <Rejected play={play} paper={[question]} />
      {reveal ? (
        <>
          <div class="live__prompt">
            <Prompt question={question} />
          </div>
          <Reveal question={question} reveal={reveal} />
        </>
      ) : (
        <>
          <Question
            question={question}
            answer={answer}
            disabled={closed}
            onChange={(next, typed) => play.answer(question.id, next, typed)}
          />
          <p class="live__status" role="status">
            {status}
          </p>
        </>
      )}
    </>
  );
}
