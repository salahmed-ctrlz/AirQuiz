import type { Question } from '@shared/api/types/Question';
import { letterFor } from '@shared/lib/letters';
import { Bubble } from '@shared/ui/Bubble';
import { Dialog } from '@shared/ui/Dialog';
import { Picture } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';

interface ChoiceListProps {
  prompt: string;
  items: { id: string; text: string; image?: Question['image'] }[];
  picked: string[];
  choose: (id: string) => void;
}

function ChoiceList({ prompt, items, picked, choose }: ChoiceListProps) {
  return (
    <ul class="preview__options">
      {items.map((item, i) => (
        <li key={item.id}>
          <button
            type="button"
            aria-pressed={picked.includes(item.id)}
            onClick={() => choose(item.id)}
          >
            <Bubble state={picked.includes(item.id) ? 'filled' : 'empty'}>
              {letterFor(i, prompt)}
            </Bubble>
            <span>
              <QuestionText text={item.text} phrasing />
              {item.image && <Picture image={item.image} retryLabel={t('preview.retry')} />}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}

/** Picking works, so a teacher can try the question as a student would. */
function Answers({ question }: { question: Question }) {
  const [picked, setPicked] = useState<string[]>([]);
  const several =
    question.type === 'multiple_choice' || (question.type === 'poll' && question.multiple);
  const choose = (id: string) =>
    setPicked((now) =>
      several ? (now.includes(id) ? now.filter((p) => p !== id) : [...now, id]) : [id],
    );
  const list = (items: ChoiceListProps['items']) => (
    <ChoiceList prompt={question.prompt} items={items} picked={picked} choose={choose} />
  );

  if (question.type === 'true_false') {
    return list([
      { id: 't', text: t('editor.true') },
      { id: 'f', text: t('editor.false') },
    ]);
  }
  if (question.type === 'short_answer' || question.type === 'numeric') {
    return (
      <div class="row">
        <input class="input preview__input" aria-label={t('preview.answer')} dir="auto" />
        {question.type === 'numeric' && <span dir="auto">{question.unit}</span>}
      </div>
    );
  }
  if (question.type === 'open_text') {
    return (
      <textarea
        class="input"
        rows={4}
        dir="auto"
        maxLength={question.max_chars}
        aria-label={t('preview.answer')}
      />
    );
  }
  if (question.type === 'matching') {
    return (
      <ul class="preview__pairs">
        {question.pairs.map((pair) => (
          <li key={pair.left.id}>
            <span dir="auto">{pair.left.text}</span>
            <select class="input" aria-label={pair.left.text}>
              <option />
              {[...question.pairs].reverse().map((p) => (
                <option key={p.right.id}>{p.right.text}</option>
              ))}
            </select>
          </li>
        ))}
      </ul>
    );
  }
  if (question.type === 'ordering') {
    return list([...question.items].reverse());
  }
  return list(question.options);
}

export function Preview(props: { questions: Question[]; start: number; onClose: () => void }) {
  const [at, setAt] = useState(props.start);
  const question = props.questions[at];
  if (!question) return null;
  return (
    <Dialog
      title={t('preview.title', { n: at + 1 })}
      closeLabel={t('common.close')}
      onClose={props.onClose}
      actions={
        <>
          <button type="button" class="btn" disabled={at === 0} onClick={() => setAt(at - 1)}>
            {t('preview.previous')}
          </button>
          <button
            type="button"
            class="btn"
            disabled={at === props.questions.length - 1}
            onClick={() => setAt(at + 1)}
          >
            {t('preview.next')}
          </button>
        </>
      }
    >
      <div class="preview stack">
        <p class="muted">{t('common.points', { count: question.points })}</p>
        <QuestionText text={question.prompt || t('editor.untitled')} />
        {question.image && <Picture image={question.image} retryLabel={t('preview.retry')} />}
        <Answers key={question.id} question={question} />
        <p class="muted hint-small">{t('preview.note')}</p>
      </div>
    </Dialog>
  );
}
