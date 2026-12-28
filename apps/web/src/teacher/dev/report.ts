import type { Answer } from '@shared/api/types/Answer';
import type { AnswerCount } from '@shared/api/types/AnswerCount';
import type { Question } from '@shared/api/types/Question';
import type { QuestionStats } from '@shared/api/types/QuestionStats';
import type { SessionReport } from '@shared/api/types/SessionReport';
import { answerText } from '../features/run/answerText';
import type { MockSession } from './sessions';

const share = (points: number, max: number) => (max > 0 ? (points / max) * 100 : 0);
const mean = (values: number[]) =>
  values.length ? values.reduce((a, b) => a + b, 0) / values.length : null;

function distribution(mock: MockSession, question: Question): AnswerCount[] {
  const given = mock.responses.filter((r) => r.question_id === question.id);
  if (question.type === 'open_text') return [];
  const counts = new Map<string, AnswerCount>();
  if (question.type === 'single_choice' || question.type === 'multiple_choice') {
    for (const option of question.options) {
      const correct = [question.correct].flat().includes(option.id);
      counts.set(option.id, { key: option.id, label: option.text, count: 0, correct });
    }
  }
  for (const response of given) {
    const { answer, grade } = response;
    const keys =
      answer.type === 'choice' ? [answer.id] : answer.type === 'choices' ? answer.ids : null;
    if (keys) {
      for (const key of keys) {
        const found = counts.get(key);
        if (found) found.count++;
      }
      continue;
    }
    const { key, label } = bucket(question, answer, grade.verdict === 'correct');
    const found = counts.get(key) ?? { key, label, count: 0, correct: grade.verdict === 'correct' };
    found.count++;
    counts.set(key, found);
  }
  return capped([...counts.values()]);
}

/** Outcomes with no option to count under, keyed the way the server keys them. */
function bucket(question: Question, answer: Answer, correct: boolean) {
  if (answer.type === 'bool') return { key: String(answer.value), label: String(answer.value) };
  if (question.type === 'ordering' || question.type === 'matching') {
    const key = correct ? 'correct' : 'incorrect';
    return { key, label: key };
  }
  const label = answerText(question, answer);
  return { key: label, label };
}

/** Typed answers: the twenty most common, then one row for all the others. */
function capped(counts: AnswerCount[]): AnswerCount[] {
  if (counts.length <= 20) return counts;
  const sorted = counts.sort((a, b) => b.count - a.count);
  const rest = sorted.slice(20).reduce((sum, c) => sum + c.count, 0);
  return [...sorted.slice(0, 20), { key: '', label: '', count: rest, correct: false }];
}

function stats(mock: MockSession, question: Question, ranked: string[]): QuestionStats {
  const assigned = mock.rows.filter((r) => r.cells.some((c) => c.question_id === question.id));
  const given = mock.responses.filter((r) => r.question_id === question.id);
  const facilityOf = (ids: Set<string>) => {
    const rows = assigned.filter((r) => ids.has(r.id));
    const earned = rows.map(
      (r) => given.find((g) => g.participant_id === r.id)?.grade.points ?? 0,
    );
    const value = mean(earned);
    return value === null || question.points === 0 ? null : value / question.points;
  };
  const group = Math.max(1, Math.round(ranked.length * 0.27));
  const upper = facilityOf(new Set(ranked.slice(0, group)));
  const lower = facilityOf(new Set(ranked.slice(-group)));
  return {
    question,
    assigned: assigned.length,
    answered: given.length,
    facility: facilityOf(new Set(ranked)),
    discrimination:
      ranked.length >= 10 && upper !== null && lower !== null ? upper - lower : null,
    distribution: distribution(mock, question),
  };
}

export function buildReport(mock: MockSession): SessionReport {
  // Removed people stay listed but are not counted.
  const rows = mock.rows.filter((r) => r.status !== 'removed');
  const percents = rows.map((r) => share(r.points, r.max_points)).sort((a, b) => a - b);
  const average = mean(percents);
  const histogram = Array<number>(10).fill(0);
  for (const p of percents) {
    const bin = Math.min(9, Math.floor(p / 10));
    histogram[bin] = (histogram[bin] ?? 0) + 1;
  }
  const ranked = [...rows]
    .sort((a, b) => share(b.points, b.max_points) - share(a.points, a.max_points))
    .map((r) => r.id);
  const pass = mock.session.settings.pass_percent;
  return {
    session: { ...mock.session },
    organisation: 'Northfield Secondary School',
    summary: {
      participants: rows.length,
      submitted: rows.filter((r) => r.status === 'submitted').length,
      mean_percent: average,
      median_percent: percents[Math.floor(percents.length / 2)] ?? null,
      min_percent: percents[0] ?? null,
      max_percent: percents.at(-1) ?? null,
      std_dev:
        average === null ? null : Math.sqrt(mean(percents.map((p) => (p - average) ** 2)) ?? 0),
      passed: pass === null ? null : percents.filter((p) => p >= pass).length,
      pending: rows.reduce((sum, r) => sum + r.pending, 0),
      histogram,
    },
    questions: mock.questions.map((q) => stats(mock, q, ranked)),
    rows: [...mock.rows],
    responses: [...mock.responses],
  };
}
