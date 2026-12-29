import { letterFor } from '@shared/lib/letters';
import { Bubble } from '@shared/ui/Bubble';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import { useMedia } from '../ui/useMedia';
import { MatchColumns } from './MatchColumns';
import { choiceName, OptionContent, OptionZoom } from './OptionContent';
import { type Pairs, pair } from './pairs';
import type { AnswerProps, Kind } from './types';

export interface MatchViewProps {
  question: Kind<'matching'>;
  pairs: Pairs;
  onPair(left: string, right: string | null): void;
}

/** A drop-down under each item on a phone, two columns to tap on a wide screen. */
export function MatchAnswer({ question, answer, disabled, onChange }: AnswerProps<'matching'>) {
  const wide = useMedia('(min-width: 700px)');
  const pairs: Pairs = answer?.type === 'pairs' ? answer.pairs : [];

  function onPair(left: string, right: string | null) {
    const next = pair(pairs, left, right);
    onChange(next.length ? { type: 'pairs', pairs: next } : null);
  }

  const View = wide ? MatchColumns : MatchSelects;
  return (
    <fieldset class="answer" disabled={disabled}>
      <legend class="hint">{t(wide ? 'answer.matchTap' : 'answer.match')}</legend>
      <View question={question} pairs={pairs} onPair={onPair} />
    </fieldset>
  );
}

function MatchSelects({ question, pairs, onPair }: MatchViewProps) {
  // A drop-down cannot show pictures, so they are listed above with letters.
  const pictured = question.right.some((r) => r.image);
  const [said, setSaid] = useState('');
  const optionName = (id: string) => {
    const i = question.right.findIndex((r) => r.id === id);
    const text = question.right[i] ? choiceName(question.right[i], '') : '';
    return pictured ? `${letterFor(i, question.prompt)}. \u2068${text}\u2069` : text;
  };

  return (
    <>
      {pictured && (
        <div class="match__key">
          <h3>{t('answer.choices')}</h3>
          <ul>
            {question.right.map((right, i) => (
              <li key={right.id}>
                <Bubble>{letterFor(i, question.prompt)}</Bubble>
                <span>
                  <OptionContent choice={right} />
                  <OptionZoom choice={right} />
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <ul class="match">
        {question.left.map((left, i) => {
          const id = `match-${left.id}`;
          const chosen = pairs.find(([l]) => l === left.id)?.[1] ?? '';
          return (
            <li key={left.id} class="match__row">
              <label for={id}>
                <OptionContent choice={left} />
                <span class="sr-only">
                  {t('answer.matchFor', { item: choiceName(left, String(i + 1)) })}
                </span>
              </label>
              <OptionZoom choice={left} />
              <select
                id={id}
                class="input"
                value={chosen}
                onChange={(e) => {
                  onPair(left.id, e.currentTarget.value || null);
                  setSaid(e.currentTarget.value ? optionName(e.currentTarget.value) : '');
                }}
              >
                <option value="">{t('answer.noMatch')}</option>
                {question.right.map((right) => (
                  <option key={right.id} value={right.id}>
                    {optionName(right.id)}
                  </option>
                ))}
              </select>
            </li>
          );
        })}
      </ul>
      <p class="sr-only" aria-live="polite">
        {said}
      </p>
    </>
  );
}
