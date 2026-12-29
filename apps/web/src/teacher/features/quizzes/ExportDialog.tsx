import type { QuizFormat } from '@shared/api/client';
import { Dialog } from '@shared/ui/Dialog';
import { api } from '../../app/api';
import { t } from '../../i18n';

const FORMATS: QuizFormat[] = ['airquiz', 'csv', 'gift', 'aiken', 'moodle', 'json'];

export function ExportDialog(props: { id: string; title: string; onClose: () => void }) {
  return (
    <Dialog
      title={t('export.title', { title: props.title })}
      closeLabel={t('common.close')}
      onClose={props.onClose}
    >
      <ul class="formats">
        {FORMATS.map((format) => (
          <li key={format}>
            <a
              class={format === 'airquiz' ? 'btn btn--primary' : undefined}
              href={api.quizExportUrl(props.id, format)}
              download
              onClick={props.onClose}
            >
              {t(`export.${format}`)}
            </a>
          </li>
        ))}
      </ul>
      <p class="muted">{t('export.note')}</p>
    </Dialog>
  );
}
