import type { SessionReport } from '@shared/api/types/SessionReport';
import { formatPercent } from '../../app/format';
import { t } from '../../i18n';

export function Histogram({ bins }: { bins: number[] }) {
  const most = Math.max(1, ...bins);
  return (
    <figure class="histogram">
      <figcaption>{t('report.histogram')}</figcaption>
      <ol>
        {bins.map((count, i) => {
          const from = i * 10;
          const to = i === bins.length - 1 ? 100 : from + 9;
          return (
            <li key={from}>
              <span class="sr-only">{t('report.bin', { from, to, count })}</span>
              <span class="histogram__count figures" aria-hidden="true">
                {count || ''}
              </span>
              <span
                class="histogram__bar"
                style={{ blockSize: `${(count / most) * 100}%` }}
                aria-hidden="true"
              />
              <span class="histogram__label figures" aria-hidden="true">
                {from}
              </span>
            </li>
          );
        })}
      </ol>
      <p class="muted hint-small">{t('report.scores')}</p>
    </figure>
  );
}

export function Summary({ report }: { report: SessionReport }) {
  const { summary, session } = report;
  const rows: [string, string][] = [
    [t('report.participants'), String(summary.participants)],
    [t('report.submitted'), String(summary.submitted)],
    [t('report.mean'), formatPercent(summary.mean_percent)],
    [t('report.median'), formatPercent(summary.median_percent)],
    [t('report.min'), formatPercent(summary.min_percent)],
    [t('report.max'), formatPercent(summary.max_percent)],
    [t('report.spread'), formatPercent(summary.std_dev)],
  ];
  if (summary.passed !== null && session.settings.pass_percent !== null) {
    rows.push([
      t('report.passed', { mark: session.settings.pass_percent }),
      String(summary.passed),
    ]);
  }
  if (summary.pending > 0) rows.push([t('report.pending'), String(summary.pending)]);
  return (
    <div class="summary">
      <div>
        <table class="table summary__table">
          <tbody>
            {rows.map(([label, value]) => (
              <tr key={label}>
                <th scope="row">{label}</th>
                <td class="num">{value}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {summary.pending > 0 && <p class="muted hint-small">{t('report.pendingNote')}</p>}
      </div>
      <Histogram bins={summary.histogram} />
    </div>
  );
}
