import { t } from '../i18n';
import type { Play } from '../state/play';
import { Shell, Statement } from '../ui/Shell';

/** Between pressing Submit and the server saying it has everything. */
export function Sending({ play }: { play: Play }) {
  const offline = play.link.value !== 'open';
  return (
    <Shell title={<span dir="auto">{play.state.value?.title}</span>} onRetry={play.reconnect}>
      <Statement
        title={t('review.sending')}
        actions={
          offline && (
            <>
              <button type="button" class="btn btn--primary" onClick={play.reconnect}>
                {t('link.retry')}
              </button>
              <button type="button" class="btn" onClick={play.cancelSubmit}>
                {t('review.back')}
              </button>
            </>
          )
        }
      >
        <p role="status">{t(offline ? 'review.waiting' : 'review.sendingHint')}</p>
      </Statement>
    </Shell>
  );
}
