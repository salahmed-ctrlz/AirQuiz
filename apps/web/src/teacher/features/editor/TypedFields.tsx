import type { Question } from '@shared/api/types/Question';
import { Field } from '@shared/ui/Field';
import { IconClose, IconPlus } from '@shared/ui/icons';
import { t } from '../../i18n';
import { issueAt } from './issues';
import type { KindProps } from './KindFields';
import { NumberInput } from './NumberInput';

export function AcceptedFields(props: KindProps<Question & { type: 'short_answer' }>) {
  const { question, path, issues, onChange } = props;
  const set = (accepted: string[], key?: string) => onChange({ ...question, accepted }, key);
  const error = issueAt(issues, `${path}.accepted`);
  return (
    <>
      <div>
        <h3>{t('editor.accepted')}</h3>
        {error && <p class="field-error">{error}</p>}
      </div>
      <ul class="accepted">
        {question.accepted.map((text, index) => {
          const own = issueAt(issues, `${path}.accepted.${index}`);
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: answers are plain strings with no id
            <li key={index}>
              <div>
                <input
                  class="input"
                  dir="auto"
                  aria-label={t('editor.acceptedItem', { n: index + 1 })}
                  aria-invalid={own ? true : undefined}
                  value={text}
                  onInput={(e) => {
                    const value = e.currentTarget.value;
                    set(
                      question.accepted.map((a, i) => (i === index ? value : a)),
                      `accepted:${question.id}:${index}`,
                    );
                  }}
                />
                {own && <span class="field-error">{own}</span>}
              </div>
              <button
                type="button"
                class="btn btn--quiet btn--icon"
                aria-label={t('editor.removeAccepted', { n: index + 1 })}
                disabled={question.accepted.length <= 1}
                onClick={() => set(question.accepted.filter((_, i) => i !== index))}
              >
                <IconClose />
              </button>
            </li>
          );
        })}
      </ul>
      <button type="button" class="btn btn--quiet add" onClick={() => set([...question.accepted, ''])}>
        <IconPlus />
        {t('editor.addAccepted')}
      </button>
      <label class="check">
        <input
          type="checkbox"
          checked={question.case_sensitive}
          onChange={(e) => onChange({ ...question, case_sensitive: e.currentTarget.checked })}
        />
        {t('editor.caseSensitive')}
      </label>
      <label class="check">
        <input
          type="checkbox"
          checked={question.accent_sensitive}
          onChange={(e) => onChange({ ...question, accent_sensitive: e.currentTarget.checked })}
        />
        {t('editor.accentSensitive')}
      </label>
    </>
  );
}

export function NumericFields(props: KindProps<Question & { type: 'numeric' }>) {
  const { question, path, issues, onChange } = props;
  return (
    <div class="fields-row">
      <Field label={t('editor.value')} error={issueAt(issues, `${path}.value`)}>
        {(ids) => (
          <NumberInput
            {...ids}
            value={question.value}
            onCommit={(value) => onChange({ ...question, value }, `value:${question.id}`)}
          />
        )}
      </Field>
      <Field label={t('editor.tolerance')} error={issueAt(issues, `${path}.tolerance`)}>
        {(ids) => (
          <NumberInput
            {...ids}
            value={question.tolerance}
            onCommit={(tolerance) =>
              onChange({ ...question, tolerance }, `tolerance:${question.id}`)
            }
          />
        )}
      </Field>
      <Field label={t('editor.unit')} error={issueAt(issues, `${path}.unit`)}>
        {(ids) => (
          <input
            {...ids}
            class="input input--short"
            dir="auto"
            value={question.unit}
            onInput={(e) =>
              onChange({ ...question, unit: e.currentTarget.value }, `unit:${question.id}`)
            }
          />
        )}
      </Field>
    </div>
  );
}

export function OpenTextFields(props: KindProps<Question & { type: 'open_text' }>) {
  const { question, path, issues, onChange } = props;
  return (
    <>
      <Field label={t('editor.maxChars')} error={issueAt(issues, `${path}.max_chars`)}>
        {(ids) => (
          <NumberInput
            {...ids}
            value={question.max_chars}
            onCommit={(n) =>
              onChange({ ...question, max_chars: Math.max(1, Math.round(n)) }, `max:${question.id}`)
            }
          />
        )}
      </Field>
      <Field label={t('editor.guidance')} error={issueAt(issues, `${path}.guidance`)}>
        {(ids) => (
          <textarea
            {...ids}
            class="input"
            dir="auto"
            rows={3}
            value={question.guidance}
            onInput={(e) =>
              onChange({ ...question, guidance: e.currentTarget.value }, `guidance:${question.id}`)
            }
          />
        )}
      </Field>
    </>
  );
}
