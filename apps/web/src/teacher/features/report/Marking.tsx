import type { Response } from '@shared/api/types/Response';
import type { SessionReport } from '@shared/api/types/SessionReport';
import { QuestionText } from '@shared/ui/QuestionText';
import { toast } from '@shared/ui/Toast';
import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { formatNumber } from '../../app/format';
import { t } from '../../i18n';
import { NumberInput } from '../editor/NumberInput';
import { answerText } from '../run/answerText';
import { markingQueue } from './queue';

interface Props {
  report: SessionReport;
  onMarked: (response: Response) => void;
}

export function Marking({ report, onMarked }: Props) {
  const queue = markingQueue(report);
  const [at, setAt] = useState(0);
  const [points, setPoints] = useState<number | null>(null);
  const [comment, setComment] = useState('');
  const commentBox = useRef<HTMLTextAreaElement>(null);
  const saving = useRef(false);
  const index = Math.min(at, Math.max(0, queue.length - 1));
  const current = queue[index];
  const key = current && `${current.participant_id}:${current.question_id}`;
  const question = report.questions.find((q) => q.question.id === current?.question_id)?.question;
  const who = report.rows.find((r) => r.id === current?.participant_id);
  const max = current?.grade.max_points ?? 0;

  useEffect(() => {
    setPoints(null);
    setComment(current?.comment ?? '');
  }, [key]);

  const save = async (value: number) => {
    if (!current || saving.current) return;
    saving.current = true;
    try {
      const marked = await api.grade(report.session.id, {
        participant_id: current.participant_id,
        question_id: current.question_id,
        points: Math.min(max, Math.max(0, value)),
        comment: comment.trim(),
      });
      onMarked(marked);
      toast({ text: t('mark.saved', { points: formatNumber(marked.grade.points), max }) });
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
    saving.current = false;
  };

  const onKey = useRef<(event: KeyboardEvent) => void>(() => {});
  onKey.current = (event) => {
    const target = event.target as HTMLElement;
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (target.closest('input, textarea, select, dialog')) return;
    const pressed = event.key.toLowerCase();
    const digit = /^[0-9]$/.test(pressed) ? Number(pressed) : null;
    if (pressed === 'f') save(max);
    else if (pressed === 'h') save(max / 2);
    else if (digit !== null && digit <= max) save(digit);
    else if (pressed === 'c') commentBox.current?.focus();
    else if (pressed === 'arrowright') setAt(Math.min(queue.length - 1, index + 1));
    else if (pressed === 'arrowleft') setAt(Math.max(0, index - 1));
    else return;
    event.preventDefault();
  };
  useEffect(() => {
    const listen = (event: KeyboardEvent) => onKey.current(event);
    addEventListener('keydown', listen);
    return () => removeEventListener('keydown', listen);
  }, []);

  if (!current || !question) return <p class="status-line">{t('mark.done')}</p>;

  return (
    <div class="marking stack">
      <p class="muted">{t('mark.position', { n: index + 1, total: queue.length })}</p>
      <div class="marking__question">
        <QuestionText text={question.prompt} />
      </div>
      {question.type === 'open_text' && question.guidance && (
        <p class="muted" dir="auto">
          {t('mark.guidance')}: {question.guidance}
        </p>
      )}
      <blockquote class="marking__answer">
        <p dir="auto">{answerText(question, current.answer)}</p>
        <footer class="muted" dir="auto">
          {who?.name}
        </footer>
      </blockquote>
      <div class="row">
        <button type="button" class="btn" onClick={() => save(max)}>
          {t('mark.full')}
        </button>
        <button type="button" class="btn" onClick={() => save(max / 2)}>
          {t('mark.half')}
        </button>
        <button type="button" class="btn" onClick={() => save(0)}>
          {t('mark.zero')}
        </button>
      </div>
      <form
        class="row marking__points"
        onSubmit={(e) => {
          e.preventDefault();
          if (points !== null) save(points);
        }}
      >
        {/* biome-ignore lint/a11y/noLabelWithoutControl: NumberInput renders the input. */}
        <label class="row">
          {t('mark.points', { max })}
          <NumberInput key={key} value={points ?? 0} onCommit={setPoints} />
        </label>
        <button type="submit" class="btn btn--primary" disabled={points === null}>
          {t('mark.save')}
        </button>
      </form>
      <label class="field">
        <span class="label">{t('mark.comment')}</span>
        <textarea
          ref={commentBox}
          class="input"
          dir="auto"
          rows={2}
          value={comment}
          onInput={(e) => setComment(e.currentTarget.value)}
          onKeyDown={(e) => e.key === 'Escape' && e.currentTarget.blur()}
        />
      </label>
      <div class="row">
        <button type="button" class="btn" disabled={index === 0} onClick={() => setAt(index - 1)}>
          {t('mark.previous')}
        </button>
        <button
          type="button"
          class="btn"
          disabled={index >= queue.length - 1}
          onClick={() => setAt(index + 1)}
        >
          {t('mark.next')}
        </button>
      </div>
      <p class="muted hint-small">{t('mark.keys')}</p>
    </div>
  );
}
