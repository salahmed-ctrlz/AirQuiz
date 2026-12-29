import type { QuestionStats } from '@shared/api/types/QuestionStats';
import { QuestionText } from '@shared/ui/QuestionText';
import { t } from '../../i18n';
import { answerLabel } from '../run/answerLabel';
import { difficulty, separation } from './words';

/** Their rows are already named correct or incorrect. */
const OUTCOMES = ['ordering', 'matching'];

function Question({ stats, number }: { stats: QuestionStats; number: number }) {
  const { question, facility } = stats;
  const level = difficulty(facility);
  const most = Math.max(1, ...stats.distribution.map((d) => d.count));
  return (
    <li class="analysis__item">
      <div class="analysis__question">
        <span class="figures">{number}.</span>
        <QuestionText text={question.prompt} />
      </div>
      <div class="analysis__facts">
        {question.type !== 'poll' && (
          <>
            <p class="analysis__level" data-level={level}>
              {t(`facility.${level}`, { p: Math.round((facility ?? 0) * 100) })}
            </p>
            <p class="muted">{t(`discrimination.${separation(stats.discrimination)}`)}</p>
          </>
        )}
        <p class="muted hint-small">
          {t('analysis.answered', { answered: stats.answered, assigned: stats.assigned })}
        </p>
      </div>
      {stats.distribution.length > 0 && (
        <table class="analysis__answers">
          <caption class="sr-only">{t('analysis.answers')}</caption>
          <tbody>
            {stats.distribution.map((answer) => (
              <tr key={answer.key} data-correct={answer.correct}>
                <th scope="row" dir="auto">
                  {answerLabel(question.type, answer.key, answer.label)}
                  {answer.correct && !OUTCOMES.includes(question.type) && (
                    <span class="analysis__right">{t('analysis.correct')}</span>
                  )}
                </th>
                <td class="analysis__bar">
                  <span style={{ inlineSize: `${(answer.count / most) * 100}%` }} />
                </td>
                <td class="num figures">{answer.count}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </li>
  );
}

export function Analysis({ questions }: { questions: QuestionStats[] }) {
  return (
    <ol class="analysis">
      {questions.map((stats, i) => (
        <Question key={stats.question.id} stats={stats} number={i + 1} />
      ))}
    </ol>
  );
}
