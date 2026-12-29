import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import type { RejectReason } from '@shared/api/types/RejectReason';
import { type MessageKey, t } from '../i18n';
import type { Play } from '../state/play';

const REASONS: Record<RejectReason, MessageKey> = {
  closed: 'reject.closed',
  invalid: 'reject.invalid',
  already_submitted: 'reject.submitted',
};

/** Never lets a refused answer pass silently. */
export function Rejected({ play, paper }: { play: Play; paper: PaperQuestion[] }) {
  const rejection = play.rejection.value;
  if (!rejection) return null;
  const n = paper.findIndex((q) => q.id === rejection.questionId) + 1;
  return (
    <div class="notice notice--wrong exam__notice" role="alert">
      <p>{t(REASONS[rejection.reason], { n })}</p>
      <button
        type="button"
        class="btn"
        onClick={() => {
          play.rejection.value = null;
        }}
      >
        {t('reject.dismiss')}
      </button>
    </div>
  );
}
