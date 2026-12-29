import type { Issue } from '@shared/api/types/Issue';
import type { Question } from '@shared/api/types/Question';
import { Field } from '@shared/ui/Field';
import { t } from '../../i18n';
import { changeKind } from './convert';
import { firstImage, ImageField, uploadImage } from './ImageField';
import { issueAt } from './issues';
import { KindFields } from './KindFields';
import { KINDS, type KindName } from './model';
import { NumberInput } from './NumberInput';

const TIMES = [10, 20, 30, 45, 60, 90, 120, 180, 300];

interface Props {
  question: Question;
  index: number;
  issues: Issue[];
  onChange: (question: Question, key?: string) => void;
}

export function QuestionForm({ question, index, issues, onChange }: Props) {
  const path = `questions.${index}`;
  return (
    <div
      class="question-form stack"
      onPaste={async (event) => {
        const file = firstImage(event.clipboardData?.files);
        if (!file) return;
        event.preventDefault();
        const image = await uploadImage(file);
        if (image) onChange({ ...question, image });
      }}
    >
      <div class="question-form__head">
        <h2>{t('editor.question', { n: index + 1 })}</h2>
        <Field label={t('editor.kind')}>
          {(ids) => (
            <select
              {...ids}
              class="input"
              value={question.type}
              onChange={(e) => onChange(changeKind(question, e.currentTarget.value as KindName))}
            >
              {KINDS.map((kind) => (
                <option key={kind} value={kind}>
                  {t(`kind.${kind}`)}
                </option>
              ))}
            </select>
          )}
        </Field>
      </div>

      <Field
        label={t('editor.prompt')}
        hint={t('editor.promptHint')}
        error={issueAt(issues, `${path}.prompt`)}
      >
        {(ids) => (
          <textarea
            {...ids}
            id={`prompt-${question.id}`}
            class="input prompt"
            dir="auto"
            rows={3}
            value={question.prompt}
            onInput={(e) =>
              onChange({ ...question, prompt: e.currentTarget.value }, `prompt:${question.id}`)
            }
          />
        )}
      </Field>

      <ImageField
        image={question.image}
        onChange={(image) => onChange({ ...question, image }, `image:${question.id}`)}
      />

      <KindFields question={question} path={path} issues={issues} onChange={onChange} />

      <div class="question-form__more stack">
        <div class="fields-row">
          {question.type === 'poll' ? (
            <p class="muted">{t('editor.pointsPoll')}</p>
          ) : (
            <Field label={t('editor.points')} error={issueAt(issues, `${path}.points`)}>
              {(ids) => (
                <NumberInput
                  {...ids}
                  key={question.id}
                  value={question.points}
                  onCommit={(points) => onChange({ ...question, points }, `points:${question.id}`)}
                />
              )}
            </Field>
          )}
          <Field label={t('editor.liveTime')} error={issueAt(issues, `${path}.time_limit_s`)}>
            {(ids) => (
              <select
                {...ids}
                class="input"
                value={question.time_limit_s ?? ''}
                onChange={(e) => {
                  const value = e.currentTarget.value;
                  onChange({ ...question, time_limit_s: value ? Number(value) : null });
                }}
              >
                <option value="">{t('editor.liveTimeDefault')}</option>
                {TIMES.map((seconds) => (
                  <option key={seconds} value={seconds}>
                    {t('editor.seconds', { count: seconds })}
                  </option>
                ))}
              </select>
            )}
          </Field>
        </div>
        <Field
          label={t('editor.explanation')}
          hint={t('editor.explanationHint')}
          error={issueAt(issues, `${path}.explanation`)}
        >
          {(ids) => (
            <textarea
              {...ids}
              class="input"
              dir="auto"
              rows={2}
              value={question.explanation}
              onInput={(e) =>
                onChange(
                  { ...question, explanation: e.currentTarget.value },
                  `explanation:${question.id}`,
                )
              }
            />
          )}
        </Field>
      </div>
    </div>
  );
}
