import type { SessionDetail } from '@shared/api/types/SessionDetail';
import type { SheetRow } from '@shared/api/types/SheetRow';
import { describe, expect, it } from 'vitest';
import { applyDelta, filterRows, sortRows, visibleRange } from './sheetModel';

const row = (id: string, change: Partial<SheetRow> = {}): SheetRow => ({
  id,
  name: id,
  fields: {},
  cells: [],
  status: 'working',
  online: true,
  assigned: 10,
  answered: 0,
  points: 0,
  max_points: 10,
  pending: 0,
  extra_minutes: 0,
  focus_losses: 0,
  away_ms: 0,
  joined_at: 0,
  submitted_at: null,
  ...change,
});

describe('applyDelta', () => {
  it('replaces changed rows, keeps the others identical and appends newcomers', () => {
    const a = row('a');
    const b = row('b');
    const detail = { rows: [a, b], rejoin_requests: [] } as unknown as SessionDetail;
    const changed = row('b', { answered: 3 });
    const next = applyDelta(detail, {
      session: detail.session,
      rows: [changed, row('c')],
      removed: [],
      rejoin_requests: [],
    });
    expect(next.rows[0]).toBe(a);
    expect(next.rows.map((r) => r.id)).toEqual(['a', 'b', 'c']);
    expect(next.rows[1]).toBe(changed);
  });

  it('drops removed rows', () => {
    const detail = { rows: [row('a'), row('b')] } as unknown as SessionDetail;
    const next = applyDelta(detail, {
      session: detail.session,
      rows: [],
      removed: ['a'],
      rejoin_requests: [],
    });
    expect(next.rows.map((r) => r.id)).toEqual(['b']);
  });
});

describe('the answer sheet order', () => {
  const rows = [
    row('Zoé', { answered: 9, joined_at: 1 }),
    row('adam', { answered: 2, joined_at: 2, online: false }),
    row('gone', { status: 'removed' }),
  ];

  it('sorts by name in the reader language and by least progress', () => {
    expect(sortRows(rows.slice(0, 2), 'name', 'fr').map((r) => r.id)).toEqual(['adam', 'Zoé']);
    expect(sortRows(rows.slice(0, 2), 'progress', 'en')[0]?.id).toBe('adam');
  });

  it('filters without minding accents and never shows removed people', () => {
    expect(filterRows(rows, 'zoe', 'all').map((r) => r.id)).toEqual(['Zoé']);
    expect(filterRows(rows, '', 'offline').map((r) => r.id)).toEqual(['adam']);
    expect(filterRows(rows, '', 'all')).toHaveLength(2);
  });

  it('asks only for the rows near the screen', () => {
    expect(visibleRange(0, 400, 40, 300)).toEqual({ first: 0, last: 16 });
    expect(visibleRange(4000, 400, 40, 300)).toEqual({ first: 94, last: 116 });
    expect(visibleRange(99999, 400, 40, 10)).toEqual({ first: 10, last: 10 });
  });
});
