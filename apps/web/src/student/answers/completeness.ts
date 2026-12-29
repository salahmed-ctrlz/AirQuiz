import type { Answer } from '@shared/api/types/Answer';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';

export type Completeness = 'blank' | 'partial' | 'answered';

export function completeness(question: PaperQuestion, answer: Answer | undefined): Completeness {
  if (!answer) return 'blank';
  if (question.type !== 'matching' || answer.type !== 'pairs') return 'answered';
  if (answer.pairs.length === 0) return 'blank';
  const needed = Math.min(question.left.length, question.right.length);
  return answer.pairs.length < needed ? 'partial' : 'answered';
}
