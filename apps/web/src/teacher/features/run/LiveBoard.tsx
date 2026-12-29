import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { Picture } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { t } from '../../i18n';
import { Bars, barsFor, isLettered } from './Bars';
import { confirmEnd } from './ExamBoard';
import { Leaders } from './Leaders';
import { ProjectorLink } from './ProjectorLink';
import { useAdvance } from './useAdvance';
import { useCountdown } from './useRemaining';
import type { SessionStore } from './useSession';

export function LiveBoard({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { session } = detail;
  const live = store.live;
  const advance = useAdvance(detail, store, live);
  const remaining = useCountdown(
    advance.phase === 'open' ? (live?.view.closes_at ?? null) : null,
    store.clock,
  );
  const view = live?.view;
  const question = view?.question;

  return (
    <div class="live">
      <div class="run-bar">
        <p class="run-bar__done">
          {advance.phase !== null &&
            t('live.question', { n: advance.index + 1, total: advance.total })}
        </p>
        {remaining !== null && (
          <strong class="figures run-bar__time" role="timer" aria-label={t('live.seconds')}>
            {Math.ceil(remaining / 1000)}
          </strong>
        )}
        {live && (
          <p role="status">{t('live.answered', { count: live.answered, total: live.online })}</p>
        )}
        <div class="run-bar__actions">
          <button type="button" class="btn btn--primary btn--big" onClick={advance.primary.run}>
            {advance.primary.label}
          </button>
          {advance.leaderboard && (
            <button type="button" class="btn btn--big" onClick={advance.leaderboard}>
              {t('live.leaderboard')}
            </button>
          )}
          <ProjectorLink sessionId={session.id} />
          <button type="button" class="btn btn--danger" onClick={() => confirmEnd(detail, store)}>
            {t('run.end')}
          </button>
        </div>
      </div>
      <p class="muted hint-small">{t('live.keys')}</p>

      {view && view.phase === 'leaderboard' ? (
        <Leaders entries={view.leaderboard} />
      ) : (
        question && (
          <section class="live__question stack">
            <div class="live__prompt">
              <QuestionText text={question.prompt} />
            </div>
            {question.image && <Picture image={question.image} retryLabel={t('preview.retry')} />}
            <Bars
              bars={barsFor(question, view?.reveal?.distribution ?? null)}
              lettered={isLettered(question)}
            />
            {view?.reveal?.solution.text && !isLettered(question) && (
              <p class="live__solution" dir="auto">
                {t('person.correctAnswer', { answer: view.reveal.solution.text })}
              </p>
            )}
          </section>
        )
      )}
    </div>
  );
}
