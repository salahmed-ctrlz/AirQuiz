import { ApiFailure } from '@shared/api/client';
import type { AppSettings } from '@shared/api/types/AppSettings';
import type { Issue } from '@shared/api/types/Issue';
import { LOCALE_NAMES, LOCALES, type Locale, locale } from '@shared/i18n';
import { Field } from '@shared/ui/Field';
import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { auth } from '../../app/auth';
import { errorText } from '../../app/errors';
import { Loaded, PageHead } from '../../app/Page';
import { paths } from '../../app/routes';
import { setTheme, type ThemeChoice, theme } from '../../app/theme';
import { useLoad } from '../../app/useLoad';
import { i18n, t } from '../../i18n';
import { SettingsForm } from '../sessions/SettingsForm';
import '../sessions/sessions.css';
import { DataSection } from './DataSection';
import { PasswordSection } from './PasswordSection';
import { Users } from './Users';
import './settings.css';

function DeviceSection() {
  return (
    <section class="settings__section">
      <h2>{t('settings.appearance')}</h2>
      <Field label={t('settings.language')}>
        {(ids) => (
          <select
            {...ids}
            class="input"
            value={locale.value}
            onChange={(e) => i18n.setLocale(e.currentTarget.value as Locale)}
          >
            {LOCALES.map((code) => (
              <option key={code} value={code} lang={code}>
                {LOCALE_NAMES[code]}
              </option>
            ))}
          </select>
        )}
      </Field>
      <Field label={t('settings.theme')}>
        {(ids) => (
          <select
            {...ids}
            class="input"
            value={theme.value}
            onChange={(e) => setTheme(e.currentTarget.value as ThemeChoice)}
          >
            {(['system', 'light', 'dark'] as const).map((choice) => (
              <option key={choice} value={choice}>
                {t(`settings.theme.${choice}`)}
              </option>
            ))}
          </select>
        )}
      </Field>
    </section>
  );
}

function ServerForm({ initial }: { initial: AppSettings }) {
  const [settings, setSettings] = useState(initial);
  const [issues, setIssues] = useState<Issue[]>([]);
  const local = auth.value?.mode === 'local';

  const save = async (event: Event) => {
    event.preventDefault();
    try {
      setSettings(await api.saveSettings(settings));
      setIssues([]);
      toast({ text: t('settings.saved') });
    } catch (error) {
      setIssues(error instanceof ApiFailure ? error.issues : []);
      toast({ text: errorText(error), tone: 'error' });
    }
  };

  return (
    <form class="settings__section" onSubmit={save}>
      <Field label={t('settings.organisation')} hint={t('settings.organisationHint')}>
        {(ids) => (
          <input
            {...ids}
            class="input"
            dir="auto"
            value={settings.organisation}
            onInput={(e) => setSettings({ ...settings, organisation: e.currentTarget.value })}
          />
        )}
      </Field>
      {local && (
        <label class="check">
          <input
            type="checkbox"
            checked={settings.share_on_launch}
            onChange={(e) =>
              setSettings({ ...settings, share_on_launch: e.currentTarget.checked })
            }
          />
          {t('settings.shareOnLaunch')}
        </label>
      )}
      <details>
        <summary>{t('settings.defaults')}</summary>
        <SettingsForm
          value={settings.session_defaults}
          onChange={(session_defaults) => setSettings({ ...settings, session_defaults })}
          issues={issues}
          path="session_defaults."
        />
      </details>
      <div>
        <button type="submit" class="btn btn--primary">
          {t('common.save')}
        </button>
      </div>
    </form>
  );
}

export default function SettingsScreen() {
  const load = useLoad(() => api.settings(), 'settings');
  const admin = auth.value?.mode === 'hosted' && auth.value.user?.role === 'admin';
  return (
    <div class="settings">
      <PageHead title={t('settings.title')}>
        <a class="btn btn--quiet" href={paths.about()}>
          {t('settings.about')}
        </a>
      </PageHead>
      <Loaded load={load}>{(settings) => <ServerForm initial={settings} />}</Loaded>
      <DeviceSection />
      <PasswordSection />
      {admin && <Users />}
      <DataSection />
    </div>
  );
}
