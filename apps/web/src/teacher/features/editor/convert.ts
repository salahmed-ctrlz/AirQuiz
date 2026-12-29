import type { Choice } from '@shared/api/types/Choice';
import type { Question } from '@shared/api/types/Question';
import type { QuestionKind } from '@shared/api/types/QuestionKind';
import { blankKind, type KindName, newChoice, newId } from './model';

interface Carried {
  /** Option-like entries, in order. */
  choices: Choice[];
  correct: string[];
  /** Text answers, for the kinds typed rather than picked. */
  accepted: string[];
}

function carry(q: QuestionKind): Carried {
  const none: Carried = { choices: [], correct: [], accepted: [] };
  const textsOf = (choices: Choice[], ids: string[]) =>
    choices.filter((c) => ids.includes(c.id) && c.text).map((c) => c.text);
  switch (q.type) {
    case 'single_choice':
      return {
        choices: q.options,
        correct: q.correct ? [q.correct] : [],
        accepted: textsOf(q.options, [q.correct]),
      };
    case 'multiple_choice':
      return { choices: q.options, correct: q.correct, accepted: textsOf(q.options, q.correct) };
    case 'poll':
      return { ...none, choices: q.options };
    case 'ordering':
      return { ...none, choices: q.items };
    case 'matching':
      return { ...none, choices: q.pairs.map((p) => p.left) };
    case 'short_answer': {
      const accepted = q.accepted.filter(Boolean);
      const choices = accepted.map((text) => newChoice(text));
      return { choices, correct: choices.map((c) => c.id), accepted };
    }
    case 'numeric': {
      const text = String(q.value);
      const choice = newChoice(text);
      return { choices: [choice], correct: [choice.id], accepted: [text] };
    }
    default:
      return none;
  }
}

function padded(choices: Choice[], least: number): Choice[] {
  const out = [...choices];
  while (out.length < least) out.push(newChoice());
  return out;
}

function build(kind: KindName, from: Carried, previous: QuestionKind): QuestionKind {
  const blank = blankKind(kind);
  const options = padded(from.choices, 2);
  switch (blank.type) {
    case 'single_choice':
      return { ...blank, options, correct: from.correct[0] ?? '' };
    case 'multiple_choice':
      return { ...blank, options, correct: from.correct };
    case 'poll':
      return { ...blank, options, multiple: previous.type === 'multiple_choice' };
    case 'ordering':
      return { ...blank, items: padded(from.choices, 3) };
    case 'matching': {
      const lefts = padded(from.choices, 2);
      return {
        ...blank,
        pairs: lefts.map((left) => ({ left, right: { id: newId(), text: '', image: null } })),
      };
    }
    case 'short_answer':
      return { ...blank, accepted: from.accepted.length ? from.accepted : [''] };
    case 'numeric': {
      const value = Number(from.accepted[0]?.trim().replace(',', '.'));
      return { ...blank, value: Number.isFinite(value) ? value : 0 };
    }
    default:
      return blank;
  }
}

/** Changes the kind of a question, keeping whatever still makes sense in the new one. */
export function changeKind(question: Question, kind: KindName): Question {
  if (question.type === kind) return question;
  const { id, prompt, image, points, explanation, tags, time_limit_s } = question;
  return {
    id,
    prompt,
    image,
    explanation,
    tags,
    time_limit_s,
    points: kind === 'poll' ? 0 : question.type === 'poll' ? 1 : points,
    ...build(kind, carry(question), question),
  };
}
