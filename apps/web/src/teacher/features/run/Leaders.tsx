import type { LeaderboardEntry } from '@shared/api/types/LeaderboardEntry';
import { formatNumber } from '../../app/format';
import { t } from '../../i18n';

export function Leaders({ entries }: { entries: LeaderboardEntry[] }) {
  if (entries.length === 0) return <p class="muted">{t('live.noLeaders')}</p>;
  return (
    <table class="leaders">
      <caption>{t('live.leaders')}</caption>
      <tbody>
        {entries.map((entry) => (
          <tr key={`${entry.rank}-${entry.name}`}>
            <td class="figures">{entry.rank}</td>
            <td dir="auto">{entry.name}</td>
            <td class="num">{formatNumber(entry.score, 0)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
