import type { ImportResult } from '@shared/api/types/ImportResult';
import type { ImportWarning } from '@shared/api/types/ImportWarning';
import type { Quiz } from '@shared/api/types/Quiz';
import { ApiFailure } from '@shared/api/client';
import { confirm } from '@shared/ui/Confirm';
import { Dialog } from '@shared/ui/Dialog';
import { toast } from '@shared/ui/Toast';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import { keepDraft, readDraft } from '../editor/draft';
import { ImportProblems } from './ImportProblems';

type State =
  | { step: 'choose'; error?: unknown }
  | { step: 'reading'; name: string }
  | { step: 'review'; result: ImportResult; saving: boolean; error?: unknown };

const ACCEPT = '.airquiz,.json,.csv,.gift,.txt,.xml,.zip';

/** Warnings grouped by where in the file they happened, whole-file ones first. */
function byPlace(warnings: ImportWarning[]) {
  const groups = new Map<number | null, string[]>();
  for (const warning of warnings) {
    groups.set(warning.at, [...(groups.get(warning.at) ?? []), warning.message]);
  }
  return [...groups].sort(([a], [b]) => (a ?? -1) - (b ?? -1));
}

export function ImportDialog(props: {
  file: File | null;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [state, setState] = useState<State>({ step: 'choose' });

  const read = async (file: File) => {
    setState({ step: 'reading', name: file.name });
    try {
      const result = await api.importQuiz(file, file.name);
      setState({ step: 'review', result, saving: false });
    } catch (error) {
      setState({ step: 'choose', error });
    }
  };

  // biome-ignore lint/correctness/useExhaustiveDependencies: a dropped file is read once.
  useEffect(() => {
    if (props.file) read(props.file);
  }, []);

  const save = async (result: ImportResult) => {
    setState({ step: 'review', result, saving: true });
    const remaining = [...result.quizzes];
    try {
      while (remaining[0]) {
        const quiz = remaining[0];
        await api.createQuiz({ ...quiz, title: quiz.title || t('import.untitled') });
        remaining.shift();
      }
      toast({ text: t('import.saved', { count: result.quizzes.length }) });
      props.onSaved();
      props.onClose();
    } catch (error) {
      // Keep only what was not saved, so a retry cannot create duplicates.
      setState({
        step: 'review',
        result: { ...result, quizzes: remaining },
        saving: false,
        error,
      });
      props.onSaved();
    }
  };

  /** A quiz the server will not take as it is goes to the editor, unsaved. */
  const fix = async (quiz: Quiz) => {
    if (readDraft('new')) {
      const ok = await confirm({
        title: t('import.replaceTitle'),
        body: t('import.replaceBody'),
        confirmLabel: t('import.fix'),
        cancelLabel: t('common.cancel'),
        closeLabel: t('common.close'),
        danger: true,
      });
      if (!ok) return;
    }
    keepDraft('new', { ...quiz, id: 'new', title: quiz.title || t('import.untitled') });
    props.onClose();
    navigate(paths.editor('new'));
  };

  const review = state.step === 'review' ? state : null;
  const rejected =
    review?.error instanceof ApiFailure && review.error.code === 'invalid' ? review.error : null;
  const first = review?.result.quizzes[0];
  const count = review?.result.quizzes.length ?? 0;

  return (
    <Dialog
      title={t('import.title')}
      closeLabel={t('common.close')}
      onClose={props.onClose}
      wide
      actions={
        review && (
          <>
            <button type="button" class="btn" onClick={props.onClose}>
              {t('common.cancel')}
            </button>
            {rejected && first && (
              <button type="button" class="btn btn--primary" onClick={() => fix(first)}>
                {t('import.fix')}
              </button>
            )}
            {count > 0 && !rejected && (
              <button
                type="button"
                class="btn btn--primary"
                disabled={review.saving}
                onClick={() => save(review.result)}
              >
                {t('import.save', { count })}
              </button>
            )}
          </>
        )
      }
    >
      {state.step === 'choose' && (
        <div class="stack">
          {state.error !== undefined && (
            <p class="form-error" role="alert">
              {errorText(state.error)}
            </p>
          )}
          <p>{t('quizzes.empty.body')}</p>
          <label class="btn btn--primary file-button">
            {t('import.choose')}
            <input
              type="file"
              class="sr-only"
              accept={ACCEPT}
              onChange={(e) => {
                const file = e.currentTarget.files?.[0];
                if (file) read(file);
              }}
            />
          </label>
        </div>
      )}
      {state.step === 'reading' && <p role="status">{t('import.reading', { name: state.name })}</p>}
      {review && (
        <div class="stack">
          {review.error !== undefined && (
            <p class="form-error" role="alert">
              {errorText(review.error)}
            </p>
          )}
          {rejected && <ImportProblems issues={rejected.issues} />}
          {count === 0 ? (
            <p>{t('import.empty')}</p>
          ) : (
            <>
              <p>{t('import.found', { count })}</p>
              <ul class="found">
                {review.result.quizzes.map((quiz, index) => (
                  <li key={quiz.id || index}>
                    <strong dir="auto">{quiz.title || t('import.untitled')}</strong>
                    <span class="muted">
                      {t('common.questions', { count: quiz.questions.length })}
                    </span>
                  </li>
                ))}
              </ul>
            </>
          )}
          {review.result.warnings.length === 0 ? (
            <p class="muted">{t('import.noWarnings')}</p>
          ) : (
            <>
              <h3>{t('import.warnings', { count: review.result.warnings.length })}</h3>
              <table class="table">
                <tbody>
                  {byPlace(review.result.warnings).map(([at, messages]) => (
                    <tr key={at ?? 'file'}>
                      <th scope="row">
                        {at === null ? t('import.general') : t('import.at', { n: at })}
                      </th>
                      <td>
                        {messages.map((message) => (
                          <p key={message} dir="auto">
                            {message}
                          </p>
                        ))}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </>
          )}
        </div>
      )}
    </Dialog>
  );
}
