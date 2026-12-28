import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { formatDuration } from '@shared/lib/clock';
import { confirm } from '@shared/ui/Confirm';
import { IconScreen } from '@shared/ui/icons';
import { Menu } from '@shared/ui/Menu';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import { act } from './actions';
import { SheetPanel } from './SheetPanel';
import { useExamRemaining } from './useRemaining';
import type { SessionStore } from './useSession';

export function peopleStillWorking(detail: SessionDetail): number {
  return detail.rows.filter((r) => r.status === 'working' || r.status === 'waiting').length;
}

export async function confirmEnd(detail: SessionDetail, store: SessionStore) {
  const working = peopleStillWorking(detail);
  const ok = await confirm({
    title: t('run.endTitle'),
    body: working ? t('run.endBody', { count: working }) : t('run.endBodyNone'),
    confirmLabel: t('run.end'),
    cancelLabel: t('common.cancel'),
    closeLabel: t('common.close'),
    danger: true,
  });
  if (ok) await act(detail.session.id, { action: 'end' }, store.setSession);
}

export function ExamBoard({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { session } = detail;
  const remaining = useExamRemaining(session, store.clock);
  const people = detail.rows.filter((row) => row.status !== 'removed');
  const finished = people.filter((row) => row.status === 'submitted').length;
  const offline = people.filter((row) => !row.online && row.status !== 'submitted').length;
  const away = people.filter((row) => row.focus_losses > 0).length;
  const paused = session.status === 'paused';

  return (
    <>
      <div class="run-bar">
        <div class="run-bar__clock">
          {remaining === null ? (
            <strong>{t('run.noLimit')}</strong>
          ) : (
            <>
              <strong class="figures run-bar__time" role="timer" aria-label={t('run.timeLeft')}>
                {formatDuration(remaining)}
              </strong>
              {paused && <span class="run-bar__paused">{t('run.paused')}</span>}
              {!paused && remaining === 0 && <span>{t('run.timeUp')}</span>}
            </>
          )}
        </div>
        <p class="run-bar__done" role="status">
          {t('run.finishedOf', { done: finished, total: people.length })}
        </p>
        <div class="run-bar__actions">
          {remaining !== null && (
            <Menu
              class="btn"
              label={t('run.addTime')}
              items={[1, 5, 10].map((minutes) => ({
                label: t('run.addMinutes', { count: minutes }),
                run: () => act(session.id, { action: 'add_time', minutes }, store.setSession),
              }))}
            >
              {t('run.addTime')}
            </Menu>
          )}
          <button
            type="button"
            class="btn"
            onClick={() =>
              act(session.id, { action: paused ? 'resume' : 'pause' }, store.setSession)
            }
          >
            {paused ? t('run.resume') : t('run.pause')}
          </button>
          <a class="btn" href={paths.projector(session.id)} target="_blank" rel="noopener">
            <IconScreen />
            {t('run.projector')}
          </a>
          <button type="button" class="btn btn--danger" onClick={() => confirmEnd(detail, store)}>
            {t('run.end')}
          </button>
        </div>
      </div>
      {(offline > 0 || away > 0) && (
        <p class="run-notes">
          {offline > 0 && <span>{t('run.offlineCount', { count: offline })}</span>}
          {away > 0 && <span>{t('run.awayCount', { count: away })}</span>}
        </p>
      )}
      <SheetPanel detail={detail} />
    </>
  );
}
