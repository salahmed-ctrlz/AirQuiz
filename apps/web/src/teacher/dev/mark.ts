import type { Answer } from '@shared/api/types/Answer';
import type { Grade } from '@shared/api/types/Grade';
import type { Question } from '@shared/api/types/Question';
import { type Random, shuffled } from './random';

/** A plausible answer, right about `skill` of the time, and how it would be marked. */
export function fakeAnswer(question: Question, skill: number, random: Random): [Answer, Grade] {
  const right = random() < skill;
  const max = question.points;
  const grade = (ok: boolean): Grade => ({
    verdict: ok ? 'correct' : 'incorrect',
    points: ok ? max : 0,
    max_points: max,
  });
  const any = <T>(items: T[]) => items[Math.floor(random() * items.length)] as T;
  switch (question.type) {
    case 'single_choice': {
      const wrong = question.options.filter((o) => o.id !== question.correct);
      const id = right ? question.correct : any(wrong).id;
      return [{ type: 'choice', id }, grade(right)];
    }
    case 'multiple_choice': {
      if (right) return [{ type: 'choices', ids: question.correct }, grade(true)];
      const half = random() < 0.5;
      const ids = half ? question.correct.slice(0, 1) : [any(question.options).id];
      return [
        { type: 'choices', ids },
        half ? { verdict: 'partial', points: max / 2, max_points: max } : grade(false),
      ];
    }
    case 'true_false':
      return [{ type: 'bool', value: right ? question.correct : !question.correct }, grade(right)];
    case 'short_answer':
      return [
        { type: 'text', value: right ? (question.accepted[0] ?? '') : any(['oxygen', 'water']) },
        grade(right),
      ];
    case 'numeric':
      return [{ type: 'number', value: right ? question.value : any([5, 500, 80]) }, grade(right)];
    case 'ordering': {
      const ids = question.items.map((i) => i.id);
      return [{ type: 'order', ids: right ? ids : shuffled(ids, random) }, grade(right)];
    }
    case 'matching': {
      const rights = question.pairs.map((p) => p.right.id);
      const given = right ? rights : shuffled(rights, random);
      return [
        { type: 'pairs', pairs: question.pairs.map((p, i) => [p.left.id, given[i] ?? '']) },
        grade(right),
      ];
    }
    case 'open_text':
      return [
        {
          type: 'text',
          value: any([
            'Its biconcave shape gives more surface, so oxygen diffuses in faster.',
            'Because it is small and round, there is a lot of membrane for the amount inside, and oxygen has a short way to travel to the centre.',
            'So it can carry more oxygen.',
          ]),
        },
        { verdict: 'pending', points: 0, max_points: max },
      ];
    case 'poll':
      return [
        { type: 'choice', id: any(question.options).id },
        { verdict: 'ungraded', points: 0, max_points: 0 },
      ];
  }
}
