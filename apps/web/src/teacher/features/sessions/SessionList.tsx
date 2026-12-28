import type { SessionListItem } from '@shared/api/types/SessionListItem';
import { confirm } from '@shared/ui/Confirm';
import { IconMore } from '@shared/ui/icons';
import { Menu } from '@shared/ui/Menu';
import { toast } from '@shared/ui/Toast';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { formatDate, formatPercent } from '../../app/format';
import { Loaded, PageHead } from '../../app/Page';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';
import './sessions.css';

async function remove(session: SessionListItem, reload: () => void) {
  const ok = await confirm({
    title: t('sessions.deleteTitle'),
    body: t('sessions.deleteBody', { title: session.title, count: session.participants }),
    confirmLabel: t('sessions.delete'),
    cancelLabel: t('common.cancel'),
    closeLabel: t('common.close'),
    danger: true,
  });
  if (!ok) return;
  try {
    await api.deleteSession(session.id);
  } catch (error) {
    toast({ text: errorText(error), tone: 'error' });
  }
  reload();
}

function Row({ session, reload }: { session: SessionListItem; reload: () => void }) {
  return (
    <tr>
      <td>
        <a class="table-link" href={paths.session(session.id)} dir="auto">
          {session.title}
        </a>
        <p class="muted hint-small">
          {t(`mode.${session.settings.mode}`)}, <span class="figures">{session.code}</span>
        </p>
      </td>
      <td data-label={t('sessions.col.status')}>
        {t(`status.${session.status}`)}
        {session.pending > 0 && (
          <p class="to-mark">
            <a href={paths.report(session.id)}>
              {t('sessions.pending', { count: session.pending })}
            </a>
          </p>
        )}
      </td>
      <td class="num" data-label={t('sessions.col.people')}>
        {session.participants}
      </td>
      <td class="num" data-label={t('sessions.col.average')}>
        {formatPercent(session.average_percent)}
      </td>
      <td class="num" data-label={t('sessions.col.date')}>
        {formatDate(session.created_at)}
      </td>
      <td class="actions">
        <Menu
          label={t('common.more', { name: session.title })}
          items={[
            { label: t('sessions.open'), run: () => navigate(paths.session(session.id)) },
            { label: t('sessions.report'), run: () => navigate(paths.report(session.id)) },
            { label: t('sessions.delete'), danger: true, run: () => remove(session, reload) },
          ]}
        >
          <IconMore />
        </Menu>
      </td>
    </tr>
  );
}

export default function SessionList() {
  const load = useLoad(() => api.sessions(), 'sessions');
  return (
    <div class="sessions">
      <PageHead title={t('sessions.title')}>
        <a class="btn btn--primary" href={paths.newSession()}>
          {t('sessions.new')}
        </a>
      </PageHead>
      <Loaded load={load}>
        {(sessions) =>
          sessions.length === 0 ? (
            <div class="status-line">
              <p>{t('sessions.empty')}</p>
              <a class="btn" href={paths.quizzes()}>
                {t('sessions.toQuizzes')}
              </a>
            </div>
          ) : (
            <table class="table table--stack">
              <thead>
                <tr>
                  <th scope="col">{t('sessions.col.title')}</th>
                  <th scope="col">{t('sessions.col.status')}</th>
                  <th scope="col" class="num">
                    {t('sessions.col.people')}
                  </th>
                  <th scope="col" class="num">
                    {t('sessions.col.average')}
                  </th>
                  <th scope="col" class="num">
                    {t('sessions.col.date')}
                  </th>
                  <th scope="col">
                    <span class="sr-only">{t('quizzes.col.actions')}</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {sessions.map((session) => (
                  <Row key={session.id} session={session} reload={load.reload} />
                ))}
              </tbody>
            </table>
          )
        }
      </Loaded>
    </div>
  );
}
