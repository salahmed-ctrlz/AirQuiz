import { IconScreen } from '@shared/ui/icons';
import { navigate } from '../../app/router';
import { paths } from '../../app/routes';
import { t } from '../../i18n';

/**
 * Opens the projector view in its own window, or in this one where a desktop
 * webview refuses to open another.
 */
export function ProjectorLink({ sessionId }: { sessionId: string }) {
  const href = paths.projector(sessionId);
  const open = (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    if (!window.open(href + location.search, '_blank')) navigate(href);
  };
  return (
    <a class="btn" href={href} onClick={open}>
      <IconScreen />
      {t('run.projector')}
    </a>
  );
}
