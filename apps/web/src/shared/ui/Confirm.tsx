import { signal } from '@preact/signals';
import { Dialog } from './Dialog';

export interface ConfirmRequest {
  title: string;
  /** Names what will be lost. */
  body: string;
  confirmLabel: string;
  cancelLabel: string;
  closeLabel: string;
  danger?: boolean;
}

const pending = signal<(ConfirmRequest & { done: (ok: boolean) => void }) | null>(null);

export function confirm(request: ConfirmRequest): Promise<boolean> {
  pending.value?.done(false);
  return new Promise((resolve) => {
    pending.value = {
      ...request,
      done: (ok) => {
        pending.value = null;
        resolve(ok);
      },
    };
  });
}

export function ConfirmHost() {
  const request = pending.value;
  if (!request) return null;
  return (
    <Dialog
      title={request.title}
      closeLabel={request.closeLabel}
      onClose={() => request.done(false)}
      actions={
        <>
          <button type="button" class="btn" onClick={() => request.done(false)}>
            {request.cancelLabel}
          </button>
          <button
            type="button"
            class={request.danger ? 'btn btn--destroy' : 'btn btn--primary'}
            onClick={() => request.done(true)}
          >
            {request.confirmLabel}
          </button>
        </>
      }
    >
      <p>{request.body}</p>
    </Dialog>
  );
}
