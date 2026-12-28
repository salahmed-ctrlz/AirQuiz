import { t } from '../i18n';
import type { Play } from '../state/play';
import { Shell, Statement } from '../ui/Shell';

/** After submitting, or once the quiz is over and results are not out. */
export function Ended({ play, onLeave }: { play: Play; onLeave(): void }) {
  const submitted = play.state.value?.submitted;
  return (
    <Shell
      title={<span dir="auto">{play.state.value?.title}</span>}
      link={play.link.value}
      onRetry={play.reconnect}
    >
      <Statement
        title={t(submitted ? 'done.title' : 'ended.title')}
        actions={
          <button type="button" class="btn" onClick={onLeave}>
            {t('other.quiz')}
          </button>
        }
      >
        {submitted ? (
          <>
            <p>{t('done.body')}</p>
            <p>{t('done.wait')}</p>
          </>
        ) : (
          <p>{t('ended.body')}</p>
        )}
      </Statement>
    </Shell>
  );
}
