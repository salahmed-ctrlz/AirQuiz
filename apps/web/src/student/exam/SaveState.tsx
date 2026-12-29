import type { LinkStatus } from '@shared/lib/socket';
import { t } from '../i18n';

/** Where the student's answers are, in words. */
export function SaveState({ link, unsent }: { link: LinkStatus; unsent: number }) {
  const online = link === 'open';
  let text: string;
  if (online) text = t(unsent ? 'save.saving' : 'save.saved');
  else text = unsent ? t('save.offline', { count: unsent }) : t('save.offlineNone');
  return (
    <span class={online ? 'save' : 'save save--offline'} role={online ? undefined : 'status'}>
      {text}
    </span>
  );
}
