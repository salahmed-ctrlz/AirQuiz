import { ApiFailure } from '@shared/api/client';
import type { Issue } from '@shared/api/types/Issue';
import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { Dialog } from '@shared/ui/Dialog';
import { IconClose, IconScreen } from '@shared/ui/icons';
import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import { SettingsForm } from '../sessions/SettingsForm';
import '../sessions/sessions.css';
import { act, actOn, report } from './actions';
import { JoinSign } from './JoinSign';
import type { SessionStore } from './useSession';

function SettingsDialog(props: {
  detail: SessionDetail;
  store: SessionStore;
  onClose: () => void;
}) {
  const { session, questions } = props.detail;
  const [settings, setSettings] = useState(session.settings);
  const [issues, setIssues] = useState<Issue[]>([]);
  const save = async () => {
    try {
      props.store.setSession(await api.saveSessionSettings(session.id, settings));
      toast({ text: t('run.settingsSaved') });
      props.onClose();
    } catch (error) {
      setIssues(error instanceof ApiFailure ? error.issues : []);
      report(error);
    }
  };
  return (
    <Dialog
      title={t('run.settings')}
      closeLabel={t('common.close')}
      onClose={props.onClose}
      variant="sheet"
      actions={
        <>
          <button type="button" class="btn" onClick={props.onClose}>
            {t('common.cancel')}
          </button>
          <button type="button" class="btn btn--primary" onClick={save}>
            {t('run.saveSettings')}
          </button>
        </>
      }
    >
      <SettingsForm
        value={settings}
        onChange={setSettings}
        issues={issues}
        path="settings."
        questionCount={questions.length}
      />
    </Dialog>
  );
}

export function Lobby({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { session, rows } = detail;
  const [editing, setEditing] = useState(false);
  const people = rows.filter((row) => row.status !== 'removed');
  const live = session.settings.mode === 'live';

  return (
    <div class="lobby">
      <JoinSign session={session} />
      <div class="lobby__people">
        <div class="lobby__bar">
          <h2 aria-live="polite">{people.length
              ? t('run.joined', { count: people.length })
              : t('run.nobodyJoined')}</h2>
          <button
            type="button"
            class="btn btn--primary btn--big"
            onClick={() => act(session.id, { action: 'start' }, store.setSession)}
          >
            {live ? t('run.startLive') : t('run.startExam')}
          </button>
        </div>
        <div class="row">
          <a class="btn" href={paths.projector(session.id)} target="_blank" rel="noopener">
            <IconScreen />
            {t('run.projector')}
          </a>
          <button type="button" class="btn btn--quiet" onClick={() => setEditing(true)}>
            {t('run.settings')}
          </button>
        </div>
        {people.length === 0 ? (
          <p class="muted">{t('run.waiting')}</p>
        ) : (
          <ul class="names">
            {people.map((person) => (
              <li key={person.id} data-offline={!person.online}>
                <span dir="auto">
                  {person.name}
                  {!person.online && <small> {t('run.row.offline')}</small>}
                </span>
                <button
                  type="button"
                  class="btn btn--quiet btn--icon"
                  aria-label={`${t('person.remove')} ${person.name}`}
                  onClick={() => actOn(session.id, person.id, { action: 'remove' })}
                >
                  <IconClose size={16} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      {editing && (
        <SettingsDialog detail={detail} store={store} onClose={() => setEditing(false)} />
      )}
    </div>
  );
}
