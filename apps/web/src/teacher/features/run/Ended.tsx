import type { SessionDetail } from '@shared/api/types/SessionDetail';
import { confirm } from '@shared/ui/Confirm';
import { Dialog } from '@shared/ui/Dialog';
import { Field } from '@shared/ui/Field';
import { Menu } from '@shared/ui/Menu';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import { act } from './actions';
import { SheetPanel } from './SheetPanel';
import type { SessionStore } from './useSession';

const FORMATS = ['csv', 'xlsx', 'html'] as const;

export function Ended({ detail, store }: { detail: SessionDetail; store: SessionStore }) {
  const { session, rows } = detail;
  const [reopening, setReopening] = useState(false);
  const [minutes, setMinutes] = useState(10);

  const reset = async () => {
    const ok = await confirm({
      title: t('run.resetTitle'),
      body: t('run.resetBody', { count: rows.length }),
      confirmLabel: t('run.reset'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (ok) await act(session.id, { action: 'reset' }, store.setSession);
  };

  return (
    <>
      <div class="run-bar">
        <p class="run-bar__done" role="status">
          <strong>{t('run.ended')}</strong>{' '}
          {session.released ? t('run.released') : t('run.notReleased')}
        </p>
        <div class="run-bar__actions">
          <button
            type="button"
            class={session.released ? 'btn' : 'btn btn--primary'}
            onClick={() =>
              act(
                session.id,
                { action: session.released ? 'unrelease' : 'release' },
                store.setSession,
              )
            }
          >
            {session.released ? t('run.unrelease') : t('run.release')}
          </button>
          <a class="btn" href={paths.report(session.id)}>
            {t('run.report')}
          </a>
          <Menu
            class="btn"
            label={t('run.export')}
            items={FORMATS.map((format) => ({
              label: t(`run.export.${format}`),
              href: api.sessionExportUrl(session.id, format),
            }))}
          >
            {t('run.export')}
          </Menu>
          <button type="button" class="btn" onClick={() => setReopening(true)}>
            {t('run.reopen')}
          </button>
          <button type="button" class="btn btn--danger" onClick={reset}>
            {t('run.reset')}
          </button>
        </div>
      </div>
      <SheetPanel detail={detail} />
      {reopening && (
        <Dialog
          title={t('run.reopenTitle')}
          closeLabel={t('common.close')}
          onClose={() => setReopening(false)}
          actions={
            <>
              <button type="button" class="btn" onClick={() => setReopening(false)}>
                {t('common.cancel')}
              </button>
              <button
                type="button"
                class="btn btn--primary"
                onClick={async () => {
                  await act(session.id, { action: 'reopen', minutes }, store.setSession);
                  setReopening(false);
                }}
              >
                {t('run.reopen')}
              </button>
            </>
          }
        >
          <div class="stack">
            <p>{t('run.reopenBody')}</p>
            <Field label={t('run.reopenMinutes')}>
              {(ids) => (
                <input
                  {...ids}
                  class="input input--short figures"
                  type="number"
                  min={1}
                  value={minutes}
                  onInput={(e) => setMinutes(Math.max(1, Number(e.currentTarget.value) || 1))}
                />
              )}
            </Field>
          </div>
        </Dialog>
      )}
    </>
  );
}
