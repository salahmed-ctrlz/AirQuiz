import { useEffect } from 'preact/hooks';
import { t } from '../i18n';
import type { Play } from '../state/play';
import { storageWorks } from '../state/storage';
import { Shell, Statement } from '../ui/Shell';
import { useWakeLock } from '../ui/useWakeLock';

/** Joined, waiting for the teacher to approve the device or to start. */
export function Waiting({ play }: { play: Play }) {
  const state = play.state.value;
  const approval = play.pending.value;
  useWakeLock();

  useEffect(() => {
    document.title = state?.title ? `${state.title} - AirQuiz` : 'AirQuiz';
  }, [state?.title]);

  return (
    <Shell
      title={<span dir="auto">{state?.title ?? 'AirQuiz'}</span>}
      link={play.link.value}
      onRetry={play.reconnect}
    >
      {approval ? (
        <Statement title={t('wait.approvalTitle')}>
          <p>{t('wait.approval')}</p>
        </Statement>
      ) : (
        <Statement title={t('wait.startTitle')}>
          <p>
            <strong>{t('wait.as', { name: play.name.value })}</strong>
          </p>
          <p>{t('wait.start')}</p>
          {state?.track_focus && <p class="notice">{t('notice.focus')}</p>}
          {state && !state.allow_back && state.mode === 'exam' && (
            <p class="notice">{t('notice.noBack')}</p>
          )}
          {!storageWorks() && <p class="notice notice--warn">{t('notice.noStorage')}</p>}
        </Statement>
      )}
    </Shell>
  );
}
