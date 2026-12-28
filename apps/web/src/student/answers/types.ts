import type { Answer } from '@shared/api/types/Answer';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';

export type Kind<T extends PaperQuestion['type']> = Extract<PaperQuestion, { type: T }>;

export interface AnswerProps<T extends PaperQuestion['type']> {
  question: Kind<T>;
  answer: Answer | undefined;
  disabled?: boolean;
  /** `typed` marks keystrokes, which are sent after a pause. */
  onChange(answer: Answer | null, typed?: boolean): void;
}
