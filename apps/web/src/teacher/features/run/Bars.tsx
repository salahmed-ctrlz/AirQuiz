import type { AnswerCount } from '@shared/api/types/AnswerCount';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { Bubble } from '@shared/ui/Bubble';
import { QuestionText } from '@shared/ui/QuestionText';
import { t } from '../../i18n';
import { letterFor } from '../editor/OptionRows';
import { answerLabel } from './answerLabel';

export interface Bar {
  key: string;
  label: string;
  count: number | null;
  correct: boolean | null;
}

/** The options of a live question, with counts once the answer is revealed. */
export function barsFor(question: PaperQuestion, distribution: AnswerCount[] | null): Bar[] {
  const counts = new Map(distribution?.map((d) => [d.key, d]));
  const bar = (key: string, label: string): Bar => {
    const found = counts.get(key);
    return {
      key,
      label,
      count: distribution ? (found?.count ?? 0) : null,
      correct: distribution ? (found?.correct ?? false) : null,
    };
  };
  switch (question.type) {
    case 'single_choice':
    case 'multiple_choice':
    case 'poll':
      return question.options.map((o) => bar(o.id, o.text || o.image?.alt || ''));
    case 'true_false':
      return [bar('true', t('editor.true')), bar('false', t('editor.false'))];
    default:
      // Typed answers have no fixed options: list what people wrote, once revealed.
      return (distribution ?? []).map((d) => ({
        ...d,
        label: answerLabel(question.type, d.key, d.label),
      }));
  }
}

export function Bars({ bars }: { bars: Bar[] }) {
  const most = Math.max(1, ...bars.map((b) => b.count ?? 0));
  return (
    <ul class="bars">
      {bars.map((bar, i) => (
        <li key={bar.key} data-correct={bar.correct === true}>
          <Bubble state={bar.correct ? 'correct' : 'empty'}>{letterFor(i)}</Bubble>
          <div>
            <span class="bars__label">
              <QuestionText text={bar.label} phrasing />
              {bar.correct && bar.key !== 'correct' && (
                <strong class="bars__right">{t('projector.correct')}</strong>
              )}
            </span>
            {bar.count !== null && (
              <span class="bars__track">
                <span class="bars__fill" style={{ inlineSize: `${(bar.count / most) * 100}%` }} />
              </span>
            )}
          </div>
          {bar.count !== null && <span class="bars__count figures">{bar.count}</span>}
        </li>
      ))}
    </ul>
  );
}
