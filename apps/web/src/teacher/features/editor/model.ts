import type { Choice } from '@shared/api/types/Choice';
import type { Question } from '@shared/api/types/Question';
import type { QuestionKind } from '@shared/api/types/QuestionKind';
import type { Quiz } from '@shared/api/types/Quiz';

export type KindName = QuestionKind['type'];

export const KINDS: KindName[] = [
  'single_choice',
  'multiple_choice',
  'true_false',
  'short_answer',
  'numeric',
  'ordering',
  'matching',
  'open_text',
  'poll',
];

/** 128 random bits. `crypto.randomUUID` is missing on plain http, `getRandomValues` is not. */
export function newId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(12));
  return [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
}

export const newChoice = (text = ''): Choice => ({ id: newId(), text, image: null });
export const newPair = () => ({ left: newChoice(), right: newChoice() });

export function blankKind(kind: KindName): QuestionKind {
  switch (kind) {
    case 'single_choice':
      return { type: kind, options: [newChoice(), newChoice()], correct: '' };
    case 'multiple_choice':
      return {
        type: kind,
        options: [newChoice(), newChoice()],
        correct: [],
        partial_credit: false,
      };
    case 'true_false':
      return { type: kind, correct: true };
    case 'short_answer':
      return { type: kind, accepted: [''], case_sensitive: false, accent_sensitive: false };
    case 'numeric':
      return { type: kind, value: 0, tolerance: 0, unit: '' };
    case 'ordering':
      return { type: kind, items: [newChoice(), newChoice(), newChoice()], partial_credit: false };
    case 'matching':
      return { type: kind, pairs: [newPair(), newPair()], partial_credit: false };
    case 'open_text':
      return { type: kind, max_chars: 1000, guidance: '' };
    case 'poll':
      return { type: kind, options: [newChoice(), newChoice()], multiple: false };
  }
}

export function blankQuestion(kind: KindName = 'single_choice'): Question {
  return {
    id: newId(),
    prompt: '',
    image: null,
    points: kind === 'poll' ? 0 : 1,
    explanation: '',
    tags: [],
    time_limit_s: null,
    ...blankKind(kind),
  };
}

export function blankQuiz(): Quiz {
  return {
    id: 'new',
    title: '',
    description: '',
    tags: [],
    questions: [blankQuestion()],
    created_at: 0,
    updated_at: 0,
  };
}

/** A copy that shares no ids with the original. */
export function copyQuestion(question: Question): Question {
  const ids = new Map<string, string>();
  const fresh = (choice: Choice): Choice => {
    const id = newId();
    ids.set(choice.id, id);
    return { ...choice, id };
  };
  const mapped = (id: string) => ids.get(id) ?? '';
  const copy = { ...question, id: newId() };
  if (copy.type === 'single_choice') {
    const options = copy.options.map(fresh);
    return { ...copy, options, correct: mapped(copy.correct) };
  }
  if (copy.type === 'multiple_choice') {
    const options = copy.options.map(fresh);
    return { ...copy, options, correct: copy.correct.map(mapped) };
  }
  if (copy.type === 'poll') return { ...copy, options: copy.options.map(fresh) };
  if (copy.type === 'ordering') return { ...copy, items: copy.items.map(fresh) };
  if (copy.type === 'matching') {
    const pairs = copy.pairs.map((p) => ({ left: fresh(p.left), right: fresh(p.right) }));
    return { ...copy, pairs };
  }
  return copy;
}
