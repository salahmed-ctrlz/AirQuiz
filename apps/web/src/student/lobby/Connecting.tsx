import { useEffect, useState } from 'preact/hooks';
import { t } from '../i18n';
import type { Play } from '../state/play';
import { Shell, Statement } from '../ui/Shell';

export function Connecting({ play }: { play: Play }) {
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setSlow(true), 4000);
    return () => clearTimeout(timer);
  }, []);
  return (
    <Shell title="AirQuiz">
      <div role="status">
        <Statement
          title={t(play.joined.value ? 'exam.loading' : 'link.connecting')}
          actions={
            slow && (
              <button type="button" class="btn" onClick={play.reconnect}>
                {t('link.retry')}
              </button>
            )
          }
        >
          {slow && <p>{t('link.cannotReach')}</p>}
        </Statement>
      </div>
    </Shell>
  );
}
