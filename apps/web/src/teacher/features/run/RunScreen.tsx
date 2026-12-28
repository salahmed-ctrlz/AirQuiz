import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { IconBack } from '@shared/ui/icons';
import { Failed, Loading, PageHead } from '../../app/Page';
import { paths } from '../../app/routes';
import { teachOnline } from '../../app/teachSocket';
import { t } from '../../i18n';
import { actOn } from './actions';
import { Ended } from './Ended';
import { ExamBoard } from './ExamBoard';
import { LiveBoard } from './LiveBoard';
import { Lobby } from './Lobby';
import { type SessionStore, useSession } from './useSession';
import './run.css';

function RejoinRequests({ detail }: { detail: SessionDetail }) {
  return (
    <ul class="rejoins">
      {detail.rejoin_requests.map((request) => (
        <li key={request.participant_id} role="alert">
          <span dir="auto">{t('run.rejoin', { name: request.name })}</span>
          <span class="row">
            <button
              type="button"
              class="btn btn--primary"
              onClick={() =>
                actOn(detail.session.id, request.participant_id, { action: 'approve_rejoin' })
              }
            >
              {t('run.approve')}
            </button>
            <button
              type="button"
              class="btn"
              onClick={() =>
                actOn(detail.session.id, request.participant_id, { action: 'deny_rejoin' })
              }
            >
              {t('run.deny')}
            </button>
          </span>
        </li>
      ))}
    </ul>
  );
}

function Board({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { status, settings } = detail.session;
  if (status === 'lobby') return <Lobby detail={detail} store={store} />;
  if (status === 'ended') return <Ended detail={detail} store={store} />;
  if (settings.mode === 'live') return <LiveBoard detail={detail} store={store} />;
  return <ExamBoard detail={detail} store={store} />;
}

export default function RunScreen({ id }: { id: string }) {
  const store = useSession(id);
  const { detail } = store;

  if (store.gone) {
    return (
      <div class="status-line">
        <p>{t('run.gone')}</p>
        <a class="btn" href={paths.sessions()}>
          {t('nav.sessions')}
        </a>
      </div>
    );
  }
  if (!detail) {
    return store.error ? <Failed error={store.error} retry={store.retry} /> : <Loading />;
  }

  return (
    <>
      <a class="back" href={paths.sessions()}>
        <IconBack />
        {t('nav.sessions')}
      </a>
      <PageHead title={detail.session.title}>
        <p class="muted">
          {t(`mode.${detail.session.settings.mode}`)}, {t(`status.${detail.session.status}`)}
          {detail.session.status !== 'lobby' && (
            <>
              . {t('run.code')} <span class="figures">{detail.session.code}</span>
            </>
          )}
        </p>
      </PageHead>
      {!teachOnline.value && (
        <p class="form-error" role="status">
          {t('run.reconnecting')}
        </p>
      )}
      <RejoinRequests detail={detail} />
      <Board detail={detail} store={store} />
    </>
  );
}
