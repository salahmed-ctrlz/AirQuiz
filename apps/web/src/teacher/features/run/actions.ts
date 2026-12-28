import type { ParticipantAction } from '@shared/api/types/ParticipantAction';
import type { Session } from '@shared/api/types/Session';
import type { SessionAction } from '@shared/api/types/SessionAction';
import { toast } from '@shared/ui/Toast';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';

export const report = (error: unknown) => toast({ text: errorText(error), tone: 'error' });

export async function act(
  sessionId: string,
  action: SessionAction,
  update: (session: Session) => void,
) {
  try {
    update(await api.sessionAction(sessionId, action));
  } catch (error) {
    report(error);
  }
}

export async function actOn(sessionId: string, participantId: string, action: ParticipantAction) {
  try {
    await api.participantAction(sessionId, participantId, action);
  } catch (error) {
    report(error);
  }
}
