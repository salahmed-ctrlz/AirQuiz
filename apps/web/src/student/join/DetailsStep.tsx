import type { JoinField } from '@shared/api/types/JoinField';
import type { JoinInfo } from '@shared/api/types/JoinInfo';
import { Bubble } from '@shared/ui/Bubble';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import type { Details } from '../state/identity';

interface Props {
  info: JoinInfo;
  initial: Details;
  busy: boolean;
  error: string | null;
  onJoin(details: Details): void;
  onBack(): void;
}

/** Keeps only what this quiz asks for, and drops remembered choices it no longer offers. */
function startingValues(fields: JoinField[], saved: Record<string, string>) {
  return Object.fromEntries(
    fields.map((field) => {
      const value = saved[field.id] ?? '';
      const offered = field.choices.length === 0 || field.choices.includes(value);
      return [field.id, offered ? value : ''];
    }),
  );
}

export function DetailsStep({ info, initial, busy, error, onJoin, onBack }: Props) {
  const [name, setName] = useState(initial.name);
  const [fields, setFields] = useState(() => startingValues(info.fields, initial.fields));
  const [missing, setMissing] = useState<string | null>(null);

  const set = (id: string, value: string) => {
    setFields({ ...fields, [id]: value });
    setMissing(null);
  };

  function submit(event: Event) {
    event.preventDefault();
    const empty = !name.trim()
      ? 'name'
      : info.fields.find((f) => f.required && !fields[f.id]?.trim())?.id;
    if (empty) {
      setMissing(empty);
      const field = document.getElementById(`f-${empty}`);
      (field?.querySelector<HTMLElement>('input') ?? field)?.focus();
      return;
    }
    onJoin({ name: name.trim(), fields });
  }

  return (
    <form class="join__form" onSubmit={submit} noValidate>
      <div class="join__quiz">
        <h1>
          <span dir="auto">{info.title}</span>
        </h1>
        {info.organisation && (
          <p>
            <span dir="auto">{info.organisation}</span>
          </p>
        )}
        <button type="button" class="link" onClick={onBack}>
          {t('join.otherCode')}
        </button>
      </div>

      <div class="field">
        <label for="f-name">{t('join.name')}</label>
        <input
          id="f-name"
          class="input"
          type="text"
          dir="auto"
          autocomplete="name"
          maxLength={60}
          value={name}
          aria-invalid={missing === 'name'}
          aria-describedby="name-hint"
          onInput={(e) => {
            setName(e.currentTarget.value);
            setMissing(null);
          }}
        />
        {missing === 'name' ? (
          <span class="error" id="name-hint" role="alert">
            {t('join.nameRequired')}
          </span>
        ) : (
          <span class="hint" id="name-hint">
            {t('join.nameHint')}
          </span>
        )}
      </div>

      {info.fields.map((field) => (
        <Field
          key={field.id}
          field={field}
          value={fields[field.id] ?? ''}
          missing={missing === field.id}
          onValue={(value) => set(field.id, value)}
        />
      ))}

      {info.mode === 'exam' && <p class="hint">{t('wait.keepOpen')}</p>}

      <div class="join__action">
        {error && (
          <p class="notice notice--wrong" role="alert">
            {error}
          </p>
        )}
        <button type="submit" class="btn btn--primary btn--wide" disabled={busy}>
          {t(busy ? 'join.joining' : 'join.submit')}
        </button>
      </div>
    </form>
  );
}

function Field(props: {
  field: JoinField;
  value: string;
  missing: boolean;
  onValue(value: string): void;
}) {
  const { field, value, missing, onValue } = props;
  const id = `f-${field.id}`;
  const label = field.required ? field.label : t('join.optional', { label: field.label });
  const error = missing && (
    <span class="error" role="alert">
      {t('join.fieldRequired', { label: field.label })}
    </span>
  );

  if (field.choices.length > 0 && field.choices.length <= 5) {
    return (
      <fieldset class="field radios" id={id}>
        <legend>{label}</legend>
        {field.choices.map((choice) => (
          <label key={choice}>
            <input
              class="radios__input"
              type="radio"
              name={id}
              checked={value === choice}
              onChange={() => onValue(choice)}
            />
            <span class="radios__face">
              <Bubble state={value === choice ? 'filled' : 'empty'} />
              <span dir="auto">{choice}</span>
            </span>
          </label>
        ))}
        {error}
      </fieldset>
    );
  }
  return (
    <div class="field">
      <label for={id}>{label}</label>
      {field.choices.length ? (
        <select
          id={id}
          class="input"
          value={value}
          aria-invalid={missing}
          onChange={(e) => onValue(e.currentTarget.value)}
        >
          <option value="">{t('join.choose')}</option>
          {field.choices.map((choice) => (
            <option key={choice} value={choice}>
              {choice}
            </option>
          ))}
        </select>
      ) : (
        <input
          id={id}
          class="input"
          type="text"
          dir="auto"
          maxLength={60}
          value={value}
          aria-invalid={missing}
          onInput={(e) => onValue(e.currentTarget.value)}
        />
      )}
      {error}
    </div>
  );
}
