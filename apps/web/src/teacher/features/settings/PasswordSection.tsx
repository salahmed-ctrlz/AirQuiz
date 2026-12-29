import { toast } from '@shared/ui/Toast';
import { Field } from '@shared/ui/Field';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { auth } from '../../app/auth';
import { errorText } from '../../app/errors';
import { t } from '../../i18n';

export function PasswordSection() {
  const local = auth.value?.mode === 'local';
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  // On the host computer the owner is trusted already, so no current password.
  const needsCurrent = !local || !auth.value?.can_use_local;

  const submit = async (event: Event) => {
    event.preventDefault();
    try {
      await api.changePassword({ current: needsCurrent ? current : null, new: next });
      setCurrent('');
      setNext('');
      toast({ text: t('settings.passwordSaved') });
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
  };

  return (
    <form class="settings__section" onSubmit={submit}>
      <h2>{t('settings.password')}</h2>
      <p class="muted">{t(local ? 'settings.passwordLocal' : 'settings.passwordHosted')}</p>
      {needsCurrent && (
        <Field label={t('settings.currentPassword')}>
          {(ids) => (
            <input
              {...ids}
              class="input"
              type="password"
              required
              autocomplete="current-password"
              value={current}
              onInput={(e) => setCurrent(e.currentTarget.value)}
            />
          )}
        </Field>
      )}
      <Field label={t('auth.newPassword')}>
        {(ids) => (
          <input
            {...ids}
            class="input"
            type="password"
            required
            minLength={8}
            autocomplete="new-password"
            value={next}
            onInput={(e) => setNext(e.currentTarget.value)}
          />
        )}
      </Field>
      <div>
        <button type="submit" class="btn">
          {t('settings.setPassword')}
        </button>
      </div>
    </form>
  );
}
