/** Undo and redo over immutable values. Unchanged parts are shared, so steps are cheap. */
export interface History<T> {
  past: T[];
  present: T;
  future: T[];
  /** Consecutive changes with the same key, close in time, undo together. */
  lastKey: string | null;
  lastAt: number;
}

const LIMIT = 200;
export const MERGE_MS = 1200;

export const startHistory = <T>(present: T): History<T> => ({
  past: [],
  present,
  future: [],
  lastKey: null,
  lastAt: 0,
});

export function record<T>(
  history: History<T>,
  next: T,
  key: string | null = null,
  now = Date.now(),
): History<T> {
  if (next === history.present) return history;
  const merge = key !== null && key === history.lastKey && now - history.lastAt < MERGE_MS;
  return {
    past: merge ? history.past : [...history.past, history.present].slice(-LIMIT),
    present: next,
    future: [],
    lastKey: key,
    lastAt: now,
  };
}

export function undo<T>(history: History<T>): History<T> {
  const previous = history.past.at(-1);
  if (previous === undefined) return history;
  return {
    past: history.past.slice(0, -1),
    present: previous,
    future: [history.present, ...history.future],
    lastKey: null,
    lastAt: 0,
  };
}

export function redo<T>(history: History<T>): History<T> {
  const [next, ...rest] = history.future;
  if (next === undefined) return history;
  return {
    past: [...history.past, history.present],
    present: next,
    future: rest,
    lastKey: null,
    lastAt: 0,
  };
}
