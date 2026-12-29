import type { SheetRow } from '@shared/api/types/SheetRow';
import { memo } from 'preact/compat';
import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../../i18n';
import { dotState } from './Dot';
import { visibleRange } from './sheetModel';
import './sheet.css';

export const ROW_HEIGHT = 40;

export function rowNote(row: SheetRow): string {
  const notes = [];
  if (row.status === 'submitted') notes.push(t('run.row.finished'));
  else if (!row.online) notes.push(t('run.row.offline'));
  if (row.focus_losses > 0) notes.push(t('run.row.left', { count: row.focus_losses }));
  return notes.join(', ');
}

interface RowProps {
  row: SheetRow;
  top: number;
  reveal: boolean;
  scores: boolean;
  onOpen: (id: string) => void;
}

/** Memoised: a delta replaces only the rows that changed. */
const Row = memo(function Row({ row, top, reveal, scores, onOpen }: RowProps) {
  const note = rowNote(row);
  return (
    <div
      role="row"
      class="sheet__row"
      data-offline={!row.online && row.status !== 'submitted'}
      style={{ transform: `translateY(${top}px)` }}
    >
      <div role="rowheader" class="sheet__who">
        <button type="button" class="sheet__name" onClick={() => onOpen(row.id)}>
          <span dir="auto">{row.name}</span>
          {note && <small>{note}</small>}
        </button>
        <span class="sheet__count figures">
          {scores && reveal ? `${row.points}/${row.max_points}` : `${row.answered}/${row.assigned}`}
        </span>
      </div>
      <div
        role="cell"
        class="sheet__dots"
        aria-label={t('run.row.progress', { answered: row.answered, assigned: row.assigned })}
        onClick={() => onOpen(row.id)}
      >
        {row.cells.map((cell) => (
          <i key={cell.question_id} data-s={dotState(cell.verdict, reveal)} />
        ))}
      </div>
    </div>
  );
});

interface Props {
  rows: SheetRow[];
  columns: number;
  reveal: boolean;
  scores: boolean;
  onOpen: (id: string) => void;
}

/**
 * The class's answer sheet. Only the rows in view exist in the page, which a real
 * <table> cannot do, hence the ARIA table. Clicking the dots is a shortcut for the
 * name button.
 */
export function Sheet({ rows, columns, reveal, scores, onOpen }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const [view, setView] = useState({ top: 0, height: 600 });

  useEffect(() => {
    const element = box.current;
    if (!element) return;
    let frame = 0;
    const measure = () => {
      frame = 0;
      setView({ top: element.scrollTop, height: element.clientHeight || 600 });
    };
    const schedule = () => {
      frame ||= requestAnimationFrame(measure);
    };
    measure();
    element.addEventListener('scroll', schedule, { passive: true });
    const observer = new ResizeObserver(schedule);
    observer.observe(element);
    return () => {
      cancelAnimationFrame(frame);
      element.removeEventListener('scroll', schedule);
      observer.disconnect();
    };
  }, []);

  const { first, last } = visibleRange(view.top, view.height, ROW_HEIGHT, rows.length);

  return (
    <div
      ref={box}
      class="sheet"
      role="table"
      aria-label={t('run.sheet')}
      aria-rowcount={rows.length + 1}
      tabIndex={0}
      style={{ '--columns': columns, '--row': `${ROW_HEIGHT}px` }}
    >
      <div role="row" class="sheet__head">
        <div role="columnheader" class="sheet__who">
          <span>{t('run.name')}</span>
          <span>{scores && reveal ? t('run.score') : t('run.done')}</span>
        </div>
        <div role="columnheader" class="sheet__dots sheet__numbers">
          {Array.from({ length: columns }, (_, i) => (
            <span key={i}>{i + 1}</span>
          ))}
        </div>
      </div>
      <div role="rowgroup" class="sheet__body" style={{ height: `${rows.length * ROW_HEIGHT}px` }}>
        {rows.slice(first, last).map((row, i) => (
          <Row
            key={row.id}
            row={row}
            top={(first + i) * ROW_HEIGHT}
            reveal={reveal}
            scores={scores}
            onOpen={onOpen}
          />
        ))}
      </div>
    </div>
  );
}
