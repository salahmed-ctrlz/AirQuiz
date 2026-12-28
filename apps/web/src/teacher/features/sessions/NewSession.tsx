import { ApiFailure } from '@shared/api/client';
import type { Issue } from '@shared/api/types/Issue';
import type { QuizSummary } from '@shared/api/types/QuizSummary';
import type { SessionSettings } from '@shared/api/types/SessionSettings';
import { Field } from '@shared/ui/Field';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { Loaded, PageHead } from '../../app/Page';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';
import { SettingsForm } from './SettingsForm';
import './sessions.css';

function Form(props: {
  quizzes: QuizSummary[];
  defaults: SessionSettings;
  quizId: string | null;
}) {
  const [quizId, setQuizId] = useState(
    props.quizId ?? (props.quizzes.length === 1 ? (props.quizzes[0]?.id ?? '') : ''),
  );
  const [title, setTitle] = useState('');
  const [settings, setSettings] = useState(props.defaults);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const quiz = props.quizzes.find((q) => q.id === quizId);
  const issues: Issue[] = error instanceof ApiFailure ? error.issues : [];

  const create = async (event: Event) => {
    event.preventDefault();
    if (!quiz) return;
    setBusy(true);
    setError(null);
    try {
      const session = await api.createSession({
        quiz_id: quiz.id,
        title: title.trim() || null,
        settings,
      });
      navigate(paths.session(session.id));
    } catch (cause) {
      setError(cause);
      setBusy(false);
    }
  };

  return (
    <form class="stack new-session" onSubmit={create}>
      <Field label={t('new.quiz')}>
        {(ids) => (
          <select
            {...ids}
            class="input"
            required
            value={quizId}
            onChange={(e) => setQuizId(e.currentTarget.value)}
          >
            <option value="" disabled>
              {t('new.chooseQuiz')}
            </option>
            {props.quizzes.map((q) => (
              <option key={q.id} value={q.id}>
                {q.title}
              </option>
            ))}
          </select>
        )}
      </Field>
      <Field label={t('new.name')} hint={t('new.nameHint')}>
        {(ids) => (
          <input
            {...ids}
            class="input"
            dir="auto"
            placeholder={quiz?.title}
            value={title}
            onInput={(e) => setTitle(e.currentTarget.value)}
          />
        )}
      </Field>
      <SettingsForm
        value={settings}
        onChange={setSettings}
        issues={issues}
        path="settings."
        questionCount={quiz?.question_count}
      />
      {error !== null && (
        <p class="form-error" role="alert">
          {errorText(error)}
        </p>
      )}
      <div class="pinned">
        <button type="submit" class="btn btn--primary btn--big" disabled={busy || !quiz}>
          {busy ? t('new.creating') : t('new.create')}
        </button>
      </div>
    </form>
  );
}

export default function NewSession({ quizId }: { quizId: string | null }) {
  const load = useLoad(async () => {
    const [quizzes, settings] = await Promise.all([api.quizzes(), api.settings()]);
    return { quizzes, defaults: settings.session_defaults };
  }, 'new');
  return (
    <>
      <PageHead title={t('new.title')} />
      <Loaded load={load}>
        {(data) =>
          data.quizzes.length === 0 ? (
            <div class="status-line">
              <p>{t('new.noQuizzes')}</p>
              <a class="btn" href={paths.quizzes()}>
                {t('nav.quizzes')}
              </a>
            </div>
          ) : (
            <Form quizzes={data.quizzes} defaults={data.defaults} quizId={quizId} />
          )
        }
      </Loaded>
    </>
  );
}
