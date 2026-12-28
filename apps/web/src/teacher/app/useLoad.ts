import { useCallback, useEffect, useState } from 'preact/hooks';

export type Load<T> =
  | { state: 'loading'; data?: undefined; error?: undefined }
  | { state: 'ready'; data: T; error?: undefined }
  | { state: 'error'; data?: undefined; error: unknown };

/** Fetch on mount and when `key` changes; a slow earlier answer never overwrites a later one. */
export function useLoad<T>(load: () => Promise<T>, key: string) {
  const [result, setResult] = useState<Load<T>>({ state: 'loading' });
  const [attempt, setAttempt] = useState(0);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `load` is rebuilt every render.
  useEffect(() => {
    let current = true;
    setResult((previous) => (previous.state === 'ready' ? previous : { state: 'loading' }));
    load().then(
      (data) => current && setResult({ state: 'ready', data }),
      (error: unknown) => current && setResult({ state: 'error', error }),
    );
    return () => {
      current = false;
    };
  }, [key, attempt]);

  const reload = useCallback(() => setAttempt((n) => n + 1), []);
  const mutate = useCallback((change: (data: T) => T) => {
    setResult((previous) =>
      previous.state === 'ready' ? { state: 'ready', data: change(previous.data) } : previous,
    );
  }, []);
  return { ...result, reload, mutate };
}
