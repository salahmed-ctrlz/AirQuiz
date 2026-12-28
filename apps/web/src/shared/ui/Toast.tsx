import { signal } from '@preact/signals';

export interface Toast {
  id: number;
  text: string;
  tone?: 'plain' | 'error';
  action?: { label: string; run: () => void };
}

const SHORT_MS = 5000;
const WITH_ACTION_MS = 8000;

const toasts = signal<Toast[]>([]);
const timers = new Map<number, ReturnType<typeof setTimeout>>();
const expiries = new Map<number, () => void>();
let nextId = 1;

function remove(id: number) {
  clearTimeout(timers.get(id));
  timers.delete(id);
  expiries.delete(id);
  toasts.value = toasts.value.filter((toast) => toast.id !== id);
}

/** `onExpire` runs when the message times out without its action being used. */
export function toast(message: Omit<Toast, 'id'>, onExpire?: () => void): number {
  const id = nextId++;
  toasts.value = [...toasts.value, { ...message, id }];
  if (onExpire) expiries.set(id, onExpire);
  const life = message.action ? WITH_ACTION_MS : SHORT_MS;
  timers.set(
    id,
    setTimeout(() => {
      const expire = expiries.get(id);
      remove(id);
      expire?.();
    }, life),
  );
  return id;
}

export function ToastHost() {
  return (
    <output class="toasts">
      {toasts.value.map((item) => (
        <div key={item.id} class={item.tone === 'error' ? 'toast toast--error' : 'toast'}>
          <span>{item.text}</span>
          {item.action && (
            <button
              type="button"
              class="btn btn--quiet"
              onClick={() => {
                item.action?.run();
                remove(item.id);
              }}
            >
              {item.action.label}
            </button>
          )}
        </div>
      ))}
    </output>
  );
}
