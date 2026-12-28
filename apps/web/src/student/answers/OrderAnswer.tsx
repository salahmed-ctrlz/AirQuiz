import type { Choice } from '@shared/api/types/Choice';
import type { TargetedPointerEvent } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../i18n';
import { DownIcon, GripIcon, UpIcon } from '../ui/icons';
import { choiceName, OptionContent, OptionZoom } from './OptionContent';
import type { AnswerProps } from './types';

function moved(ids: string[], from: number, to: number): string[] {
  const next = ids.slice();
  next.splice(to, 0, ...next.splice(from, 1));
  return next;
}

/** Ordering by arrow buttons, or by dragging the handle. */
export function OrderAnswer({ question, answer, disabled, onChange }: AnswerProps<'ordering'>) {
  const stored = answer?.type === 'order' ? answer.ids : question.items.map((item) => item.id);
  const [dragged, setDragged] = useState<string[] | null>(null);
  const [said, setSaid] = useState('');
  const list = useRef<HTMLOListElement>(null);
  const refocus = useRef<string | null>(null);
  const stopDrag = useRef<() => void>(() => {});

  const ids = dragged ?? stored;
  const items = ids.flatMap((id) => question.items.find((item) => item.id === id) ?? []);
  const name = (item: Choice) => choiceName(item, String(question.items.indexOf(item) + 1));

  useEffect(() => () => stopDrag.current(), []);

  // Moving a row can drop focus; give it back to the button that was used.
  useEffect(() => {
    if (!refocus.current) return;
    list.current?.querySelector<HTMLElement>(`[data-move="${refocus.current}"]`)?.focus();
    refocus.current = null;
  });

  function step(item: Choice, by: -1 | 1) {
    const from = ids.indexOf(item.id);
    const to = from + by;
    if (to < 0 || to >= ids.length) return;
    refocus.current = `${by}:${item.id}`;
    setSaid(t('answer.moved', { item: name(item), n: to + 1 }));
    onChange({ type: 'order', ids: moved(ids, from, to) });
  }

  function drag(id: string, down: TargetedPointerEvent<HTMLElement>) {
    if (disabled || down.button > 0) return;
    down.preventDefault();
    let order = ids;
    const move = (e: PointerEvent) => {
      const rows = Array.from(list.current?.children ?? []);
      const from = order.indexOf(id);
      const to = rows.findIndex((row) => {
        const box = row.getBoundingClientRect();
        return e.clientY >= box.top && e.clientY <= box.bottom;
      });
      if (to < 0 || to === from) return;
      order = moved(order, from, to);
      setDragged(order);
    };
    const end = (e?: PointerEvent) => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', end);
      window.removeEventListener('pointercancel', end);
      setDragged(null);
      if (e?.type === 'pointerup' && order !== ids) onChange({ type: 'order', ids: order });
    };
    stopDrag.current = () => end();
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', end);
    window.addEventListener('pointercancel', end);
    setDragged(order);
  }

  return (
    <fieldset class="answer" disabled={disabled}>
      <legend class="hint">{t('answer.order')}</legend>
      <ol class={dragged ? 'order order--dragging' : 'order'} ref={list}>
        {items.map((item, i) => (
          <li key={item.id} class="order__row">
            <span
              class="order__grip"
              title={t('answer.drag', { item: name(item) })}
              onPointerDown={(e) => drag(item.id, e)}
            >
              <GripIcon />
            </span>
            <span class="order__position figures">{i + 1}</span>
            <span class="order__item">
              <OptionContent choice={item} />
              <OptionZoom choice={item} />
            </span>
            {([-1, 1] as const).map((by) => (
              <button
                key={by}
                type="button"
                class="order__move"
                data-move={`${by}:${item.id}`}
                aria-disabled={i + by < 0 || i + by >= items.length}
                aria-label={t(by < 0 ? 'answer.up' : 'answer.down', { item: name(item) })}
                onClick={() => step(item, by)}
              >
                {by < 0 ? <UpIcon /> : <DownIcon />}
              </button>
            ))}
          </li>
        ))}
      </ol>
      {!answer && !disabled && (
        <button type="button" class="btn" onClick={() => onChange({ type: 'order', ids })}>
          {t('answer.keepOrder')}
        </button>
      )}
      <p class="sr-only" aria-live="polite">
        {said}
      </p>
    </fieldset>
  );
}
