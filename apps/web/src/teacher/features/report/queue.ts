import type { Response } from '@shared/api/types/Response';
import type { SessionReport } from '@shared/api/types/SessionReport';

/**
 * Answers waiting for a mark, question by question so the teacher keeps one
 * standard in their head at a time.
 */
export function markingQueue(report: SessionReport): Response[] {
  const order = new Map(report.questions.map((q, i) => [q.question.id, i]));
  // Removed people are not counted, so their answers need no mark.
  const removed = new Set(report.rows.filter((r) => r.status === 'removed').map((r) => r.id));
  return report.responses
    .filter((r) => r.grade.verdict === 'pending' && !removed.has(r.participant_id))
    .sort(
      (a, b) =>
        (order.get(a.question_id) ?? 0) - (order.get(b.question_id) ?? 0) ||
        a.answered_at - b.answered_at,
    );
}

/** Puts a freshly marked answer into the report without loading it all again. */
export function applyGrade(report: SessionReport, marked: Response): SessionReport {
  const same = (r: Response) =>
    r.participant_id === marked.participant_id && r.question_id === marked.question_id;
  const previous = report.responses.find(same);
  if (!previous) return report;
  const gain = marked.grade.points - previous.grade.points;
  const wasPending = previous.grade.verdict === 'pending' ? 1 : 0;
  const rows = report.rows.map((row) =>
    row.id !== marked.participant_id
      ? row
      : {
          ...row,
          points: row.points + gain,
          pending: Math.max(0, row.pending - wasPending),
          cells: row.cells.map((cell) =>
            cell.question_id === marked.question_id
              ? { ...cell, verdict: marked.grade.verdict }
              : cell,
          ),
        },
  );
  return {
    ...report,
    rows,
    responses: report.responses.map((r) => (same(r) ? marked : r)),
    summary: { ...report.summary, pending: Math.max(0, report.summary.pending - wasPending) },
  };
}
