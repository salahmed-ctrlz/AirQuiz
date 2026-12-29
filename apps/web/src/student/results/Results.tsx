import type { ParticipantResult } from '@shared/api/types/ParticipantResult';
import type { ResultItem } from '@shared/api/types/ResultItem';
import type { Verdict } from '@shared/api/types/Verdict';
import { Bubble, type BubbleState } from '@shared/ui/Bubble';
import { Picture } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { type MessageKey, t } from '../i18n';
import type { Play } from '../state/play';
import { num } from '../ui/format';
import { Shell } from '../ui/Shell';
import { AnswerReview } from './AnswerReview';
import './results.css';

const VERDICTS: Record<Verdict, { state: BubbleState; label: MessageKey }> = {
  correct: { state: 'correct', label: 'results.correct' },
  partial: { state: 'partial', label: 'results.partial' },
  incorrect: { state: 'incorrect', label: 'results.incorrect' },
  pending: { state: 'pending', label: 'results.pendingOne' },
  ungraded: { state: 'filled', label: 'results.ungraded' },
  blank: { state: 'empty', label: 'results.blank' },
};

interface Props {
  play: Play;
  result: ParticipantResult;
  onLeave(): void;
}

export function Results({ play, result, onLeave }: Props) {
  const points = num(result.points);
  const max = num(result.max_points);
  return (
    <Shell title={<span dir="auto">{play.state.value?.title}</span>} link={play.link.value}>
      <div class="results">
        <h1>{t('results.title')}</h1>
        <p class="results__score figures" aria-hidden="true">
          {points} / {max}
        </p>
        <p class="results__sentence">
          {result.percent === null
            ? t('results.scorePlain', { points, max })
            : t('results.score', { points, max, percent: num(Math.round(result.percent)) })}
        </p>
        {result.passed !== null && (
          <p class={result.passed ? 'results__pass' : 'results__fail'}>
            {t(result.passed ? 'results.passed' : 'results.failed')}
          </p>
        )}
        {result.pending > 0 && (
          <p class="notice">{t('results.pending', { count: result.pending })}</p>
        )}

        {result.items.length > 0 && (
          <ol class="results__list">
            {result.items.map((item, i) => (
              <Item key={item.question.id} item={item} number={i + 1} />
            ))}
          </ol>
        )}

        <button type="button" class="btn" onClick={onLeave}>
          {t('other.quiz')}
        </button>
      </div>
    </Shell>
  );
}

function Item({ item, number }: { item: ResultItem; number: number }) {
  const verdict = VERDICTS[item.grade.verdict];
  return (
    <li class="result">
      <header class="result__head">
        <Bubble state={verdict.state} />
        <h2>{t('results.question', { n: number })}</h2>
        <p class="result__verdict">
          <strong>{t(verdict.label)}</strong>
          {item.grade.max_points > 0 && (
            <span>
              {t('results.points', {
                count: item.grade.max_points,
                points: num(item.grade.points),
                max: num(item.grade.max_points),
              })}
            </span>
          )}
        </p>
      </header>
      <div class="result__prompt">
        <QuestionText text={item.question.prompt} />
      </div>
      {item.question.image && (
        <Picture
          image={item.question.image}
          retryLabel={t('picture.retry')}
          zoom={{ open: t('picture.open'), close: t('picture.close') }}
        />
      )}
      <AnswerReview item={item} />
      {item.explanation && (
        <div class="result__note">
          <h3>{t('results.why')}</h3>
          <QuestionText text={item.explanation} />
        </div>
      )}
      {item.comment && (
        <div class="result__note">
          <h3>{t('results.comment')}</h3>
          <QuestionText text={item.comment} />
        </div>
      )}
    </li>
  );
}
