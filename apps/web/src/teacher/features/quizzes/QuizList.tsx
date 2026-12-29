import type { QuizSummary } from '@shared/api/types/QuizSummary';
import { IconMore } from '@shared/ui/icons';
import { Menu } from '@shared/ui/Menu';
import { toast } from '@shared/ui/Toast';
import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { formatDate, formatNumber } from '../../app/format';
import { Loaded, PageHead } from '../../app/Page';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';
import { ExportDialog } from './ExportDialog';
import { ImportDialog } from './ImportDialog';
import { sampleQuiz } from './sample';
import './quizzes.css';

/** Hidden at once, deleted only when the chance to undo has passed. */
const pendingDeletes = signal<ReadonlySet<string>>(new Set());

function hide(id: string, hidden: boolean) {
  const next = new Set(pendingDeletes.value);
  if (hidden) next.add(id);
  else next.delete(id);
  pendingDeletes.value = next;
}

function deleteWithUndo(quiz: QuizSummary, reload: () => void) {
  hide(quiz.id, true);
  toast(
    {
      text: t('quizzes.deleted', { title: quiz.title, count: quiz.question_count }),
      action: { label: t('common.undo'), run: () => hide(quiz.id, false) },
    },
    async () => {
      try {
        await api.deleteQuiz(quiz.id);
      } catch (error) {
        hide(quiz.id, false);
        toast({ text: errorText(error), tone: 'error' });
      }
      reload();
    },
  );
}

function useDebounced(value: string, ms: number) {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), ms);
    return () => clearTimeout(timer);
  }, [value, ms]);
  return settled;
}

function Row(props: { quiz: QuizSummary; reload: () => void; onExport: () => void }) {
  const { quiz, reload } = props;
  const duplicate = async () => {
    try {
      const copy = await api.duplicateQuiz(quiz.id);
      toast({ text: t('quizzes.duplicated', { title: copy.title }) });
      reload();
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
  };
  return (
    <tr>
      <td>
        <a class="table-link" href={paths.editor(quiz.id)} dir="auto">
          {quiz.title}
        </a>
        {quiz.description && (
          <p class="quiz-description" dir="auto">
            {quiz.description}
          </p>
        )}
      </td>
      <td class="num" data-label={t('quizzes.col.questions')}>
        {quiz.question_count}
      </td>
      <td class="num" data-label={t('quizzes.col.points')}>
        {formatNumber(quiz.total_points)}
      </td>
      <td class="num" data-label={t('quizzes.col.changed')}>
        {formatDate(quiz.updated_at)}
      </td>
      <td class="actions">
        <span class="quiz-actions">
          <a class="btn" href={paths.newSession(quiz.id)}>
            {t('quizzes.start')}
          </a>
          <Menu
            label={t('common.more', { name: quiz.title })}
            items={[
              { label: t('quizzes.edit'), run: () => navigate(paths.editor(quiz.id)) },
              { label: t('quizzes.duplicate'), run: duplicate },
              { label: t('quizzes.export'), run: props.onExport },
              {
                label: t('quizzes.delete'),
                danger: true,
                run: () => deleteWithUndo(quiz, reload),
              },
            ]}
          >
            <IconMore />
          </Menu>
        </span>
      </td>
    </tr>
  );
}

function Empty({ reload }: { reload: () => void }) {
  const [busy, setBusy] = useState(false);
  const addSample = async () => {
    setBusy(true);
    try {
      await api.createQuiz(sampleQuiz());
      reload();
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
      setBusy(false);
    }
  };
  return (
    <div class="empty stack">
      <h2>{t('quizzes.empty.title')}</h2>
      <p>{t('quizzes.empty.body')}</p>
      <div>
        <button type="button" class="btn" disabled={busy} onClick={addSample}>
          {t('quizzes.empty.sample')}
        </button>
        <p class="muted">{t('quizzes.empty.sampleNote')}</p>
      </div>
    </div>
  );
}

export function QuizList() {
  const [query, setQuery] = useState('');
  const search = useDebounced(query.trim(), 250);
  const load = useLoad(() => api.quizzes(search), search);
  const [importing, setImporting] = useState<{ file: File | null } | null>(null);
  const [exporting, setExporting] = useState<QuizSummary | null>(null);
  const [dragging, setDragging] = useState(false);

  // The whole page takes a dropped file, so there is no small target to hit.
  useEffect(() => {
    const hasFile = (event: DragEvent) => event.dataTransfer?.types.includes('Files');
    const over = (event: DragEvent) => {
      if (!hasFile(event)) return;
      event.preventDefault();
      setDragging(true);
    };
    const leave = (event: DragEvent) => {
      if (!event.relatedTarget) setDragging(false);
    };
    const drop = (event: DragEvent) => {
      if (!hasFile(event)) return;
      event.preventDefault();
      setDragging(false);
      const file = event.dataTransfer?.files[0];
      if (file) setImporting({ file });
    };
    addEventListener('dragover', over);
    addEventListener('dragleave', leave);
    addEventListener('drop', drop);
    return () => {
      removeEventListener('dragover', over);
      removeEventListener('dragleave', leave);
      removeEventListener('drop', drop);
    };
  }, []);

  return (
    <div class="quizzes">
      <PageHead title={t('quizzes.title')}>
        <button type="button" class="btn" onClick={() => setImporting({ file: null })}>
          {t('quizzes.import')}
        </button>
        <a class="btn btn--primary" href={paths.editor('new')}>
          {t('quizzes.new')}
        </a>
      </PageHead>

      <Loaded load={load}>
        {(all) => {
          const rows = all.filter((quiz) => !pendingDeletes.value.has(quiz.id));
          if (rows.length === 0 && !search) return <Empty reload={load.reload} />;
          return (
            <>
              <input
                type="search"
                class="input search"
                placeholder={t('quizzes.search')}
                aria-label={t('quizzes.search')}
                value={query}
                onInput={(e) => setQuery(e.currentTarget.value)}
              />
              {rows.length === 0 ? (
                <p class="status-line" role="status">
                  {t('quizzes.noMatch', { query: search })}
                </p>
              ) : (
                <table class="table table--stack">
                  <thead>
                    <tr>
                      <th scope="col">{t('quizzes.col.title')}</th>
                      <th scope="col" class="num">
                        {t('quizzes.col.questions')}
                      </th>
                      <th scope="col" class="num">
                        {t('quizzes.col.points')}
                      </th>
                      <th scope="col" class="num">
                        {t('quizzes.col.changed')}
                      </th>
                      <th scope="col">
                        <span class="sr-only">{t('quizzes.col.actions')}</span>
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {rows.map((quiz) => (
                      <Row
                        key={quiz.id}
                        quiz={quiz}
                        reload={load.reload}
                        onExport={() => setExporting(quiz)}
                      />
                    ))}
                  </tbody>
                </table>
              )}
            </>
          );
        }}
      </Loaded>

      {dragging && <p class="drop-note">{t('quizzes.drop')}</p>}
      {importing && (
        <ImportDialog
          file={importing.file}
          onClose={() => setImporting(null)}
          onSaved={load.reload}
        />
      )}
      {exporting && (
        <ExportDialog
          id={exporting.id}
          title={exporting.title}
          onClose={() => setExporting(null)}
        />
      )}
    </div>
  );
}
