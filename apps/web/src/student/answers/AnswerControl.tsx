import type { Answer } from '@shared/api/types/Answer';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { ChoiceAnswer } from './ChoiceAnswer';
import { MatchAnswer } from './MatchAnswer';
import { NumberAnswer } from './NumberAnswer';
import { OrderAnswer } from './OrderAnswer';
import { TextAnswer } from './TextAnswer';
import './answers.css';

interface Props {
  question: PaperQuestion;
  answer: Answer | undefined;
  disabled?: boolean;
  onChange(answer: Answer | null, typed?: boolean): void;
}

/** The right control for the question's kind. Key it by question id. */
export function AnswerControl({ question, ...rest }: Props) {
  switch (question.type) {
    case 'single_choice':
    case 'multiple_choice':
    case 'true_false':
    case 'poll':
      return <ChoiceAnswer question={question} {...rest} />;
    case 'short_answer':
    case 'open_text':
      return <TextAnswer question={question} {...rest} />;
    case 'numeric':
      return <NumberAnswer question={question} {...rest} />;
    case 'ordering':
      return <OrderAnswer question={question} {...rest} />;
    case 'matching':
      return <MatchAnswer question={question} {...rest} />;
  }
}
