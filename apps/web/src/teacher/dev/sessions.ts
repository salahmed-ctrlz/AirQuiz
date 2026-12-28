import type { Participant } from '@shared/api/types/Participant';
import type { Question } from '@shared/api/types/Question';
import type { Quiz } from '@shared/api/types/Quiz';
import type { Response as StoredResponse } from '@shared/api/types/Response';
import type { Session } from '@shared/api/types/Session';
import type { SessionSettings } from '@shared/api/types/SessionSettings';
import type { SheetRow } from '@shared/api/types/SheetRow';
import { FIRST, LAST } from './data';
import { fakeAnswer } from './mark';
import { type Random, seeded, shuffled } from './random';

export interface MockSession {
  session: Session;
  questions: Question[];
  rows: SheetRow[];
  responses: StoredResponse[];
  skill: Map<string, number>;
  random: Random;
}

export const defaultSettings = (): SessionSettings => ({
  mode: 'exam',
  duration_minutes: 15,
  questions_per_participant: null,
  shuffle_questions: true,
  shuffle_options: true,
  capacity: 300,
  join_fields: [{ id: 'class', label: 'Class', required: true, choices: ['10A', '10B'] }],
  allow_late_join: true,
  allow_back: true,
  rejoin: 'approve',
  track_focus: true,
  auto_release: false,
  release_answers: true,
  pass_percent: 50,
  live_seconds: 30,
  live_speed_bonus: false,
});

export function createSession(
  id: string,
  quiz: Quiz,
  settings: SessionSettings,
  title = quiz.title,
): MockSession {
  const random = seeded(id.length * 977 + quiz.questions.length);
  return {
    session: {
      id,
      quiz_id: quiz.id,
      title,
      code: String(100000 + Math.floor(random() * 899999)),
      status: 'lobby',
      settings,
      question_count: quiz.questions.length,
      created_at: Date.now() - 3_600_000,
      started_at: null,
      ends_at: null,
      ended_at: null,
      paused_remaining_ms: null,
      released: false,
      live: null,
    },
    questions: structuredClone(quiz.questions),
    rows: [],
    responses: [],
    skill: new Map(),
    random,
  };
}

export function join(mock: MockSession, count: number) {
  const { random } = mock;
  for (let i = 0; i < count; i++) {
    const n = mock.rows.length;
    const first = FIRST[n % FIRST.length] as string;
    const last = LAST[(n * 7 + Math.floor(n / FIRST.length)) % LAST.length] as string;
    const order = mock.session.settings.shuffle_questions
      ? shuffled(mock.questions, random)
      : mock.questions;
    const taken = order.slice(0, mock.session.settings.questions_per_participant ?? order.length);
    const participant: Participant = {
      id: `p${n}`,
      name: `${first} ${last}`,
      fields: { class: n % 2 ? '10B' : '10A' },
      status: mock.session.status === 'running' ? 'working' : 'waiting',
      online: true,
      assigned: taken.length,
      answered: 0,
      points: 0,
      max_points: taken.reduce((sum, q) => sum + q.points, 0),
      pending: 0,
      extra_minutes: 0,
      focus_losses: 0,
      away_ms: 0,
      joined_at: Date.now() - (count - i) * 1000,
      submitted_at: null,
    };
    mock.skill.set(participant.id, 0.35 + random() * 0.6);
    mock.rows.push({
      ...participant,
      cells: taken.map((q) => ({ question_id: q.id, verdict: 'blank' })),
    });
  }
}

/** Answers the next blank question of one participant. Returns the new row. */
export function answerNext(mock: MockSession, index: number): SheetRow | null {
  const row = mock.rows[index];
  if (!row || row.status === 'submitted') return null;
  const at = row.cells.findIndex((c) => c.verdict === 'blank');
  const cell = row.cells[at];
  const question = mock.questions.find((q) => q.id === cell?.question_id);
  if (!cell || !question) return null;
  const [answer, grade] = fakeAnswer(question, mock.skill.get(row.id) ?? 0.6, mock.random);
  mock.responses.push({
    participant_id: row.id,
    question_id: question.id,
    answer,
    grade,
    manual: false,
    comment: '',
    answered_at: Date.now(),
  });
  const cells = row.cells.map((c, i) => (i === at ? { ...c, verdict: grade.verdict } : c));
  const next: SheetRow = {
    ...row,
    cells,
    answered: row.answered + 1,
    points: row.points + grade.points,
    pending: row.pending + (grade.verdict === 'pending' ? 1 : 0),
  };
  mock.rows[index] = next;
  return next;
}

export function submit(mock: MockSession, index: number) {
  const row = mock.rows[index];
  if (!row) return;
  mock.rows[index] = { ...row, status: 'submitted', submitted_at: Date.now() };
}

export function start(mock: MockSession) {
  const { session } = mock;
  const now = Date.now();
  session.status = 'running';
  session.started_at = now;
  const minutes = session.settings.duration_minutes;
  session.ends_at = session.settings.mode === 'exam' && minutes ? now + minutes * 60_000 : null;
  mock.rows = mock.rows.map((r) => ({ ...r, status: 'working' }));
}

/** Plays a class forward: `share` is how far through the paper they are on average. */
export function progress(mock: MockSession, share: number) {
  for (let i = 0; i < mock.rows.length; i++) {
    const total = mock.rows[i]?.cells.length ?? 0;
    const steps = Math.round(total * Math.min(1, share * (0.5 + mock.random())));
    for (let s = 0; s < steps; s++) answerNext(mock, i);
    if (steps === total && mock.random() < 0.8) submit(mock, i);
  }
}
