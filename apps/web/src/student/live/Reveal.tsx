import type { Grade } from '@shared/api/types/Grade';
import type { LiveReveal } from '@shared/api/types/LiveReveal';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { letterFor } from '@shared/lib/letters';
import { Bubble } from '@shared/ui/Bubble';
import { QuestionText } from '@shared/ui/QuestionText';
import { OptionContent } from '../answers/OptionContent';
import { t } from '../i18n';
import { num } from '../ui/format';

function outcome(grade: Grade | null): { text: string; tone: string } {
  if (!grade || grade.verdict === 'blank') return { text: t('live.blank'), tone: '' };
  const points = t('exam.points', { count: grade.points });
  switch (grade.verdict) {
    case 'correct':
      return { text: t('live.gotIt', { points }), tone: 'live__right' };
    case 'partial':
      return { text: t('live.partly', { points }), tone: 'live__right' };
    case 'incorrect':
      return { text: t('live.missed'), tone: 'live__wrong' };
    case 'pending':
      return { text: t('live.pending'), tone: '' };
    default:
      return { text: t('live.polled'), tone: '' };
  }
}

/** The right answer, how the class split, and how this student did. */
export function Reveal({ question, reveal }: { question: PaperQuestion; reveal: LiveReveal }) {
  const options = 'options' in question ? question.options : [];
  const { text, tone } = outcome(reveal.your_grade);
  const most = Math.max(1, ...reveal.distribution.map((d) => d.count));
  return (
    <div class="reveal">
      <p class={`reveal__outcome ${tone}`} role="status">
        {text}
      </p>
      {reveal.solution.text && !reveal.distribution.some((row) => row.correct) && (
        <p dir="auto">{t('live.answer', { text: reveal.solution.text })}</p>
      )}
      {reveal.distribution.length > 0 && (
        <section>
          <h2>{t('live.results')}</h2>
          <ul class="bars">
            {reveal.distribution.map((row) => {
              const at = options.findIndex((o) => o.id === row.key);
              const option = options[at];
              return (
                <li key={row.key} class={row.correct ? 'bars__row bars__row--right' : 'bars__row'}>
                  <span class="bars__label">
                    {option && <Bubble>{letterFor(at, question.prompt)}</Bubble>}
                    {option ? (
                      <OptionContent choice={option} />
                    ) : (
                      <QuestionText text={row.label} phrasing />
                    )}
                    {row.correct && <strong> {t('results.right')}</strong>}
                  </span>
                  <span class="bars__count">
                    <span class="figures">{num(row.count)}</span>
                    <span class="sr-only"> {t('live.people', { count: row.count })}</span>
                  </span>
                  <span class="bars__track" aria-hidden="true">
                    <span style={{ width: `${(100 * row.count) / most}%` }} />
                  </span>
                </li>
              );
            })}
          </ul>
        </section>
      )}
      {reveal.explanation && (
        <section>
          <h2>{t('results.why')}</h2>
          <QuestionText text={reveal.explanation} />
        </section>
      )}
    </div>
  );
}
