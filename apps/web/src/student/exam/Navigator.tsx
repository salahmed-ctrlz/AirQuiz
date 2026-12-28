import { Bubble } from '@shared/ui/Bubble';
import { useEffect, useRef } from 'preact/hooks';
import type { Completeness } from '../answers/completeness';
import { type MessageKey, t } from '../i18n';

export interface Mark {
  id: string;
  status: Completeness;
  flagged: boolean;
}

interface Props {
  marks: Mark[];
  current: number;
  /** Omit when the student may not jump between questions. */
  onGo?(index: number): void;
}

const STATUS: Record<Completeness, MessageKey> = {
  blank: 'sheet.blank',
  partial: 'sheet.partial',
  answered: 'sheet.answered',
};

export function describe(mark: Mark, index: number): string {
  const status = [t(STATUS[mark.status]), mark.flagged ? t('sheet.flagged') : '']
    .filter(Boolean)
    .join(', ');
  return t('sheet.question', { n: index + 1, status });
}

export function SheetCircle({
  mark,
  index,
  current,
}: {
  mark: Mark;
  index: number;
  current: boolean;
}) {
  return (
    <span class="circle" data-flagged={mark.flagged} data-status={mark.status}>
      <Bubble state={mark.status === 'answered' ? 'filled' : 'empty'} current={current}>
        {index + 1}
      </Bubble>
    </span>
  );
}

/** The answer sheet: one numbered circle per question. */
export function Sheet({ marks, current, onGo, strip }: Props & { strip?: boolean }) {
  const list = useRef<HTMLOListElement>(null);

  // Keeps the current question in view on the one-line strip.
  useEffect(() => {
    if (!strip) return;
    const box = list.current;
    const item = box?.children[current] as HTMLElement | undefined;
    if (!box || !item) return;
    const offset = item.getBoundingClientRect().left - box.getBoundingClientRect().left;
    box.scrollLeft += offset - (box.clientWidth - item.clientWidth) / 2;
  }, [strip, current]);

  return (
    <ol class={strip ? 'sheet sheet--strip' : 'sheet'} ref={list}>
      {marks.map((mark, i) => (
        <li key={mark.id}>
          {onGo ? (
            <button
              type="button"
              aria-current={i === current ? 'step' : undefined}
              aria-label={describe(mark, i)}
              onClick={() => onGo(i)}
            >
              <SheetCircle mark={mark} index={i} current={i === current} />
            </button>
          ) : (
            <span class="sheet__still">
              <span class="sr-only">{describe(mark, i)}</span>
              <SheetCircle mark={mark} index={i} current={i === current} />
            </span>
          )}
        </li>
      ))}
    </ol>
  );
}
