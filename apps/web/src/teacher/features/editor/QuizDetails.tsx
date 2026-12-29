import type { Issue } from '@shared/api/types/Issue';
import type { Quiz } from '@shared/api/types/Quiz';
import { Field } from '@shared/ui/Field';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';
import { issueAt } from './issues';
import type { Edit } from './useEditor';

const parseTags = (text: string) =>
  text
    .split(/[,،]/)
    .map((tag) => tag.trim())
    .filter(Boolean);

export function QuizDetails(props: { quiz: Quiz; issues: Issue[]; edit: Edit }) {
  const { quiz, edit, issues } = props;
  // The raw text is kept while typing, or a trailing comma would vanish.
  const [tags, setTags] = useState<string | null>(null);
  return (
    <details class="quiz-details">
      <summary>{t('editor.details')}</summary>
      <div class="stack">
        <Field label={t('editor.description')} error={issueAt(issues, 'description')}>
          {(ids) => (
            <textarea
              {...ids}
              class="input"
              dir="auto"
              rows={2}
              value={quiz.description}
              onInput={(e) => {
                const description = e.currentTarget.value;
                edit((q) => ({ ...q, description }), 'description');
              }}
            />
          )}
        </Field>
        <Field label={t('editor.tags')} hint={t('editor.tagsHint')} error={issueAt(issues, 'tags')}>
          {(ids) => (
            <input
              {...ids}
              class="input"
              dir="auto"
              value={tags ?? quiz.tags.join(', ')}
              onInput={(e) => {
                setTags(e.currentTarget.value);
                const next = parseTags(e.currentTarget.value);
                edit((q) => ({ ...q, tags: next }), 'tags');
              }}
              onBlur={() => setTags(null)}
            />
          )}
        </Field>
      </div>
    </details>
  );
}
