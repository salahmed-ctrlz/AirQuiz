import type { Answer } from '@shared/api/types/Answer';
import type { Choice } from '@shared/api/types/Choice';
import type { Question } from '@shared/api/types/Question';
import { formatNumber } from '../../app/format';
import { t } from '../../i18n';

function choicesOf(question: Question): Choice[] {
  switch (question.type) {
    case 'single_choice':
    case 'multiple_choice':
    case 'poll':
      return question.options;
    case 'ordering':
      return question.items;
    case 'matching':
      return question.pairs.flatMap((p) => [p.left, p.right]);
    default:
      return [];
  }
}

/** An option with only a picture is named by its description. */
const nameOf = (choice: Choice | undefined) => choice?.text || choice?.image?.alt || '?';

/** A stored answer in words. */
export function answerText(question: Question, answer: Answer): string {
  const byId = new Map(choicesOf(question).map((c) => [c.id, c]));
  const name = (id: string) => nameOf(byId.get(id));
  switch (answer.type) {
    case 'choice':
      return name(answer.id);
    case 'choices':
      return answer.ids.map(name).join(', ');
    case 'bool':
      return answer.value ? t('editor.true') : t('editor.false');
    case 'text':
      return answer.value;
    case 'number': {
      const unit = question.type === 'numeric' ? question.unit : '';
      return `${formatNumber(answer.value, 6)} ${unit}`.trim();
    }
    case 'order':
      return answer.ids.map((id, i) => `${i + 1}. ${name(id)}`).join('  ');
    case 'pairs':
      return answer.pairs.map(([l, r]) => `${name(l)} = ${name(r)}`).join(', ');
  }
}

/** The correct answer in words, or `null` where there is none to show. */
export function solutionText(question: Question): string | null {
  switch (question.type) {
    case 'single_choice':
      return answerText(question, { type: 'choice', id: question.correct });
    case 'multiple_choice':
      return answerText(question, { type: 'choices', ids: question.correct });
    case 'true_false':
      return answerText(question, { type: 'bool', value: question.correct });
    case 'short_answer':
      return question.accepted.join(', ');
    case 'numeric': {
      const value = answerText(question, { type: 'number', value: question.value });
      return question.tolerance ? `${value} ± ${formatNumber(question.tolerance, 6)}` : value;
    }
    case 'ordering':
      return answerText(question, { type: 'order', ids: question.items.map((c) => c.id) });
    case 'matching':
      return answerText(question, {
        type: 'pairs',
        pairs: question.pairs.map((p) => [p.left.id, p.right.id]),
      });
    default:
      return null;
  }
}
