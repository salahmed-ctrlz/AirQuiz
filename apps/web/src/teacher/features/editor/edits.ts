import type { Question } from '@shared/api/types/Question';
import type { Quiz } from '@shared/api/types/Quiz';

/** Whole-quiz changes, kept pure so undo can hold on to every earlier version. */

export function setQuestion(quiz: Quiz, index: number, question: Question): Quiz {
  return { ...quiz, questions: quiz.questions.map((q, i) => (i === index ? question : q)) };
}

export function insertQuestion(quiz: Quiz, at: number, question: Question): Quiz {
  const questions = [...quiz.questions];
  questions.splice(at, 0, question);
  return { ...quiz, questions };
}

export function removeQuestion(quiz: Quiz, index: number): Quiz {
  return { ...quiz, questions: quiz.questions.filter((_, i) => i !== index) };
}

export function moveItem<T>(items: T[], from: number, to: number): T[] {
  const target = Math.max(0, Math.min(items.length - 1, to));
  if (from === target || from < 0 || from >= items.length) return items;
  const next = [...items];
  next.splice(target, 0, ...next.splice(from, 1));
  return next;
}

export function moveQuestion(quiz: Quiz, from: number, to: number): Quiz {
  const questions = moveItem(quiz.questions, from, to);
  return questions === quiz.questions ? quiz : { ...quiz, questions };
}

/**
 * Splits a pasted list into entries, dropping the bullets and numbering people
 * copy along with it. Returns `null` for a single line, which pastes normally.
 */
export function pastedLines(text: string): string[] | null {
  const lines = text
    .split(/\r\n?|\n/)
    .map((line) => line.replace(/^\s*(?:[-*•]|\(?[\p{L}\d]{1,2}[.)])\s+/u, '').trim())
    .filter(Boolean);
  return lines.length > 1 ? lines : null;
}
