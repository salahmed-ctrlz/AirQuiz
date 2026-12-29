import { useEffect } from 'preact/hooks';

/**
 * Keeps the screen on where the browser allows it. Plain-HTTP classroom
 * addresses usually do not, and nothing depends on it.
 */
export function useWakeLock(): void {
  useEffect(() => {
    const api = (navigator as Partial<Navigator>).wakeLock;
    if (!api) return;
    let lock: WakeLockSentinel | null = null;
    let left = false;
    const take = async () => {
      if (document.visibilityState !== 'visible') return;
      try {
        lock = await api.request('screen');
        if (left) void lock.release();
      } catch {
        // Refused on low battery; the screen may sleep.
      }
    };
    void take();
    document.addEventListener('visibilitychange', take);
    return () => {
      left = true;
      document.removeEventListener('visibilitychange', take);
      void lock?.release();
    };
  }, []);
}
