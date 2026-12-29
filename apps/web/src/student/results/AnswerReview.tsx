import type { Answer } from '@shared/api/types/Answer';
import type { Choice } from '@shared/api/types/Choice';
import type { ResultItem } from '@shared/api/types/ResultItem';
import { letterFor } from '@shared/lib/letters';
import { Bubble, type BubbleState } from '@shared/ui/Bubble';
import { OptionContent } from '../answers/OptionContent';
import { t } from '../i18n';
import { num } from '../ui/format';

/** The student's answer beside the right one, in the shape of the question. */
export function AnswerReview({ item }: { item: ResultItem }) {
  const { question, answer } = item;
  switch (question.type) {
    case 'single_choice':
    case 'multiple_choice':
    case 'poll':
      return <Options item={item} options={question.options} />;
    case 'true_false':
      return (
        <Options
          item={item}
          options={[
            { id: 'true', text: t('answer.true'), image: null },
            { id: 'false', text: t('answer.false'), image: null },
          ]}
        />
      );
    case 'ordering':
      return <Orders item={item} items={question.items} />;
    case 'matching':
      return <Matches item={item} left={question.left} right={question.right} />;
    default:
      return (
        <Written
          yours={written(answer)}
          unit={question.type === 'numeric' ? question.unit : ''}
          right={item.solution.text}
        />
      );
  }
}

function written(answer: Answer | null): string {
  if (answer?.type === 'text') return answer.value;
  if (answer?.type === 'number') return num(answer.value);
  return '';
}

function ids(answer: Answer | null): string[] {
  if (answer?.type === 'choice') return [answer.id];
  if (answer?.type === 'choices') return answer.ids;
  if (answer?.type === 'bool') return [String(answer.value)];
  return [];
}

function Options({ item, options }: { item: ResultItem; options: Choice[] }) {
  const chosen = ids(item.answer);
  const right = ids(item.solution.answer);
  return (
    <ul class="marked">
      {options.map((option, i) => {
        const mine = chosen.includes(option.id);
        const correct = right.includes(option.id);
        let state: BubbleState = mine ? 'filled' : 'empty';
        let tag = mine ? t('results.yours') : '';
        if (right.length > 0) {
          if (correct) state = 'correct';
          else if (mine) state = 'incorrect';
          if (correct) tag = t(mine ? 'results.yoursRight' : 'results.right');
          else if (mine) tag = t('results.yoursWrong');
        }
        return (
          <li key={option.id}>
            <Bubble state={state}>{letterFor(i, item.question.prompt)}</Bubble>
            <span class="marked__body">
              <OptionContent choice={option} />
              {tag && <span class="marked__tag">{tag}</span>}
            </span>
          </li>
        );
      })}
    </ul>
  );
}

function Orders({ item, items }: { item: ResultItem; items: Choice[] }) {
  const list = (answer: Answer | null) =>
    answer?.type === 'order'
      ? answer.ids.flatMap((id) => items.find((entry) => entry.id === id) ?? [])
      : [];
  const yours = list(item.answer);
  const right = list(item.solution.answer);
  return (
    <div class="pairs">
      {[
        { title: t('results.yours'), entries: yours },
        { title: t('results.right'), entries: right },
      ].map(({ title, entries }, column) =>
        column === 1 && entries.length === 0 ? null : (
          <section key={title}>
            <h4>{title}</h4>
            {entries.length ? (
              <ol>
                {entries.map((entry) => (
                  <li key={entry.id}>
                    <OptionContent choice={entry} />
                  </li>
                ))}
              </ol>
            ) : (
              <p>{t('results.none')}</p>
            )}
          </section>
        ),
      )}
    </div>
  );
}

function Matches(props: { item: ResultItem; left: Choice[]; right: Choice[] }) {
  const { item, left, right } = props;
  const matchOf = (answer: Answer | null, leftId: string) => {
    if (answer?.type !== 'pairs') return undefined;
    const rightId = answer.pairs.find(([l]) => l === leftId)?.[1];
    return right.find((entry) => entry.id === rightId);
  };
  return (
    <ul class="matches">
      {left.map((entry) => {
        const yours = matchOf(item.answer, entry.id);
        const correct = matchOf(item.solution.answer, entry.id);
        const good = correct && yours?.id === correct.id;
        return (
          <li key={entry.id}>
            <Bubble state={correct ? (good ? 'correct' : 'incorrect') : 'empty'} />
            <div class="marked__body">
              <strong>
                <OptionContent choice={entry} />
              </strong>
              <span class="marked__tag">
                {t(
                  good
                    ? 'results.yoursRight'
                    : correct && yours
                      ? 'results.yoursWrong'
                      : 'results.yours',
                )}
              </span>
              {yours ? <OptionContent choice={yours} /> : <span>{t('results.none')}</span>}
              {correct && !good && (
                <>
                  <span class="marked__tag">{t('results.right')}</span>
                  <OptionContent choice={correct} />
                </>
              )}
            </div>
          </li>
        );
      })}
    </ul>
  );
}

function Written({ yours, unit, right }: { yours: string; unit: string; right: string }) {
  return (
    <dl class="written">
      <dt>{t('results.yours')}</dt>
      <dd dir="auto">{yours ? `${yours}${unit ? ` ${unit}` : ''}` : t('results.none')}</dd>
      {right && (
        <>
          <dt>{t('results.right')}</dt>
          <dd dir="auto">{right}</dd>
        </>
      )}
    </dl>
  );
}
