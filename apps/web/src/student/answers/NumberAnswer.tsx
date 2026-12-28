import { parseNumber } from '@shared/lib/text';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import type { AnswerProps } from './types';

export function NumberAnswer({ question, answer, disabled, onChange }: AnswerProps<'numeric'>) {
  const [draft, setDraft] = useState(answer?.type === 'number' ? String(answer.value) : '');
  const [touched, setTouched] = useState(false);
  const id = `answer-${question.id}`;
  const invalid = draft.trim() !== '' && parseNumber(draft) === null;
  const showError = invalid && touched;

  function type(value: string) {
    setDraft(value);
    const number = parseNumber(value);
    // Half-typed input clears the answer, so a stale number is never submitted.
    onChange(number === null ? null : { type: 'number', value: number }, true);
  }

  return (
    <div class="answer field">
      <label for={id}>{t('answer.number')}</label>
      <div class="number">
        <input
          id={id}
          class="input figures"
          type="text"
          inputMode="decimal"
          autocomplete="off"
          enterkeyhint="done"
          disabled={disabled}
          value={draft}
          aria-invalid={showError}
          aria-describedby={showError ? `${id}-error` : undefined}
          onInput={(e) => type(e.currentTarget.value)}
          onBlur={() => setTouched(true)}
        />
        {question.unit && (
          <span class="number__unit">
            <span dir="auto">{question.unit}</span>
          </span>
        )}
      </div>
      {showError && (
        <span class="error" id={`${id}-error`}>
          {t('answer.notNumber')}
        </span>
      )}
    </div>
  );
}
