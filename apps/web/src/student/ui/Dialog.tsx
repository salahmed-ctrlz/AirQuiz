import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import './dialog.css';

interface Props {
  title: string;
  children: ComponentChildren;
  actions: ComponentChildren;
  /** Escape and a tap outside; omit when an answer is required. */
  onClose?(): void;
}

const FOCUSABLE = 'button:not(:disabled), [href], input, select, textarea';

// Built here because Safari 14 has no <dialog>.
export function Dialog({ title, children, actions, onClose }: Props) {
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    box.current?.focus();
    return () => before?.focus();
  }, []);

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Escape') onClose?.();
    if (event.key !== 'Tab' || !box.current) return;
    const stops = Array.from(box.current.querySelectorAll<HTMLElement>(FOCUSABLE));
    const edge = event.shiftKey ? stops[0] : stops[stops.length - 1];
    if (document.activeElement === edge || document.activeElement === box.current) {
      event.preventDefault();
      (event.shiftKey ? stops[stops.length - 1] : stops[0])?.focus();
    }
  }

  return (
    <div class="scrim">
      <div class="scrim__close" aria-hidden="true" onClick={onClose} />
      <div
        ref={box}
        class="dialog"
        role="dialog"
        aria-modal="true"
        aria-label={title}
        tabIndex={-1}
        onKeyDown={onKeyDown}
      >
        <h2>{title}</h2>
        <div class="dialog__body">{children}</div>
        <div class="dialog__actions">{actions}</div>
      </div>
    </div>
  );
}
