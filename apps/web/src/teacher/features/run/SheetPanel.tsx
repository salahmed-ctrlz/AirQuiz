import type { SheetRow } from '@shared/api/types/SheetRow';
import { useCallback, useState } from 'preact/hooks';
import { locale } from '@shared/i18n';
import { t } from '../../i18n';
import { ParticipantPanel } from './ParticipantPanel';
import { Sheet } from './Sheet';
import { type Filter, filterRows, type SortKey, sortRows } from './sheetModel';
import type { SessionDetail } from '@shared/api/types/SessionDetail';

const SORTS: SortKey[] = ['joined', 'name', 'progress', 'score'];
const FILTERS: Filter[] = ['all', 'working', 'submitted', 'offline', 'away'];

/** The answer sheet with its tools: find, sort, filter, reveal and the person panel. */
export function SheetPanel({ detail }: { detail: SessionDetail }) {
  const [sort, setSort] = useState<SortKey>('joined');
  const [filter, setFilter] = useState<Filter>('all');
  const [query, setQuery] = useState('');
  const [reveal, setReveal] = useState(false);
  const [openId, setOpenId] = useState<string | null>(null);
  const open = useCallback((id: string) => setOpenId(id), []);

  const rows: SheetRow[] = sortRows(filterRows(detail.rows, query, filter), sort, locale.value);
  // Sorting by score while marks are hidden would give the marks away.
  const sorts = reveal ? SORTS : SORTS.filter((s) => s !== 'score');
  const columns = detail.rows.reduce((most, row) => Math.max(most, row.cells.length), 0);
  const person = detail.rows.find((row) => row.id === openId);

  return (
    <section class="sheet-panel">
      <div class="toolbar">
        <input
          type="search"
          class="input toolbar__find"
          placeholder={t('run.find')}
          aria-label={t('run.find')}
          value={query}
          onInput={(e) => setQuery(e.currentTarget.value)}
        />
        <label>
          <span>{t('run.sort')}</span>
          <select
            class="input"
            value={sort}
            onChange={(e) => setSort(e.currentTarget.value as SortKey)}
          >
            {sorts.map((key) => (
              <option key={key} value={key}>
                {t(`run.sort.${key}`)}
              </option>
            ))}
          </select>
        </label>
        <label>
          <span>{t('run.filter')}</span>
          <select
            class="input"
            value={filter}
            onChange={(e) => setFilter(e.currentTarget.value as Filter)}
          >
            {FILTERS.map((key) => (
              <option key={key} value={key}>
                {t(`run.filter.${key}`)}
              </option>
            ))}
          </select>
        </label>
        <label class="check" title={t('run.revealHint')}>
          <input
            type="checkbox"
            checked={reveal}
            onChange={(e) => {
              setReveal(e.currentTarget.checked);
              if (!e.currentTarget.checked && sort === 'score') setSort('joined');
            }}
          />
          {t('run.reveal')}
        </label>
      </div>
      <Sheet rows={rows} columns={columns} reveal={reveal} scores={reveal} onOpen={open} />
      {rows.length === 0 && detail.rows.length > 0 && <p class="muted">{t('run.nobody')}</p>}
      {person && (
        <ParticipantPanel
          detail={detail}
          row={person}
          reveal={reveal}
          onClose={() => setOpenId(null)}
        />
      )}
    </section>
  );
}
