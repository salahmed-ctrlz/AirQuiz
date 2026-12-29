import type { Issue } from '@shared/api/types/Issue';
import type { Question } from '@shared/api/types/Question';
import { Bubble } from '@shared/ui/Bubble';
import { t } from '../../i18n';
import { issueAt } from './issues';
import { MatchingFields } from './MatchingFields';
import { OptionRows } from './OptionRows';
import { AcceptedFields, NumericFields, OpenTextFields } from './TypedFields';

export interface KindProps<Q extends Question = Question> {
  question: Q;
  /** `questions.N`, the prefix of this question's issue paths. */
  path: string;
  issues: Issue[];
  onChange: (question: Question, key?: string) => void;
}

function Heading({ text, hint, error }: { text: string; hint?: string; error?: string }) {
  return (
    <div>
      <h3>{text}</h3>
      {hint && <p class="muted hint-small">{hint}</p>}
      {error && <p class="field-error">{error}</p>}
    </div>
  );
}

function Toggle(props: { label: string; checked: boolean; onChange: (on: boolean) => void }) {
  return (
    <label class="check">
      <input
        type="checkbox"
        checked={props.checked}
        onChange={(e) => props.onChange(e.currentTarget.checked)}
      />
      {props.label}
    </label>
  );
}

export function KindFields({ question, path, issues, onChange }: KindProps) {
  const options = (hint: string) => (
    <Heading
      text={t('editor.options')}
      hint={`${hint} ${t('editor.pasteHint')}`}
      error={issueAt(issues, `${path}.correct`) ?? issueAt(issues, `${path}.options`)}
    />
  );

  switch (question.type) {
    case 'single_choice':
      return (
        <>
          {options(t('editor.optionsSingle'))}
          <OptionRows
            prompt={question.prompt}
            choices={question.options}
            path={`${path}.options`}
            issues={issues}
            least={2}
            onChange={(next, key) => onChange({ ...question, options: next }, key)}
            marking={{
              correct: question.correct ? [question.correct] : [],
              several: false,
              toggle: (id) => onChange({ ...question, correct: id }),
            }}
          />
        </>
      );
    case 'multiple_choice':
      return (
        <>
          {options(t('editor.optionsMultiple'))}
          <OptionRows
            prompt={question.prompt}
            choices={question.options}
            path={`${path}.options`}
            issues={issues}
            least={2}
            onChange={(next, key) => {
              const ids = new Set(next.map((c) => c.id));
              const correct = question.correct.filter((id) => ids.has(id));
              onChange({ ...question, options: next, correct }, key);
            }}
            marking={{
              correct: question.correct,
              several: true,
              toggle: (id) => {
                const correct = question.correct.includes(id)
                  ? question.correct.filter((c) => c !== id)
                  : [...question.correct, id];
                onChange({ ...question, correct });
              },
            }}
          />
          <Toggle
            label={t('editor.partial')}
            checked={question.partial_credit}
            onChange={(partial_credit) => onChange({ ...question, partial_credit })}
          />
        </>
      );
    case 'poll':
      return (
        <>
          <Heading
            text={t('editor.options')}
            hint={t('editor.pasteHint')}
            error={issueAt(issues, `${path}.options`)}
          />
          <OptionRows
            prompt={question.prompt}
            choices={question.options}
            path={`${path}.options`}
            issues={issues}
            least={2}
            onChange={(next, key) => onChange({ ...question, options: next }, key)}
          />
          <Toggle
            label={t('editor.multiple')}
            checked={question.multiple}
            onChange={(multiple) => onChange({ ...question, multiple })}
          />
        </>
      );
    case 'ordering':
      return (
        <>
          <Heading
            text={t('editor.items')}
            hint={t('editor.itemsHint')}
            error={issueAt(issues, `${path}.items`)}
          />
          {question.items.length < 3 && <p class="editor__nudge">{t('editor.orderingNudge')}</p>}
          <OptionRows
            prompt={question.prompt}
            choices={question.items}
            path={`${path}.items`}
            issues={issues}
            ordered
            least={2}
            onChange={(items, key) => onChange({ ...question, items }, key)}
          />
          <Toggle
            label={t('editor.partial')}
            checked={question.partial_credit}
            onChange={(partial_credit) => onChange({ ...question, partial_credit })}
          />
        </>
      );
    case 'matching':
      return (
        <>
          <Heading text={t('editor.pairs')} error={issueAt(issues, `${path}.pairs`)} />
          <MatchingFields question={question} path={path} issues={issues} onChange={onChange} />
          <Toggle
            label={t('editor.partial')}
            checked={question.partial_credit}
            onChange={(partial_credit) => onChange({ ...question, partial_credit })}
          />
        </>
      );
    case 'true_false':
      return (
        <fieldset class="true-false">
          <legend>{t('editor.trueFalse')}</legend>
          {[true, false].map((value) => (
            <label key={String(value)} class="true-false__option">
              <input
                type="radio"
                class="sr-only"
                name={`tf-${question.id}`}
                checked={question.correct === value}
                onChange={() => onChange({ ...question, correct: value })}
              />
              <Bubble state={question.correct === value ? 'filled' : 'empty'}>
                {value ? 'A' : 'B'}
              </Bubble>
              {value ? t('editor.true') : t('editor.false')}
            </label>
          ))}
        </fieldset>
      );
    case 'short_answer':
      return <AcceptedFields question={question} path={path} issues={issues} onChange={onChange} />;
    case 'numeric':
      return <NumericFields question={question} path={path} issues={issues} onChange={onChange} />;
    case 'open_text':
      return <OpenTextFields question={question} path={path} issues={issues} onChange={onChange} />;
  }
}
