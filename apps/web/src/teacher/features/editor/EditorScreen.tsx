import type { Issue } from '@shared/api/types/Issue';
import type { Quiz } from '@shared/api/types/Quiz';
import { Dialog } from '@shared/ui/Dialog';
import { IconBack, IconRedo, IconUndo } from '@shared/ui/icons';
import { toast } from '@shared/ui/Toast';
import { useEffect, useRef, useState } from 'preact/hooks';
import { Failed, Loading } from '../../app/Page';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import type { SaveState } from './autosave';
import { insertQuestion, moveQuestion, removeQuestion, setQuestion } from './edits';
import { hasIssueUnder, issueAt, questionOf } from './issues';
import { blankQuestion, copyQuestion } from './model';
import { Preview } from './Preview';
import { QuestionForm } from './QuestionForm';
import { type ListActions, QuestionList } from './QuestionList';
import { QuizDetails } from './QuizDetails';
import { type Edit, useEditor } from './useEditor';
import './editor.css';

/**
 * A question still being written should not be covered in red. Its errors show
 * once the teacher has moved on from it, or asks what is missing.
 */
function useVisibleIssues(save: SaveState, questions: Quiz['questions'], selected: number) {
  const [seen, setSeen] = useState<ReadonlySet<string>>(new Set());
  const [all, setAll] = useState(false);
  const last = useRef<string | undefined>(undefined);
  const current = questions[selected]?.id;
  useEffect(() => {
    const left = last.current;
    last.current = current;
    if (left && left !== current) setSeen((s) => new Set(s).add(left));
  }, [current]);

  const issues = save.kind === 'invalid' ? save.issues : [];
  const [kept, setKept] = useState<Issue[]>([]);
  // Keep showing the last known problems while the next attempt is in flight.
  useEffect(() => {
    if (save.kind === 'invalid') setKept(save.issues);
    if (save.kind === 'saved') {
      setKept([]);
      setAll(false);
    }
  }, [save]);

  const known = issues.length ? issues : kept;
  const visible = all
    ? known
    : known.filter((issue) => {
        const index = questionOf(issue);
        return index === null ? false : seen.has(questions[index]?.id ?? '');
      });
  return { visible, known, showAll: () => setAll(true) };
}

function SaveStatus(props: {
  save: SaveState;
  isNew: boolean;
  issues: Issue[];
  show: () => void;
}) {
  const { save, issues } = props;
  if (save.kind === 'invalid') {
    return (
      <span class="save-status" data-state="invalid">
        <span role="status">
          {props.isNew ? t('editor.save.new') : t('editor.save.invalid', { count: issues.length })}
        </span>
        <button type="button" class="btn btn--quiet link" onClick={props.show}>
          {t('editor.show')}
        </button>
      </span>
    );
  }
  return (
    <span class="save-status" role="status" data-state={save.kind}>
      {t(`editor.save.${save.kind}`)}
    </span>
  );
}

function focusPrompt(id: string) {
  requestAnimationFrame(() => document.getElementById(`prompt-${id}`)?.focus());
}

function listActions(quiz: Quiz, edit: Edit, select: (i: number) => void): ListActions {
  const add = (at: number) => {
    const question = blankQuestion();
    edit((q) => insertQuestion(q, at, question));
    select(at);
    focusPrompt(question.id);
  };
  return {
    select,
    add: () => add(quiz.questions.length),
    move(from, to) {
      edit((q) => moveQuestion(q, from, to));
      select(Math.max(0, Math.min(quiz.questions.length - 1, to)));
    },
    duplicate(index) {
      const original = quiz.questions[index];
      if (!original) return;
      edit((q) => insertQuestion(q, index + 1, copyQuestion(original)));
      select(index + 1);
    },
    remove(index) {
      const removed = quiz.questions[index];
      if (!removed) return;
      edit((q) => removeQuestion(q, index));
      select(Math.max(0, index - 1));
      toast({
        text: t('editor.deleted', { n: index + 1 }),
        action: {
          label: t('common.undo'),
          run: () => edit((q) => insertQuestion(q, index, removed)),
        },
      });
    },
  };
}

export default function EditorScreen({ id }: { id: string }) {
  const editor = useEditor(id);
  const [selectedAt, setSelected] = useState(0);
  const [listOpen, setListOpen] = useState(false);
  const [preview, setPreview] = useState(false);
  const { quiz, edit } = editor;
  const selected = Math.max(0, Math.min(selectedAt, (quiz?.questions.length ?? 1) - 1));
  const issues = useVisibleIssues(editor.save, quiz?.questions ?? [], selected);

  const keys = useRef<(event: KeyboardEvent) => void>(() => {});
  keys.current = (event) => {
    if (!quiz || document.querySelector('dialog[open]')) return;
    const actions = listActions(quiz, edit, setSelected);
    const command = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    if (command && key === 'z') {
      // One history for typing and structure, in place of the field's own.
      event.preventDefault();
      if (event.shiftKey) editor.redo();
      else editor.undo();
    } else if (command && key === 'y') {
      event.preventDefault();
      editor.redo();
    } else if (command && event.key === 'Enter') {
      event.preventDefault();
      const question = blankQuestion();
      edit((q) => insertQuestion(q, selected + 1, question));
      setSelected(selected + 1);
      focusPrompt(question.id);
    } else if (command && key === 's') {
      event.preventDefault();
      editor.saveNow();
    } else if (event.altKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
      event.preventDefault();
      actions.move(selected, selected + (event.key === 'ArrowUp' ? -1 : 1));
    }
  };
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => keys.current(event);
    addEventListener('keydown', onKey);
    return () => removeEventListener('keydown', onKey);
  }, []);

  if (editor.loadError) return <Failed error={editor.loadError} retry={editor.retry} />;
  if (!quiz) return <Loading />;

  const actions = listActions(quiz, edit, (index) => {
    setSelected(index);
    setListOpen(false);
  });
  const question = quiz.questions[selected];
  const list = (
    <QuestionList
      questions={quiz.questions}
      selected={selected}
      issues={issues.visible}
      actions={actions}
    />
  );

  const start = async () => {
    await editor.saveNow();
    const saved = editor.savedId();
    if (saved === 'new') issues.showAll();
    else navigate(paths.newSession(saved));
  };

  return (
    <div class="editor">
      <div class="editor__head">
        <a class="back" href={paths.quizzes()}>
          <IconBack />
          {t('editor.back')}
        </a>
        <SaveStatus
          save={editor.save}
          isNew={editor.savedId() === 'new'}
          issues={issues.known}
          show={issues.showAll}
        />
        <div class="editor__actions">
          <button
            type="button"
            class="btn btn--quiet btn--icon"
            aria-label={t('common.undo')}
            disabled={!editor.canUndo}
            onClick={editor.undo}
          >
            <IconUndo />
          </button>
          <button
            type="button"
            class="btn btn--quiet btn--icon"
            aria-label={t('common.redo')}
            disabled={!editor.canRedo}
            onClick={editor.redo}
          >
            <IconRedo />
          </button>
          <button type="button" class="btn" disabled={!question} onClick={() => setPreview(true)}>
            {t('editor.preview')}
          </button>
          <button type="button" class="btn btn--primary" onClick={start}>
            {t('editor.start')}
          </button>
        </div>
      </div>

      {editor.save.kind === 'conflict' && (
        <div class="notice" role="alert">
          <p>{t('editor.conflictBody')}</p>
          <div class="row">
            <button type="button" class="btn" onClick={editor.reload}>
              {t('editor.conflictReload')}
            </button>
            <button type="button" class="btn" onClick={editor.keepMine}>
              {t('editor.conflictKeep')}
            </button>
          </div>
        </div>
      )}
      {editor.restored && (
        <div class="notice" role="status">
          <p>{t('editor.restored')}</p>
          <button type="button" class="btn" onClick={editor.reload}>
            {t('editor.discard')}
          </button>
        </div>
      )}

      <input
        class="title-input"
        dir="auto"
        aria-label={t('editor.titleLabel')}
        placeholder={t('editor.titlePlaceholder')}
        aria-invalid={issueAt(issues.visible, 'title') ? true : undefined}
        value={quiz.title}
        onInput={(e) => {
          const title = e.currentTarget.value;
          edit((q) => ({ ...q, title }), 'title');
        }}
      />
      {issueAt(issues.visible, 'title') && (
        <p class="field-error">{issueAt(issues.visible, 'title')}</p>
      )}
      <QuizDetails quiz={quiz} issues={issues.visible} edit={edit} />

      <div class="strip">
        <button type="button" class="btn" onClick={() => setListOpen(true)}>
          {t('editor.allQuestions')}
        </button>
        <ol>
          {quiz.questions.map((q, index) => (
            <li key={q.id}>
              <button
                type="button"
                aria-current={index === selected ? 'true' : undefined}
                aria-label={t('editor.question', { n: index + 1 })}
                data-state={q.prompt.trim() ? 'filled' : 'empty'}
                data-broken={hasIssueUnder(issues.visible, `questions.${index}`)}
                onClick={() => setSelected(index)}
              >
                {index + 1}
              </button>
            </li>
          ))}
        </ol>
      </div>

      <div class="editor__panes">
        <aside class="editor__list" aria-label={t('editor.questions')}>
          {list}
        </aside>
        {question ? (
          <QuestionForm
            key={question.id}
            question={question}
            index={selected}
            issues={issues.visible}
            onChange={(next, key) => edit((q) => setQuestion(q, selected, next), key)}
          />
        ) : (
          <div class="stack">
            <p>{t('editor.noQuestions')}</p>
            <div>
              <button type="button" class="btn" onClick={actions.add}>
                {t('editor.addQuestion')}
              </button>
            </div>
          </div>
        )}
      </div>

      {listOpen && (
        <Dialog
          title={t('editor.questions')}
          closeLabel={t('common.close')}
          onClose={() => setListOpen(false)}
          variant="sheet"
        >
          {list}
        </Dialog>
      )}
      {preview && (
        <Preview questions={quiz.questions} start={selected} onClose={() => setPreview(false)} />
      )}
    </div>
  );
}
