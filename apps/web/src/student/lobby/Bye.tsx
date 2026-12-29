import type { ByeReason } from '@shared/api/types/ByeReason';
import { type MessageKey, t } from '../i18n';
import { Shell, Statement } from '../ui/Shell';

const SCREENS: Record<Exclude<ByeReason, 'unknown_token'>, [MessageKey, MessageKey]> = {
  removed: ['bye.removedTitle', 'bye.removed'],
  reset: ['bye.resetTitle', 'bye.reset'],
  approval_denied: ['bye.deniedTitle', 'error.denied'],
  replaced: ['bye.replacedTitle', 'bye.replaced'],
};

interface Props {
  reason: Exclude<ByeReason, 'unknown_token'>;
  onUseThisDevice(): void;
  onLeave(): void;
}

export function Bye({ reason, onUseThisDevice, onLeave }: Props) {
  const [title, body] = SCREENS[reason];
  return (
    <Shell title="AirQuiz">
      <Statement
        title={t(title)}
        actions={
          reason === 'replaced' ? (
            <button type="button" class="btn btn--primary" onClick={onUseThisDevice}>
              {t('bye.useThis')}
            </button>
          ) : (
            <button type="button" class="btn btn--primary" onClick={onLeave}>
              {t('other.quiz')}
            </button>
          )
        }
      >
        <p>{t(body)}</p>
      </Statement>
    </Shell>
  );
}
