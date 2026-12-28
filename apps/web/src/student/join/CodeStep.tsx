import { useState } from 'preact/hooks';
import { t } from '../i18n';
import { cleanCode } from '../route';

interface Props {
  initial: string;
  busy: boolean;
  error: string | null;
  onCode(code: string): void;
}

export function CodeStep({ initial, busy, error, onCode }: Props) {
  const [code, setCode] = useState(initial);

  function type(input: HTMLInputElement) {
    const next = cleanCode(input.value);
    // Written back at once so rejected characters never linger.
    input.value = next;
    setCode(next);
    if (next.length === 6 && next !== code) onCode(next);
  }

  return (
    <form
      class="join__form"
      onSubmit={(e) => {
        e.preventDefault();
        if (code.length === 6) onCode(code);
      }}
    >
      <div class="field">
        <label for="code">{t('join.codeLabel')}</label>
        <input
          id="code"
          class="input code figures"
          type="text"
          inputMode="numeric"
          pattern="[0-9]*"
          autocomplete="one-time-code"
          enterkeyhint="go"
          value={code}
          aria-invalid={error !== null}
          aria-describedby={error ? 'code-error' : 'code-hint'}
          onInput={(e) => type(e.currentTarget)}
        />
        {error ? (
          <span class="error" id="code-error" role="alert">
            {error}
          </span>
        ) : (
          <span class="hint" id="code-hint">
            {t('join.codeHint')}
          </span>
        )}
      </div>
      <div class="join__action">
        <button type="submit" class="btn btn--primary btn--wide" disabled={busy || code.length < 6}>
          {t(busy ? 'join.checking' : 'join.continue')}
        </button>
      </div>
    </form>
  );
}
