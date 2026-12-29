import type { SessionDetail } from '@shared/api/types/SessionDetail';
import type { SheetRow } from '@shared/api/types/SheetRow';
import { confirm } from '@shared/ui/Confirm';
import { Dialog } from '@shared/ui/Dialog';
import { QuestionText } from '@shared/ui/QuestionText';
import { formatDuration } from '@shared/lib/clock';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';
import { actOn } from './actions';
import { answerText, solutionText } from './answerText';
import { dotState } from './Dot';

interface Props {
  detail: SessionDetail;
  row: SheetRow;
  reveal: boolean;
  onClose: () => void;
}

function Answers({ detail, row, reveal }: Omit<Props, 'onClose'>) {
  // The sheet only carries verdicts; the words come from the report.
  const load = useLoad(
    () => api.report(detail.session.id),
    `${row.id}:${row.answered}:${row.points}`,
  );
  const byId = new Map(detail.questions.map((q) => [q.id, q]));
  const given = new Map(
    load.data?.responses
      .filter((r) => r.participant_id === row.id)
      .map((r) => [r.question_id, r]),
  );
  return (
    <ol class="person__answers">
      {row.cells.map((cell, index) => {
        const question = byId.get(cell.question_id);
        if (!question) return null;
        const response = given.get(cell.question_id);
        const solution = reveal ? solutionText(question) : null;
        return (
          <li key={cell.question_id}>
            <i class="mini-dot" data-s={dotState(cell.verdict, reveal)} />
            <div>
              <div class="person__prompt">
                {index + 1}. <QuestionText text={question.prompt} phrasing />
              </div>
              <p dir="auto">
                {response
                  ? answerText(question, response.answer)
                  : cell.verdict === 'blank'
                    ? t('person.blank')
                    : t('common.loading')}
              </p>
              {reveal && <p class="muted hint-small">{t(`verdict.${cell.verdict}`)}</p>}
              {solution && cell.verdict !== 'correct' && (
                <p class="muted hint-small" dir="auto">
                  {t('person.correctAnswer', { answer: solution })}
                </p>
              )}
            </div>
          </li>
        );
      })}
    </ol>
  );
}

export function ParticipantPanel({ detail, row, reveal, onClose }: Props) {
  const { session } = detail;
  const [name, setName] = useState<string | null>(null);
  const done = session.status === 'ended';

  const rename = async (event: Event) => {
    event.preventDefault();
    const next = (name ?? '').trim();
    if (next && next !== row.name) await actOn(session.id, row.id, { action: 'rename', name: next });
    setName(null);
  };
  const remove = async () => {
    const ok = await confirm({
      title: t('person.removeTitle', { name: row.name }),
      body: t('person.removeBody', { count: row.answered }),
      confirmLabel: t('person.remove'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (!ok) return;
    await actOn(session.id, row.id, { action: 'remove' });
    onClose();
  };

  return (
    <Dialog title={row.name} closeLabel={t('common.close')} onClose={onClose} variant="sheet">
      <div class="stack person">
        <div>
          {Object.entries(row.fields).map(([id, value]) => (
            <p key={id}>
              {session.settings.join_fields.find((f) => f.id === id)?.label}:{' '}
              <span dir="auto">{value}</span>
            </p>
          ))}
          <p>
            {t(`person.status.${row.status}`)}
            {', '}
            {row.online ? t('person.online') : t('person.offline')}
          </p>
          <p>{t('run.row.progress', { answered: row.answered, assigned: row.assigned })}</p>
          {reveal && (
            <p class="figures-inline">
              {t('run.score')}: <span class="figures">{`${row.points}/${row.max_points}`}</span>
            </p>
          )}
          {row.focus_losses > 0 && (
            <p>
              {t('person.away', { count: row.focus_losses, time: formatDuration(row.away_ms) })}
            </p>
          )}
          {row.extra_minutes > 0 && <p>{t('person.extra', { count: row.extra_minutes })}</p>}
        </div>

        {name === null ? (
          <div class="row">
            {session.settings.mode === 'exam' && !done && row.status !== 'submitted' && (
              <>
                <button
                  type="button"
                  class="btn"
                  onClick={() => actOn(session.id, row.id, { action: 'add_time', minutes: 5 })}
                >
                  {t('person.addTime')}
                </button>
                {row.status === 'working' && (
                  <button
                    type="button"
                    class="btn"
                    onClick={() => actOn(session.id, row.id, { action: 'force_submit' })}
                  >
                    {t('person.submit')}
                  </button>
                )}
              </>
            )}
            {row.status === 'submitted' && !done && (
              <button
                type="button"
                class="btn"
                onClick={() => actOn(session.id, row.id, { action: 'unsubmit' })}
              >
                {t('person.reopen')}
              </button>
            )}
            <button type="button" class="btn" onClick={() => setName(row.name)}>
              {t('common.rename')}
            </button>
            <button type="button" class="btn btn--danger" onClick={remove}>
              {t('person.remove')}
            </button>
          </div>
        ) : (
          <form class="row" onSubmit={rename}>
            <input
              class="input person__name"
              dir="auto"
              aria-label={t('person.newName')}
              value={name}
              required
              // biome-ignore lint/a11y/noAutofocus: the field appears because the teacher asked for it
              autoFocus
              onInput={(e) => setName(e.currentTarget.value)}
            />
            <button type="submit" class="btn btn--primary">
              {t('common.save')}
            </button>
            <button type="button" class="btn" onClick={() => setName(null)}>
              {t('common.cancel')}
            </button>
          </form>
        )}

        <h3>{t('person.answers')}</h3>
        <Answers detail={detail} row={row} reveal={reveal} />
      </div>
    </Dialog>
  );
}
