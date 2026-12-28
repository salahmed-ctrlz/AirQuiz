/**
 * localStorage that never throws. Private mode and full disks fall back to
 * memory, which lasts as long as the page.
 */

const memory = new Map<string, string>();
let failing = false;

export function read<T>(key: string): T | null {
  try {
    const raw = memory.get(key) ?? localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : null;
  } catch {
    return null;
  }
}

export function write(key: string, value: unknown): void {
  const raw = JSON.stringify(value);
  try {
    localStorage.setItem(key, raw);
    memory.delete(key);
  } catch {
    failing = true;
    memory.set(key, raw);
  }
}

export function remove(key: string): void {
  memory.delete(key);
  try {
    localStorage.removeItem(key);
  } catch {
    // Nothing was stored there.
  }
}

/** False when answers would not survive a reload. */
export function storageWorks(): boolean {
  try {
    localStorage.setItem('airquiz.probe', '1');
    localStorage.removeItem('airquiz.probe');
    return !failing;
  } catch {
    return false;
  }
}
