import { ApiFailure } from '@shared/api/client';
import type { Issue } from '@shared/api/types/Issue';
import type { Quiz } from '@shared/api/types/Quiz';

export type SaveState =
  | { kind: 'saved' }
  | { kind: 'pending' }
  | { kind: 'saving' }
  | { kind: 'invalid'; issues: Issue[] }
  | { kind: 'conflict' }
  | { kind: 'failed'; error: unknown };

export interface AutosaveOptions {
  /** Creates the quiz when its id is `new`, otherwise replaces it. */
  save: (quiz: Quiz) => Promise<Quiz>;
  onState: (state: SaveState) => void;
  onSaved: (saved: Quiz) => void;
  delay?: number;
}

const RETRY_MS = [2000, 4000, 8000, 15000];

/**
 * Saves a quiz shortly after the last change, one request at a time. The
 * server's `updated_at` is carried forward so an edit made elsewhere is
 * reported instead of overwritten.
 */
export function createAutosave(options: AutosaveOptions) {
  const delay = options.delay ?? 800;
  let latest: Quiz | null = null;
  let base = { id: 'new', updated_at: 0, created_at: 0 };
  let timer: ReturnType<typeof setTimeout> | undefined;
  let running = false;
  let blocked = false;
  let failures = 0;

  const report = (state: SaveState) => options.onState(state);

  function wait(ms: number) {
    clearTimeout(timer);
    timer = setTimeout(run, ms);
  }

  async function run(): Promise<void> {
    clearTimeout(timer);
    if (running || blocked || !latest) return;
    const sending = latest;
    latest = null;
    running = true;
    report({ kind: 'saving' });
    try {
      const saved = await options.save({ ...sending, ...base });
      base = { id: saved.id, updated_at: saved.updated_at, created_at: saved.created_at };
      failures = 0;
      running = false;
      options.onSaved(saved);
      if (latest) wait(delay);
      else report({ kind: 'saved' });
    } catch (error) {
      running = false;
      const newer: Quiz | null = latest;
      latest = newer ?? sending;
      if (error instanceof ApiFailure && error.code === 'conflict') {
        blocked = true;
        report({ kind: 'conflict' });
      } else if (error instanceof ApiFailure && error.code === 'invalid') {
        // Nothing to retry until the teacher changes something.
        if (newer) wait(delay);
        else report({ kind: 'invalid', issues: error.issues });
      } else {
        report({ kind: 'failed', error });
        wait(RETRY_MS[Math.min(failures++, RETRY_MS.length - 1)] ?? 15000);
      }
    }
  }

  return {
    /** Call with the version loaded from the server before any change. */
    start(quiz: Quiz) {
      base = { id: quiz.id, updated_at: quiz.updated_at, created_at: quiz.created_at };
      latest = null;
      blocked = false;
      clearTimeout(timer);
    },
    change(quiz: Quiz) {
      latest = quiz;
      if (blocked) return;
      report({ kind: 'pending' });
      wait(delay);
    },
    /** Keeps this device's version after a conflict. */
    overwrite(current: Quiz) {
      base = { ...base, updated_at: current.updated_at };
      blocked = false;
      return run();
    },
    flush: run,
    dispose() {
      clearTimeout(timer);
      // One last attempt so leaving the editor does not drop the final words.
      if (latest && !blocked && !running) void run();
    },
    get dirty() {
      return latest !== null || running;
    },
  };
}

export type Autosave = ReturnType<typeof createAutosave>;
