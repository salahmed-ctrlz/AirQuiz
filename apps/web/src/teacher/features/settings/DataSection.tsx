import { confirm } from '@shared/ui/Confirm';
import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { auth, signOut } from '../../app/auth';
import { errorText } from '../../app/errors';
import { t } from '../../i18n';

export function DataSection() {
  const [quit, setQuit] = useState(false);
  const local = auth.value?.mode === 'local';
  const [busy, setBusy] = useState(false);
  const fail = (error: unknown) => toast({ text: errorText(error), tone: 'error' });

  const restore = async (file: File) => {
    const ok = await confirm({
      title: t('settings.restoreTitle'),
      body: t('settings.restoreBody', { name: file.name }),
      confirmLabel: t('settings.restoreAction'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (!ok) return;
    setBusy(true);
    try {
      await api.restore(file);
      toast({ text: t('settings.restored') });
      setTimeout(() => location.reload(), 1200);
    } catch (error) {
      fail(error);
    }
    setBusy(false);
  };

  const stop = async () => {
    const ok = await confirm({
      title: t('settings.quitTitle'),
      body: t('settings.quitBody'),
      confirmLabel: t('settings.quitAction'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (!ok) return;
    try {
      await api.quit();
      setQuit(true);
    } catch (error) {
      fail(error);
    }
  };

  return (
    <section class="settings__section">
      <h2>{t('settings.data')}</h2>
      <p class="muted">{t('settings.backupHint')}</p>
      <div class="row">
        <a class="btn" href={api.backupUrl} download>
          {t('settings.backup')}
        </a>
        {local && (
          <label class="btn file-button" aria-disabled={busy}>
            {t('settings.restore')}
            <input
              type="file"
              class="sr-only"
              accept=".zip"
              disabled={busy}
              onChange={(e) => {
                const file = e.currentTarget.files?.[0];
                e.currentTarget.value = '';
                if (file) restore(file);
              }}
            />
          </label>
        )}
      </div>
      <div class="row">
        {local ? (
          <button type="button" class="btn btn--danger" onClick={stop}>
            {t('settings.quit')}
          </button>
        ) : (
          <button type="button" class="btn" onClick={() => signOut().catch(fail)}>
            {t('settings.signOut')}
          </button>
        )}
      </div>
      {quit && (
        <p role="status">
          <strong>{t('settings.hasQuit')}</strong>
        </p>
      )}
    </section>
  );
}
