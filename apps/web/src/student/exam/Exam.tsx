import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import type { PlayState } from '@shared/api/types/PlayState';
import { formatDuration } from '@shared/lib/clock';
import { useEffect, useRef, useState } from 'preact/hooks';
import { completeness } from '../answers/completeness';
import { t } from '../i18n';
import type { Play } from '../state/play';
import { storageWorks } from '../state/storage';
import { Dialog } from '../ui/Dialog';
import { BackIcon, FlagIcon, ForwardIcon } from '../ui/icons';
import { Shell, Statement } from '../ui/Shell';
import { useWakeLock } from '../ui/useWakeLock';
import { type Mark, Sheet } from './Navigator';
import { useProgress } from './progress';
import { Question } from './Question';
import { Rejected } from './Rejected';
import { Review } from './Review';
import { SaveState } from './SaveState';
import { Sending } from './Sending';
import { Timer } from './Timer';
import { useCountdown } from './useCountdown';
import './exam.css';

interface Props {
  play: Play;
  state: PlayState;
  paper: PaperQuestion[];
}

type Asking = 'blank' | 'submit' | 'all' | null;

export function Exam({ play, state, paper }: Props) {
  const answers = play.answers.value;
  // A phone with no memory of the exam resumes at the last answered question,
  // so a student who may not go back cannot do so by clearing the browser.
  const [progress, update] = useProgress(play.identity.participantId, () =>
    Math.max(
      0,
      paper.reduce((last, q, i) => (answers[q.id] ? i : last), 0),
    ),
  );
  const [asking, setAsking] = useState<Asking>(null);
  const top = useRef<HTMLDivElement>(null);
  const paused = state.status === 'paused';
  const seconds = useCountdown(paused ? null : state.ends_at, play.clock);
  const timeUp = seconds === 0;
  useWakeLock();

  const index = Math.min(progress.index, paper.length - 1);
  const question = paper[index];
  const review = progress.review;
  const canGoBack = state.allow_back;
  const marks: Mark[] = paper.map((q) => ({
    id: q.id,
    status: completeness(q, answers[q.id]),
    flagged: progress.flags.includes(q.id),
  }));
  const unfinished = marks.filter((m) => m.status !== 'answered').length;

  useEffect(() => {
    if (timeUp) play.flush();
  }, [timeUp]);

  // A new question starts at its top, and screen readers hear it.
  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    window.scrollTo(0, 0);
    top.current?.querySelector<HTMLElement>('[tabindex="-1"]')?.focus({ preventScroll: true });
  }, [index, review]);

  function go(next: number) {
    play.flush();
    setAsking(null);
    update({ index: next, review: false });
  }

  function finish() {
    play.flush();
    setAsking(null);
    update({ review: true });
  }

  function forward() {
    if (!canGoBack && marks[index]?.status !== 'answered' && asking !== 'blank') {
      setAsking('blank');
      return;
    }
    if (index + 1 < paper.length) go(index + 1);
    else finish();
  }

  if (!question) return null;
  if (play.submitting.value) return <Sending play={play} />;

  const title = review ? state.title : t('exam.position', { n: index + 1, total: paper.length });
  const header = <span dir="auto">{title}</span>;
  const timer = seconds !== null && <Timer seconds={seconds} />;

  if (paused) {
    return (
      <Shell title={header} link={play.link.value} onRetry={play.reconnect}>
        <Statement title={t('exam.pausedTitle')}>
          <p>{t('exam.paused')}</p>
          {state.paused_remaining_ms != null && (
            <p>
              {t('exam.pausedLeft')}{' '}
              <strong class="figures">{formatDuration(state.paused_remaining_ms)}</strong>
            </p>
          )}
        </Statement>
      </Shell>
    );
  }

  const flagged = progress.flags.includes(question.id);
  const briefing = !progress.briefed && (state.track_focus || !canGoBack || !storageWorks());
  const jump = canGoBack ? go : undefined;

  const footer = (
    <div class="controls">
      <div class="controls__status">
        <SaveState link={play.link.value} unsent={play.unsent.value} />
        {canGoBack && (
          <button type="button" class="link controls__all" onClick={() => setAsking('all')}>
            {t('exam.all')}
          </button>
        )}
      </div>
      {!review && <Sheet strip marks={marks} current={index} onGo={jump} />}
      <div class="controls__buttons">
        {review ? (
          <>
            {canGoBack && !timeUp && (
              <button type="button" class="btn" onClick={() => update({ review: false })}>
                {t('review.back')}
              </button>
            )}
            <button
              type="button"
              class="btn btn--primary"
              disabled={timeUp}
              onClick={() => setAsking('submit')}
            >
              {t('review.submit')}
            </button>
          </>
        ) : (
          <>
            {canGoBack && (
              <button
                type="button"
                class="btn"
                disabled={index === 0}
                onClick={() => go(index - 1)}
              >
                <BackIcon />
                {t('exam.previous')}
              </button>
            )}
            <button type="button" class="btn btn--primary" onClick={forward}>
              {t(index + 1 < paper.length ? 'exam.next' : 'exam.review')}
              <ForwardIcon />
            </button>
          </>
        )}
      </div>
    </div>
  );

  return (
    <Shell
      title={header}
      trailing={timer}
      link={play.link.value}
      onRetry={play.reconnect}
      footer={footer}
      aside={
        <>
          <h2 class="aside__title">{t('exam.all')}</h2>
          <Sheet marks={marks} current={review ? -1 : index} onGo={jump} />
          {canGoBack && !review && (
            <button type="button" class="btn aside__finish" onClick={finish}>
              {t('exam.finish')}
            </button>
          )}
        </>
      }
    >
      <div ref={top}>
        {timeUp && (
          <p class="notice notice--warn exam__notice" role="alert">
            <strong>{t('exam.timeUpTitle')}.</strong> {t('exam.timeUp')}
          </p>
        )}
        <Rejected play={play} paper={paper} />
        {review ? (
          <Review marks={marks} onGo={timeUp ? undefined : jump} />
        ) : (
          <>
            <div class="exam__meta">
              <span>{question.points > 0 && t('exam.points', { count: question.points })}</span>
              {canGoBack && (
                <button
                  type="button"
                  class="flag"
                  aria-pressed={flagged}
                  onClick={() =>
                    update({
                      flags: flagged
                        ? progress.flags.filter((id) => id !== question.id)
                        : [...progress.flags, question.id],
                    })
                  }
                >
                  <FlagIcon />
                  {t(flagged ? 'exam.flagged' : 'exam.flag')}
                </button>
              )}
            </div>
            <Question
              question={question}
              answer={answers[question.id]}
              disabled={timeUp}
              onChange={(answer, typed) => play.answer(question.id, answer, typed)}
            />
          </>
        )}
      </div>

      {briefing && (
        <Dialog
          title={t('exam.beforeTitle')}
          actions={
            <button
              type="button"
              class="btn btn--primary"
              onClick={() => update({ briefed: true })}
            >
              {t('exam.understood')}
            </button>
          }
        >
          {!canGoBack && <p>{t('notice.noBack')}</p>}
          {state.track_focus && <p>{t('notice.focus')}</p>}
          {!storageWorks() && <p>{t('notice.noStorage')}</p>}
        </Dialog>
      )}
      {asking === 'blank' && (
        <Dialog
          title={t('exam.blankTitle')}
          onClose={() => setAsking(null)}
          actions={
            <>
              <button type="button" class="btn" onClick={() => setAsking(null)}>
                {t('exam.stay')}
              </button>
              <button type="button" class="btn btn--primary" onClick={forward}>
                {t('exam.leave')}
              </button>
            </>
          }
        >
          <p>{t('exam.blank')}</p>
        </Dialog>
      )}
      {asking === 'submit' && (
        <Dialog
          title={t('review.confirmTitle')}
          onClose={() => setAsking(null)}
          actions={
            <>
              <button type="button" class="btn" onClick={() => setAsking(null)}>
                {t(canGoBack ? 'review.back' : 'exam.stay')}
              </button>
              <button
                type="button"
                class="btn btn--primary"
                onClick={() => {
                  setAsking(null);
                  play.submit();
                }}
              >
                {t('review.submit')}
              </button>
            </>
          }
        >
          <p>
            {unfinished ? t('review.confirmBlank', { count: unfinished }) : t('review.confirm')}
          </p>
        </Dialog>
      )}
      {asking === 'all' && (
        <Dialog
          title={t('exam.all')}
          onClose={() => setAsking(null)}
          actions={
            <>
              <button type="button" class="btn" onClick={() => setAsking(null)}>
                {t('exam.close')}
              </button>
              <button type="button" class="btn btn--primary" onClick={finish}>
                {t('exam.finish')}
              </button>
            </>
          }
        >
          <p>{t('sheet.summary', { done: marks.length - unfinished, total: marks.length })}</p>
          <Sheet marks={marks} current={review ? -1 : index} onGo={go} />
        </Dialog>
      )}
    </Shell>
  );
}
