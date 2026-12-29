import type { MatchPair } from '@shared/api/types/MatchPair';
import type { Question } from '@shared/api/types/Question';
import { IconClose, IconPlus } from '@shared/ui/icons';
import { t } from '../../i18n';
import { issueAt } from './issues';
import type { KindProps } from './KindFields';
import { newPair } from './model';

export function MatchingFields(props: KindProps<Question & { type: 'matching' }>) {
  const { question, path, issues, onChange } = props;
  const set = (pairs: MatchPair[], key?: string) => onChange({ ...question, pairs }, key);

  const side = (index: number, name: 'left' | 'right') => {
    const pair = question.pairs[index];
    if (!pair) return null;
    const error = issueAt(issues, `${path}.pairs.${index}.${name}.text`);
    return (
      <div>
        <input
          class="input"
          dir="auto"
          aria-label={t(name === 'left' ? 'editor.pairLeft' : 'editor.pairRight', { n: index + 1 })}
          aria-invalid={error ? true : undefined}
          value={pair[name].text}
          onInput={(e) => {
            const text = e.currentTarget.value;
            set(
              question.pairs.map((p, i) =>
                i === index ? { ...p, [name]: { ...p[name], text } } : p,
              ),
              `pair:${pair[name].id}`,
            );
          }}
        />
        {error && <span class="field-error">{error}</span>}
      </div>
    );
  };

  return (
    <>
      <ol class="pairs">
        {question.pairs.map((pair, index) => (
          <li key={pair.left.id}>
            {side(index, 'left')}
            {side(index, 'right')}
            <button
              type="button"
              class="btn btn--quiet btn--icon"
              aria-label={t('editor.removePair', { n: index + 1 })}
              disabled={question.pairs.length <= 2}
              onClick={() => set(question.pairs.filter((_, i) => i !== index))}
            >
              <IconClose />
            </button>
          </li>
        ))}
      </ol>
      <button
        type="button"
        class="btn btn--quiet add"
        onClick={() => set([...question.pairs, newPair()])}
      >
        <IconPlus />
        {t('editor.addPair')}
      </button>
    </>
  );
}
