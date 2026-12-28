import type { Question } from '@shared/api/types/Question';
import type { Quiz } from '@shared/api/types/Quiz';
import { t } from '../../i18n';
import { newId } from '../editor/model';

/** A starting point that shows several kinds of question at once. */
export function sampleQuiz(): Quiz {
  const option = (text: string) => ({ id: newId(), text, image: null });
  const base = (prompt: string): Omit<Question, 'type'> => ({
    id: newId(),
    prompt,
    image: null,
    points: 1,
    explanation: '',
    tags: [],
    time_limit_s: null,
  });
  const planets = [option('Mars'), option('Venus'), option('Jupiter'), option('Mercury')];
  const primes = [option('2'), option('9'), option('11'), option('15')];
  const steps = [
    option(t('sample.water.evaporate')),
    option(t('sample.water.condense')),
    option(t('sample.water.rain')),
  ];
  return {
    id: '',
    title: t('sample.title'),
    description: t('sample.description'),
    tags: [],
    created_at: 0,
    updated_at: 0,
    questions: [
      {
        ...base(t('sample.planet')),
        type: 'single_choice',
        options: planets,
        correct: planets[2]?.id ?? '',
      },
      {
        ...base(t('sample.primes')),
        type: 'multiple_choice',
        options: primes,
        correct: [primes[0]?.id ?? '', primes[2]?.id ?? ''],
        partial_credit: true,
      },
      { ...base(t('sample.sound')), type: 'true_false', correct: false },
      { ...base(t('sample.angles')), type: 'numeric', value: 180, tolerance: 0, unit: '°' },
      { ...base(t('sample.water')), type: 'ordering', items: steps, partial_credit: true },
    ],
  };
}
