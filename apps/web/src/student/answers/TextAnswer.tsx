import { charCount } from '@shared/lib/text';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import type { AnswerProps } from './types';

const SHORT_MAX = 500;

/** Short answers on one line, open answers in a box with a character count. */
export function TextAnswer({
  question,
  answer,
  disabled,
  onChange,
}: AnswerProps<'short_answer' | 'open_text'>) {
  const open = question.type === 'open_text';
  const max = question.type === 'open_text' ? question.max_chars : SHORT_MAX;
  const stored = answer?.type === 'text' ? answer.value : '';
  const [draft, setDraft] = useState(stored);
  const id = `answer-${question.id}`;

  function type(element: HTMLInputElement | HTMLTextAreaElement) {
    let value = element.value;
    // `maxlength` counts UTF-16 units, which would cheat emoji and rare scripts.
    if (charCount(value) > max) {
      value = Array.from(value).slice(0, max).join('');
      element.value = value;
    }
    setDraft(value);
    onChange(value.trim() ? { type: 'text', value } : null, true);
  }

  const shared = {
    id,
    class: 'input',
    dir: 'auto' as const,
    disabled,
    value: draft,
    autocomplete: 'off',
    'aria-describedby': open ? `${id}-left` : undefined,
  };

  return (
    <div class="answer field">
      <label for={id}>{t('answer.yourAnswer')}</label>
      {open ? (
        <textarea {...shared} rows={6} onInput={(e) => type(e.currentTarget)} />
      ) : (
        <input {...shared} type="text" enterkeyhint="done" onInput={(e) => type(e.currentTarget)} />
      )}
      {open && (
        <span class="hint" id={`${id}-left`}>
          {t('answer.left', { count: max - charCount(draft) })}
        </span>
      )}
    </div>
  );
}
