import { ApiFailure } from '@shared/api/client';
import type { Quiz } from '@shared/api/types/Quiz';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../../app/api';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { createAutosave, type SaveState } from './autosave';
import { dropDraft, keepDraft, readDraft } from './draft';
import { type History, record, redo, startHistory, undo } from './history';
import { blankQuiz } from './model';

export type Edit = (recipe: (quiz: Quiz) => Quiz, key?: string) => void;

const content = (quiz: Quiz) =>
  JSON.stringify([quiz.title, quiz.description, quiz.tags, quiz.questions]);

export function useEditor(id: string) {
  const [history, setHistory] = useState<History<Quiz> | null>(null);
  const [save, setSave] = useState<SaveState>({ kind: 'saved' });
  const [loadError, setLoadError] = useState<unknown>(null);
  const [restored, setRestored] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const original = useRef<Quiz | null>(null);
  const current = useRef<Quiz | null>(null);
  const draftId = useRef(id);

  const autosave = useMemo(
    () =>
      createAutosave({
        save: (quiz) => (quiz.id === 'new' ? api.createQuiz(quiz) : api.saveQuiz(quiz)),
        onState: setSave,
        onSaved: (saved) => {
          dropDraft(draftId.current);
          original.current = saved;
          // A brand new quiz now has an address of its own; no reload, so typing is not lost.
          if (draftId.current === 'new') {
            draftId.current = saved.id;
            window.history.replaceState(null, '', paths.editor(saved.id) + location.search);
          }
        },
      }),
    [],
  );

  useEffect(() => {
    let live = true;
    setLoadError(null);
    const load = id === 'new' ? Promise.resolve(blankQuiz()) : api.quiz(id);
    load.then(
      (quiz) => {
        if (!live) return;
        original.current = quiz;
        autosave.start(quiz);
        const draft = readDraft(id);
        const recovered = draft && content(draft) !== content(quiz) ? draft : null;
        setRestored(recovered !== null);
        const present = recovered ? { ...recovered, updated_at: quiz.updated_at } : quiz;
        current.current = present;
        setHistory(startHistory(present));
        if (recovered) autosave.change(present);
      },
      (error: unknown) => live && setLoadError(error),
    );
    return () => {
      live = false;
    };
  }, [id, attempt]);

  useEffect(() => () => autosave.dispose(), [autosave]);

  useEffect(() => {
    const warn = (event: BeforeUnloadEvent) => {
      if (autosave.dirty) event.preventDefault();
    };
    addEventListener('beforeunload', warn);
    return () => removeEventListener('beforeunload', warn);
  }, [autosave]);

  const apply = (change: (h: History<Quiz>) => History<Quiz>) => {
    setHistory((previous) => {
      if (!previous) return previous;
      const next = change(previous);
      if (next.present !== previous.present) {
        current.current = next.present;
        keepDraft(draftId.current, next.present);
        autosave.change(next.present);
      }
      return next;
    });
  };

  const edit: Edit = (recipe, key) => apply((h) => record(h, recipe(h.present), key ?? null));

  const reload = async () => {
    dropDraft(draftId.current);
    setHistory(null);
    setSave({ kind: 'saved' });
    if (draftId.current === 'new') navigate(paths.quizzes());
    else setAttempt((n) => n + 1);
  };

  const keepMine = async () => {
    try {
      const theirs = await api.quiz(draftId.current);
      if (current.current) {
        autosave.change(current.current);
        await autosave.overwrite(theirs);
      }
    } catch (error) {
      setSave({ kind: 'failed', error });
    }
  };

  return {
    quiz: history?.present ?? null,
    canUndo: (history?.past.length ?? 0) > 0,
    canRedo: (history?.future.length ?? 0) > 0,
    edit,
    undo: () => apply(undo),
    redo: () => apply(redo),
    save,
    restored,
    notFound: loadError instanceof ApiFailure && loadError.code === 'not_found',
    loadError,
    retry: () => setAttempt((n) => n + 1),
    reload,
    keepMine,
    savedId: () => draftId.current,
    saveNow: () => autosave.flush(),
  };
}
