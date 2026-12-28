import { t } from '../i18n';
import { describe, type Mark, SheetCircle } from './Navigator';

interface Props {
  marks: Mark[];
  onGo?(index: number): void;
}

/** What is still open, listed by number, before the student submits. */
export function Review({ marks, onGo }: Props) {
  const groups = [
    { key: 'review.blank', include: (m: Mark) => m.status === 'blank' },
    { key: 'review.partial', include: (m: Mark) => m.status === 'partial' },
    { key: 'review.flagged', include: (m: Mark) => m.flagged },
  ] as const;
  const complete = marks.every((m) => m.status === 'answered');

  return (
    <div class="review">
      <h1 tabIndex={-1}>{t('review.title')}</h1>
      <p>
        {complete
          ? t('review.all')
          : t('sheet.summary', {
              done: marks.filter((m) => m.status === 'answered').length,
              total: marks.length,
            })}
      </p>
      {groups.map((group) => {
        const found = marks.flatMap((mark, i) => (group.include(mark) ? [{ mark, i }] : []));
        if (found.length === 0) return null;
        return (
          <section key={group.key}>
            <h2>{t(group.key, { count: found.length })}</h2>
            <ul class="sheet">
              {found.map(({ mark, i }) => (
                <li key={mark.id}>
                  {onGo ? (
                    <button
                      type="button"
                      aria-label={`${t('review.go', { n: i + 1 })}. ${describe(mark, i)}`}
                      onClick={() => onGo(i)}
                    >
                      <SheetCircle mark={mark} index={i} current={false} />
                    </button>
                  ) : (
                    <span class="sheet__still">
                      <span class="sr-only">{describe(mark, i)}</span>
                      <SheetCircle mark={mark} index={i} current={false} />
                    </span>
                  )}
                </li>
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}
