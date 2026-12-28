import type { RejoinRequest } from '@shared/api/types/RejoinRequest';
import type { Session } from '@shared/api/types/Session';
import type { SessionDetail } from '@shared/api/types/SessionDetail';
import type { SheetRow } from '@shared/api/types/SheetRow';

export interface Delta {
  session: Session;
  rows: SheetRow[];
  removed: string[];
  rejoin_requests: RejoinRequest[];
}

/**
 * Merges what changed into the sheet. Rows that did not change keep their
 * identity, which is what lets the screen redraw only the ones that did.
 */
export function applyDelta(detail: SessionDetail, delta: Delta): SessionDetail {
  let rows = detail.rows;
  if (delta.rows.length || delta.removed.length) {
    const changed = new Map(delta.rows.map((row) => [row.id, row]));
    const removed = new Set(delta.removed);
    rows = [];
    for (const row of detail.rows) {
      if (removed.has(row.id)) continue;
      rows.push(changed.get(row.id) ?? row);
      changed.delete(row.id);
    }
    // Whatever is left joined since the last message.
    for (const row of changed.values()) if (!removed.has(row.id)) rows.push(row);
  }
  return { ...detail, session: delta.session, rows, rejoin_requests: delta.rejoin_requests };
}

export type SortKey = 'joined' | 'name' | 'progress' | 'score';
export type Filter = 'all' | 'working' | 'submitted' | 'offline' | 'away';

const share = (part: number, whole: number) => (whole > 0 ? part / whole : 0);

export function sortRows(rows: SheetRow[], key: SortKey, language: string): SheetRow[] {
  const names = new Intl.Collator(language, { numeric: true, sensitivity: 'base' });
  const byName = (a: SheetRow, b: SheetRow) => names.compare(a.name, b.name);
  const compare: Record<SortKey, (a: SheetRow, b: SheetRow) => number> = {
    joined: (a, b) => a.joined_at - b.joined_at,
    name: byName,
    // Least done first: those are the people a teacher walks over to.
    progress: (a, b) => share(a.answered, a.assigned) - share(b.answered, b.assigned),
    score: (a, b) => share(b.points, b.max_points) - share(a.points, a.max_points),
  };
  return [...rows].sort((a, b) => compare[key](a, b) || byName(a, b));
}

const fold = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLowerCase();

export function filterRows(rows: SheetRow[], query: string, filter: Filter): SheetRow[] {
  const needle = fold(query.trim());
  const keep: Record<Filter, (row: SheetRow) => boolean> = {
    all: () => true,
    working: (row) => row.status === 'working' || row.status === 'waiting',
    submitted: (row) => row.status === 'submitted',
    offline: (row) => !row.online && row.status !== 'submitted',
    away: (row) => row.focus_losses > 0,
  };
  return rows.filter(
    (row) =>
      row.status !== 'removed' &&
      keep[filter](row) &&
      (!needle || [row.name, ...Object.values(row.fields)].some((v) => fold(v).includes(needle))),
  );
}

/** Which rows of a fixed-height list need to exist in the page. */
export function visibleRange(
  scrollTop: number,
  viewport: number,
  rowHeight: number,
  count: number,
  overscan = 6,
) {
  const first = Math.max(0, Math.floor(scrollTop / rowHeight) - overscan);
  const last = Math.min(count, Math.ceil((scrollTop + viewport) / rowHeight) + overscan);
  return { first: Math.min(first, last), last };
}
