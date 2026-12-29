import { Bubble } from '@shared/ui/Bubble';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import type { MatchViewProps } from './MatchAnswer';
import { OptionContent, OptionZoom } from './OptionContent';

/** Tap an item, then its match. The match then carries the item's number. */
export function MatchColumns({ question, pairs, onPair }: MatchViewProps) {
  const [active, setActive] = useState<string | null>(null);
  const numberOf = (leftId: string) => question.left.findIndex((l) => l.id === leftId) + 1;

  function tapRight(rightId: string) {
    const left = active ?? pairs.find(([, r]) => r === rightId)?.[0];
    if (!left) return;
    const already = pairs.some(([l, r]) => l === left && r === rightId);
    onPair(left, already ? null : rightId);
    // Move on to the next unmatched item, so one tap each is enough.
    const taken = new Set([left, ...pairs.filter(([, r]) => r !== rightId).map(([l]) => l)]);
    setActive(already ? left : (question.left.find((l) => !taken.has(l.id))?.id ?? null));
  }

  return (
    <div class="columns">
      <ul>
        {question.left.map((left, i) => {
          const matched = pairs.some(([l]) => l === left.id);
          return (
            <li key={left.id} class={active === left.id ? 'tile tile--active' : 'tile'}>
              <button
                type="button"
                aria-pressed={active === left.id}
                onClick={() => setActive(active === left.id ? null : left.id)}
              >
                <Bubble state={matched ? 'filled' : 'empty'}>{i + 1}</Bubble>
                <OptionContent choice={left} />
              </button>
              <OptionZoom choice={left} />
            </li>
          );
        })}
      </ul>
      <ul>
        {question.right.map((right) => {
          const left = pairs.find(([, r]) => r === right.id)?.[0];
          return (
            <li key={right.id} class="tile">
              <button type="button" onClick={() => tapRight(right.id)}>
                <Bubble state={left ? 'filled' : 'empty'}>{left ? numberOf(left) : ''}</Bubble>
                <OptionContent choice={right} />
                <span class="sr-only">
                  {left ? t('answer.matchedWith', { n: numberOf(left) }) : t('answer.noMatch')}
                </span>
              </button>
              <OptionZoom choice={right} />
            </li>
          );
        })}
      </ul>
    </div>
  );
}
