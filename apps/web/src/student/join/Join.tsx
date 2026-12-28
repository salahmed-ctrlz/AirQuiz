import type { JoinInfo } from '@shared/api/types/JoinInfo';
import { Mark } from '@shared/ui/Mark';
import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../i18n';
import { errorKey, join, lookUp } from '../state/api';
import { type Identity, loadDetails, saveDetails } from '../state/identity';
import { LanguageSelect } from '../ui/LanguageSelect';
import { CodeStep } from './CodeStep';
import { DetailsStep } from './DetailsStep';
import './join.css';

interface Props {
  /** From `/j/{code}`: skips the code step when it works. */
  code: string | null;
  onJoined(identity: Identity): void;
}

type Problem = Parameters<typeof errorKey>[0];

export function Join({ code, onJoined }: Props) {
  const [info, setInfo] = useState<JoinInfo | null>(null);
  const [typed, setTyped] = useState(code ?? '');
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  // Only the latest look-up may answer.
  const latest = useRef(0);

  async function find(next: string) {
    const request = ++latest.current;
    setTyped(next);
    setBusy(true);
    setProblem(null);
    const result = await lookUp(next);
    if (request !== latest.current) return;
    setBusy(false);
    if (!result.ok) setProblem(result.error);
    else if (result.value.status === 'ended') setProblem('session_ended');
    else setInfo(result.value);
  }

  useEffect(() => {
    if (code) void find(code);
  }, [code]);

  async function enter(details: { name: string; fields: Record<string, string> }) {
    if (!info) return;
    saveDetails(details);
    setBusy(true);
    setProblem(null);
    const result = await join(info.code, details);
    setBusy(false);
    if (result.ok) {
      const { participant_id, token } = result.value;
      onJoined({ code: info.code, participantId: participant_id, token });
    } else {
      setProblem(result.error);
    }
  }

  const error = problem && t(errorKey(problem));
  return (
    <div class="join">
      <header class="join__head">
        <div class="join__bar">
          <span class="join__brand">
            <Mark size={32} />
            <span>AirQuiz</span>
          </span>
          <LanguageSelect />
        </div>
      </header>
      <main class="join__main">
        {info ? (
          <DetailsStep
            info={info}
            initial={loadDetails()}
            busy={busy}
            error={error}
            onJoin={enter}
            onBack={() => {
              setInfo(null);
              setProblem(null);
              setTyped('');
            }}
          />
        ) : (
          <CodeStep initial={typed} busy={busy} error={error} onCode={find} />
        )}
      </main>
    </div>
  );
}
