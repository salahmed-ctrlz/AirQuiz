import type { Issue } from '@shared/api/types/Issue';
import type { Question } from '@shared/api/types/Question';
import { Bubble } from '@shared/ui/Bubble';
import { IconGrip, IconMore, IconPlus } from '@shared/ui/icons';
import { Menu } from '@shared/ui/Menu';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';
import { hasIssueUnder } from './issues';

export interface ListActions {
  select: (index: number) => void;
  move: (from: number, to: number) => void;
  duplicate: (index: number) => void;
  remove: (index: number) => void;
  add: () => void;
}

interface Props {
  questions: Question[];
  selected: number;
  issues: Issue[];
  actions: ListActions;
}

export function QuestionList({ questions, selected, issues, actions }: Props) {
  const [dragging, setDragging] = useState<number | null>(null);
  const [over, setOver] = useState<number | null>(null);

  const drop = () => {
    if (dragging !== null && over !== null) actions.move(dragging, over);
    setDragging(null);
    setOver(null);
  };

  return (
    <div class="question-list">
      <ol>
        {questions.map((question, index) => {
          const broken = hasIssueUnder(issues, `questions.${index}`);
          return (
            <li
              key={question.id}
              class="question-item"
              data-selected={index === selected}
              data-over={over === index && dragging !== index ? 'true' : undefined}
              draggable
              onDragStart={(e) => {
                setDragging(index);
                // Firefox starts no drag without data.
                e.dataTransfer?.setData('text/plain', question.prompt);
              }}
              onDragOver={(e) => {
                if (dragging === null) return;
                e.preventDefault();
                setOver(index);
              }}
              onDrop={(e) => {
                e.preventDefault();
                drop();
              }}
              onDragEnd={() => {
                setDragging(null);
                setOver(null);
              }}
            >
              <span class="question-item__grip">
                <IconGrip size={16} />
              </span>
              <button
                type="button"
                class="question-item__main"
                aria-current={index === selected ? 'true' : undefined}
                onClick={() => actions.select(index)}
              >
                <Bubble state={question.prompt.trim() ? 'filled' : 'empty'}>{index + 1}</Bubble>
                <span class="question-item__text">
                  <span class="question-item__prompt" dir="auto">
                    {question.prompt.trim() || t('editor.untitled')}
                  </span>
                  <span class="question-item__kind">
                    {t(`kind.${question.type}`)}
                    {broken && (
                      <strong class="question-item__broken">{t('editor.incomplete')}</strong>
                    )}
                  </span>
                </span>
              </button>
              <Menu
                label={t('common.more', { name: t('editor.question', { n: index + 1 }) })}
                items={[
                  ...(index > 0
                    ? [{ label: t('editor.moveUp'), run: () => actions.move(index, index - 1) }]
                    : []),
                  ...(index < questions.length - 1
                    ? [{ label: t('editor.moveDown'), run: () => actions.move(index, index + 1) }]
                    : []),
                  { label: t('editor.duplicate'), run: () => actions.duplicate(index) },
                  {
                    label: t('editor.deleteQuestion'),
                    danger: true,
                    run: () => actions.remove(index),
                  },
                ]}
              >
                <IconMore />
              </Menu>
            </li>
          );
        })}
      </ol>
      <button type="button" class="btn btn--wide" onClick={actions.add}>
        <IconPlus />
        {t('editor.addQuestion')}
      </button>
      <p class="muted hint-small shortcuts">{t('editor.shortcuts')}</p>
    </div>
  );
}
