import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { IconClose } from './icons';

interface Props {
  title: string;
  closeLabel: string;
  onClose: () => void;
  /** `sheet` docks to the side on wide screens and fills the screen on phones. */
  variant?: 'dialog' | 'sheet';
  wide?: boolean;
  children: ComponentChildren;
  actions?: ComponentChildren;
}

/** A native modal dialog, so focus trapping and Escape come from the browser. */
export function Dialog(props: Props) {
  const { title, closeLabel, onClose, variant = 'dialog', wide, children, actions } = props;
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    const opener = document.activeElement as HTMLElement | null;
    if (!dialog.open) dialog.showModal();
    return () => {
      if (dialog.open) dialog.close();
      opener?.focus?.();
    };
  }, []);

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: Escape already closes a native dialog.
    <dialog
      ref={ref}
      class={`dialog dialog--${variant}${wide ? ' dialog--wide' : ''}`}
      aria-label={title}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        // Only the backdrop reports the dialog element itself as the target.
        if (event.target === ref.current) onClose();
      }}
    >
      <div class="dialog__frame">
        <header class="dialog__head">
          <h2>{title}</h2>
          <button type="button" class="btn btn--quiet btn--icon" onClick={onClose}>
            <IconClose />
            <span class="sr-only">{closeLabel}</span>
          </button>
        </header>
        <div class="dialog__body">{children}</div>
        {actions && <footer class="dialog__actions">{actions}</footer>}
      </div>
    </dialog>
  );
}
