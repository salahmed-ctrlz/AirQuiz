import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { formatDuration } from '@shared/lib/clock';
import { Mark } from '@shared/ui/Mark';
import { Picture } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { useEffect, useState } from 'preact/hooks';
import { joinAddress, joinLink, network, shortAddress } from '../../app/network';
import { Failed, Loading } from '../../app/Page';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import { Bars, barsFor, isLettered } from '../run/Bars';
import '../run/run.css';
import { Leaders } from '../run/Leaders';
import { useCountdown, useExamRemaining } from '../run/useRemaining';
import { type SessionStore, useSession } from '../run/useSession';
import { Qr } from '../share/Qr';
import './projector.css';

/** Code and address, large enough for the back row. */
function CodeScreen({ detail }: { detail: SessionDetail }) {
  const address = joinAddress(network.value);
  const { code } = detail.session;
  const joined = detail.rows.filter((r) => r.status !== 'removed').length;
  return (
    <div class="p-code">
      <div class="p-code__words">
        {address ? (
          <>
            <p class="p-code__step">{t('projector.join')}</p>
            <p class="p-code__address figures">{shortAddress(address)}</p>
            <p class="p-code__step">{t('projector.thenCode')}</p>
          </>
        ) : (
          <p class="p-code__step">{t('projector.notShared')}</p>
        )}
        <p class="p-code__number figures">{code}</p>
        <p class="p-code__step">
          {joined ? t('run.joined', { count: joined }) : t('run.nobodyJoined')}
        </p>
      </div>
      {address && <Qr data={joinLink(address, code)} label={t('run.qrLabel')} class="p-code__qr" />}
    </div>
  );
}

function ExamClock({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const remaining = useExamRemaining(detail.session, store.clock);
  const people = detail.rows.filter((r) => r.status !== 'removed');
  const finished = people.filter((r) => r.status === 'submitted').length;
  return (
    <div class="p-clock">
      <h1 dir="auto">{detail.session.title}</h1>
      <p class="p-clock__time figures" role="timer">
        {remaining === null ? t('run.noLimit') : formatDuration(remaining)}
      </p>
      {detail.session.status === 'paused' && <p class="p-clock__note">{t('run.paused')}</p>}
      <p class="p-clock__note">{t('run.finishedOf', { done: finished, total: people.length })}</p>
    </div>
  );
}

function LiveScreen({ store }: { store: SessionStore }) {
  const view = store.live?.view;
  const remaining = useCountdown(view?.phase === 'open' ? view.closes_at : null, store.clock);
  if (!view) return <Loading />;
  if (view.phase === 'leaderboard') {
    return (
      <div class="p-question">
        <Leaders entries={view.leaderboard} />
      </div>
    );
  }
  return (
    <div class="p-question">
      <header>
        <p>{t('live.question', { n: view.index + 1, total: view.total })}</p>
        {remaining !== null && (
          <strong class="p-question__time figures" role="timer">
            {Math.ceil(remaining / 1000)}
          </strong>
        )}
        <p>{t('projector.answered', { count: store.live?.answered ?? 0 })}</p>
      </header>
      <div class="p-question__prompt">
        <QuestionText text={view.question.prompt} />
      </div>
      {view.question.image && (
        <Picture image={view.question.image} retryLabel={t('preview.retry')} />
      )}
      {view.reveal?.solution.text && !isLettered(view.question) && (
        <p class="p-question__solution" dir="auto">
          {t('person.correctAnswer', { answer: view.reveal.solution.text })}
        </p>
      )}
      <Bars
        bars={barsFor(view.question, view.reveal?.distribution ?? null)}
        lettered={isLettered(view.question)}
      />
    </div>
  );
}

function Screen({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { status, settings } = detail.session;
  if (status === 'lobby') return <CodeScreen detail={detail} />;
  if (status === 'ended') {
    return (
      <div class="p-clock">
        <h1 dir="auto">{detail.session.title}</h1>
        <p class="p-clock__note">{t('projector.over')}</p>
      </div>
    );
  }
  if (settings.mode === 'live') return <LiveScreen store={store} />;
  return <ExamClock detail={detail} store={store} />;
}

export default function Projector({ id }: { id: string }) {
  const store = useSession(id);
  const [full, setFull] = useState(false);
  useEffect(() => {
    const onChange = () => setFull(!!document.fullscreenElement);
    document.addEventListener('fullscreenchange', onChange);
    return () => document.removeEventListener('fullscreenchange', onChange);
  }, []);

  if (!store.detail) {
    if (store.gone) return <p class="status-line">{t('run.gone')}</p>;
    return store.error ? <Failed error={store.error} retry={store.retry} /> : <Loading />;
  }
  const lobby = store.detail.session.status === 'lobby';
  return (
    <main class={lobby ? 'projector projector--brand' : 'projector'}>
      <header class="projector__head">
        <span class="projector__mark">
          <Mark size={28} />
          AirQuiz
        </span>
        {!window.opener && (
          <a class="btn projector__full" href={paths.session(id)}>
            {t('common.back')}
          </a>
        )}
        {!full && document.fullscreenEnabled && (
          <button
            type="button"
            class="btn projector__full"
            onClick={() => document.documentElement.requestFullscreen?.().catch(() => {})}
          >
            {t('projector.fullscreen')}
          </button>
        )}
      </header>
      <Screen detail={store.detail} store={store} />
    </main>
  );
}
