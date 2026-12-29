import type { Answer } from '@shared/api/types/Answer';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { Picture } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { AnswerControl } from '../answers/AnswerControl';
import { t } from '../i18n';
import './question.css';

interface Props {
  question: PaperQuestion;
  answer: Answer | undefined;
  disabled?: boolean;
  onChange(answer: Answer | null, typed?: boolean): void;
}

/** The question as asked: prompt and picture. */
export function Prompt({ question }: { question: PaperQuestion }) {
  return (
    <>
      {/* biome-ignore lint/a11y/useSemanticElements: the prompt holds blocks, which h1 may not */}
      <div class="prompt" role="heading" aria-level={1} tabIndex={-1}>
        <QuestionText text={question.prompt} />
      </div>
      {question.image && (
        <Picture
          key={question.image.id}
          image={question.image}
          retryLabel={t('picture.retry')}
          zoom={{ open: t('picture.open'), close: t('picture.close') }}
        />
      )}
    </>
  );
}

/** The prompt, its picture and the control that answers it. */
export function Question({ question, answer, disabled, onChange }: Props) {
  return (
    <div class="question">
      <Prompt question={question} />
      <AnswerControl
        key={question.id}
        question={question}
        answer={answer}
        disabled={disabled}
        onChange={onChange}
      />
    </div>
  );
}
