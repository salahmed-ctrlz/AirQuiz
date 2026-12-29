import type { LeaderboardEntry } from '@shared/api/types/LeaderboardEntry';
import { t } from '../i18n';
import { num } from '../ui/format';

export function Leaderboard({ entries }: { entries: LeaderboardEntry[] }) {
  return (
    <table class="board">
      <caption>
        <h1>{t('live.board')}</h1>
      </caption>
      <thead>
        <tr>
          <th scope="col">{t('live.rank')}</th>
          <th scope="col">{t('live.name')}</th>
          <th scope="col" class="board__score">
            {t('live.score')}
          </th>
        </tr>
      </thead>
      <tbody>
        {entries.map((entry) => (
          <tr key={`${entry.rank}-${entry.name}`} class={entry.you ? 'board__you' : undefined}>
            <td class="figures">{entry.rank}</td>
            <td>
              <span dir="auto">{entry.name}</span>
              {entry.you && <span> ({t('live.you')})</span>}
            </td>
            <td class="board__score">
              <span class="figures">{num(entry.score)}</span>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
