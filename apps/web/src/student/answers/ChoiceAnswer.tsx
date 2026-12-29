import type { Answer } from '@shared/api/types/Answer';
import type { Choice } from '@shared/api/types/Choice';
import { letterFor } from '@shared/lib/letters';
import { Bubble } from '@shared/ui/Bubble';
import { t } from '../i18n';
import { OptionContent, OptionZoom } from './OptionContent';
import type { AnswerProps } from './types';

type Props = AnswerProps<'single_choice' | 'multiple_choice' | 'true_false' | 'poll'>;

const chosenIds = (answer: Answer | undefined): string[] => {
  if (answer?.type === 'choice') return [answer.id];
  if (answer?.type === 'choices') return answer.ids;
  if (answer?.type === 'bool') return [String(answer.value)];
  return [];
};

/** Single and multiple choice, true or false, and polls: rows with a lettered circle. */
export function ChoiceAnswer({ question, answer, disabled, onChange }: Props) {
  const multiple =
    question.type === 'multiple_choice' || (question.type === 'poll' && question.multiple);
  const options: Choice[] =
    question.type === 'true_false'
      ? [
          { id: 'true', text: t('answer.true'), image: null },
          { id: 'false', text: t('answer.false'), image: null },
        ]
      : question.options;
  const chosen = chosenIds(answer);
  const hint = t(multiple ? 'answer.chooseMany' : 'answer.chooseOne');

  function choose(id: string, checked: boolean) {
    if (question.type === 'true_false') onChange({ type: 'bool', value: id === 'true' });
    else if (!multiple) onChange({ type: 'choice', id });
    else {
      const ids = options.map((o) => o.id).filter((o) => (o === id ? checked : chosen.includes(o)));
      onChange(ids.length ? { type: 'choices', ids } : null);
    }
  }

  return (
    <fieldset class="answer" disabled={disabled}>
      <legend class="hint">{hint}</legend>
      <ul class="options">
        {options.map((option, i) => {
          const on = chosen.includes(option.id);
          return (
            <li key={option.id} class={on ? 'option option--on' : 'option'}>
              <label>
                <input
                  class="option__input"
                  type={multiple ? 'checkbox' : 'radio'}
                  name={question.id}
                  value={option.id}
                  checked={on}
                  onChange={(e) => choose(option.id, e.currentTarget.checked)}
                />
                <span class="option__face">
                  <Bubble state={on ? 'filled' : 'empty'}>{letterFor(i, question.prompt)}</Bubble>
                  <OptionContent choice={option} />
                </span>
              </label>
              <OptionZoom choice={option} />
            </li>
          );
        })}
      </ul>
      {!multiple && chosen.length > 0 && !disabled && (
        <button type="button" class="btn btn--quiet answer__clear" onClick={() => onChange(null)}>
          {t('answer.clear')}
        </button>
      )}
    </fieldset>
  );
}
