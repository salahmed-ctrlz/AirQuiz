import type { Quiz } from '@shared/api/types/Quiz';

/** A copy of unsaved work, so a closed tab or a dead battery loses nothing. */
const key = (id: string) => `airquiz.draft.${id}`;

export function keepDraft(id: string, quiz: Quiz) {
  try {
    localStorage.setItem(key(id), JSON.stringify(quiz));
  } catch {
    // Storage is full or blocked; autosave still runs.
  }
}

export function readDraft(id: string): Quiz | null {
  try {
    const draft = JSON.parse(localStorage.getItem(key(id)) ?? 'null') as Quiz | null;
    return draft && Array.isArray(draft.questions) ? draft : null;
  } catch {
    return null;
  }
}

export function dropDraft(id: string) {
  try {
    localStorage.removeItem(key(id));
  } catch {
    // Nothing to clean up if storage is unavailable.
  }
}
