import type { Issue } from '@shared/api/types/Issue';
import type { JoinField } from '@shared/api/types/JoinField';
import { IconClose } from '@shared/ui/icons';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';
import { issueAt } from '../editor/issues';
import { newId } from '../editor/model';

interface Props {
  fields: JoinField[];
  onChange: (fields: JoinField[]) => void;
  issues: Issue[];
  path: string;
}

const split = (text: string) =>
  text
    .split(/[,،]/)
    .map((c) => c.trim())
    .filter(Boolean);

function Row(props: {
  field: JoinField;
  index: number;
  error?: string;
  change: (change: Partial<JoinField>) => void;
  remove: () => void;
}) {
  const { field, index, change } = props;
  // Kept as typed, or a trailing comma would be erased.
  const [choices, setChoices] = useState(field.choices.join(', '));
  return (
    <li class="join-field">
      <input
        class="input"
        dir="auto"
        aria-label={t('form.fieldName', { n: index + 1 })}
        aria-invalid={props.error ? true : undefined}
        value={field.label}
        onInput={(e) => change({ label: e.currentTarget.value })}
      />
      <label class="check">
        <input
          type="checkbox"
          checked={field.required}
          onChange={(e) => change({ required: e.currentTarget.checked })}
        />
        {t('form.fieldRequired')}
      </label>
      <button
        type="button"
        class="btn btn--quiet btn--icon"
        aria-label={t('form.removeField', { n: index + 1 })}
        onClick={props.remove}
      >
        <IconClose />
      </button>
      <label class="join-field__choices">
        <span>{t('form.fieldChoices')}</span>
        <input
          class="input"
          dir="auto"
          placeholder={t('form.fieldChoicesHint')}
          value={choices}
          onInput={(e) => {
            setChoices(e.currentTarget.value);
            change({ choices: split(e.currentTarget.value) });
          }}
        />
      </label>
      {props.error && <span class="field-error">{props.error}</span>}
    </li>
  );
}

export function JoinFields({ fields, onChange, issues, path }: Props) {
  const add = (label: string, required: boolean) =>
    onChange([...fields, { id: newId(), label, required, choices: [] }]);
  const has = (label: string) => fields.some((f) => f.label === label);
  return (
    <fieldset class="plain">
      <legend>{t('form.fields')}</legend>
      <p class="muted hint-small">{t('form.fieldsHint')}</p>
      <ul class="join-fields">
        {fields.map((field, index) => (
          <Row
            key={field.id}
            field={field}
            index={index}
            error={issueAt(issues, `${path}.${index}.label`)}
            change={(change) =>
              onChange(fields.map((f) => (f.id === field.id ? { ...f, ...change } : f)))
            }
            remove={() => onChange(fields.filter((f) => f.id !== field.id))}
          />
        ))}
      </ul>
      <div class="row">
        {!has(t('form.class')) && (
          <button type="button" class="btn" onClick={() => add(t('form.class'), true)}>
            {t('form.addClass')}
          </button>
        )}
        {!has(t('form.number')) && (
          <button type="button" class="btn" onClick={() => add(t('form.number'), true)}>
            {t('form.addNumber')}
          </button>
        )}
        <button type="button" class="btn btn--quiet" onClick={() => add('', false)}>
          {t('form.addOther')}
        </button>
      </div>
    </fieldset>
  );
}
