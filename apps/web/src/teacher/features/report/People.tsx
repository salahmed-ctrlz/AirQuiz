import type { SessionReport } from '@shared/api/types/SessionReport';
import type { SheetRow } from '@shared/api/types/SheetRow';
import { Dialog } from '@shared/ui/Dialog';
import { QuestionText } from '@shared/ui/QuestionText';
import { locale } from '@shared/i18n';
import { useState } from 'preact/hooks';
import { formatNumber, formatPercent } from '../../app/format';
import { t } from '../../i18n';
import { answerText } from '../run/answerText';
import { sortRows } from '../run/sheetModel';
import '../run/sheet.css';

export const percentOf = (row: SheetRow) =>
  row.max_points > 0 ? (row.points / row.max_points) * 100 : null;

function Detail({ report, row }: { report: SessionReport; row: SheetRow }) {
  const questions = new Map(report.questions.map((q) => [q.question.id, q.question]));
  const answers = new Map(
    report.responses.filter((r) => r.participant_id === row.id).map((r) => [r.question_id, r]),
  );
  return (
    <ol class="person__answers">
      {row.cells.map((cell, i) => {
        const question = questions.get(cell.question_id);
        const response = answers.get(cell.question_id);
        if (!question) return null;
        return (
          <li key={cell.question_id}>
            <i class="mini-dot" data-s={cell.verdict === 'blank' ? 'empty' : cell.verdict} />
            <div>
              <div class="person__prompt">
                {i + 1}. <QuestionText text={question.prompt} phrasing />
              </div>
              <p dir="auto">
                {response ? answerText(question, response.answer) : t('person.blank')}
              </p>
              <p class="muted hint-small">
                {t(`verdict.${cell.verdict}`)}
                {response &&
                  `, ${formatNumber(response.grade.points)}/${formatNumber(response.grade.max_points)}`}
              </p>
              {response?.comment && (
                <p class="hint-small" dir="auto">
                  {response.comment}
                </p>
              )}
            </div>
          </li>
        );
      })}
    </ol>
  );
}

export function People({ report }: { report: SessionReport }) {
  const [openId, setOpenId] = useState<string | null>(null);
  const rows = sortRows(report.rows, 'name', locale.value);
  const fields = report.session.settings.join_fields;
  const pass = report.session.settings.pass_percent;
  const open = rows.find((r) => r.id === openId);
  return (
    <div class="table-scroll">
      <table class="table">
        <thead>
          <tr>
            <th scope="col">{t('people.name')}</th>
            {fields.map((field) => (
              <th key={field.id} scope="col" class="people__field">
                {field.label}
              </th>
            ))}
            <th scope="col" class="num">
              {t('people.score')}
            </th>
            <th scope="col" class="num">
              {t('people.percent')}
            </th>
            {pass !== null && <th scope="col">{t('people.result')}</th>}
            <th scope="col">{t('people.sheet')}</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => {
            const removed = row.status === 'removed';
            const percent = removed ? null : percentOf(row);
            return (
              <tr key={row.id}>
                <td>
                  <button type="button" class="name-button" onClick={() => setOpenId(row.id)}>
                    <span dir="auto">{row.name}</span>
                  </button>
                  {removed && <span class="muted hint-small"> {t('person.status.removed')}</span>}
                </td>
                {fields.map((field) => (
                  <td key={field.id} class="people__field" dir="auto">
                    {row.fields[field.id]}
                  </td>
                ))}
                <td class="num">
                  {formatNumber(row.points)}/{formatNumber(row.max_points)}
                </td>
                <td class="num">{formatPercent(percent)}</td>
                {pass !== null && (
                  <td>
                    {percent !== null && t(percent >= pass ? 'people.pass' : 'people.fail')}
                  </td>
                )}
                <td>
                  <span class="people__sheet">
                    {row.cells.map((cell) => (
                      <i
                        key={cell.question_id}
                        class="mini-dot"
                        data-s={cell.verdict === 'blank' ? 'empty' : cell.verdict}
                        title={t(`verdict.${cell.verdict}`)}
                      />
                    ))}
                  </span>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      {open && (
        <Dialog
          title={t('people.open', { name: open.name })}
          closeLabel={t('common.close')}
          onClose={() => setOpenId(null)}
          variant="sheet"
        >
          <Detail report={report} row={open} />
        </Dialog>
      )}
    </div>
  );
}
