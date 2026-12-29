import { ApiFailure } from '@shared/api/client';
import type { User } from '@shared/api/types/User';
import { Field } from '@shared/ui/Field';
import { Mark } from '@shared/ui/Mark';
import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import { t } from '../i18n';
import { api } from './api';
import { auth, signedIn } from './auth';
import { errorText } from './errors';

function Gate(props: {
  title: string;
  action: string;
  submit: () => Promise<User>;
  children: ComponentChildren;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const onSubmit = async (event: Event) => {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      signedIn(await props.submit());
    } catch (cause) {
      const wrong = cause instanceof ApiFailure && cause.code === 'unauthorized';
      setError(wrong ? t('auth.wrong') : errorText(cause));
      setBusy(false);
    }
  };
  return (
    <main class="gate">
      <form class="gate__form stack" onSubmit={onSubmit}>
        <p class="wordmark">
          <Mark size={28} />
          AirQuiz
        </p>
        <h1>{props.title}</h1>
        {props.children}
        {error && (
          <p class="form-error" role="alert">
            {error}
          </p>
        )}
        <button type="submit" class="btn btn--primary btn--big" disabled={busy}>
          {props.action}
        </button>
      </form>
    </main>
  );
}

function TextInput(props: {
  label: string;
  value: string;
  onInput: (value: string) => void;
  type?: 'text' | 'password';
  autocomplete: string;
  hint?: string;
}) {
  return (
    <Field label={props.label} hint={props.hint}>
      {(ids) => (
        <input
          {...ids}
          class="input"
          type={(props.type ?? 'text') as 'text'}
          autocomplete={props.autocomplete}
          autocapitalize="off"
          required
          value={props.value}
          onInput={(e) => props.onInput(e.currentTarget.value)}
        />
      )}
    </Field>
  );
}

export function SignIn() {
  const local = auth.value?.mode === 'local';
  const [username, setUsername] = useState(local ? 'teacher' : '');
  const [password, setPassword] = useState('');
  return (
    <Gate
      title={t('auth.signIn')}
      action={t('auth.signIn')}
      submit={() => api.signIn({ username, password })}
    >
      {local && <p>{t('auth.localNote')}</p>}
      <TextInput
        label={t('auth.username')}
        value={username}
        onInput={setUsername}
        autocomplete="username"
      />
      <TextInput
        label={t('auth.password')}
        type="password"
        value={password}
        onInput={setPassword}
        autocomplete="current-password"
      />
    </Gate>
  );
}

export function Setup() {
  const [form, setForm] = useState({
    setup_token: '',
    display_name: '',
    username: '',
    password: '',
  });
  const set = (key: keyof typeof form) => (value: string) =>
    setForm((previous) => ({ ...previous, [key]: value }));
  return (
    <Gate
      title={t('auth.setupTitle')}
      action={t('auth.createAccount')}
      submit={() => api.setup(form)}
    >
      <TextInput
        label={t('auth.setupToken')}
        hint={t('auth.setupTokenHint')}
        value={form.setup_token}
        onInput={set('setup_token')}
        autocomplete="one-time-code"
      />
      <TextInput
        label={t('auth.displayName')}
        value={form.display_name}
        onInput={set('display_name')}
        autocomplete="name"
      />
      <TextInput
        label={t('auth.username')}
        value={form.username}
        onInput={set('username')}
        autocomplete="username"
      />
      <TextInput
        label={t('auth.newPassword')}
        type="password"
        value={form.password}
        onInput={set('password')}
        autocomplete="new-password"
      />
    </Gate>
  );
}
