import type { LiveQuestionView } from '@shared/api/types/LiveQuestionView';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import type { Question } from '@shared/api/types/Question';
import { solutionText } from '../features/run/answerText';
import { buildReport } from './report';
import type { MockSession } from './sessions';

function paper(question: Question): PaperQuestion {
  const { id, prompt, image, points } = question;
  const common = { id, prompt, image, points };
  switch (question.type) {
    case 'single_choice':
    case 'multiple_choice':
      return { ...common, type: question.type, options: question.options };
    case 'poll':
      return { ...common, type: 'poll', options: question.options, multiple: question.multiple };
    case 'ordering':
      return { ...common, type: 'ordering', items: question.items };
    case 'matching':
      return {
        ...common,
        type: 'matching',
        left: question.pairs.map((p) => p.left),
        right: question.pairs.map((p) => p.right),
      };
    case 'numeric':
      return { ...common, type: 'numeric', unit: question.unit };
    case 'open_text':
      return { ...common, type: 'open_text', max_chars: question.max_chars };
    default:
      return { ...common, type: question.type };
  }
}

export function liveView(mock: MockSession): LiveQuestionView | null {
  const live = mock.session.live;
  const question = live && mock.questions[live.index];
  if (!live || !question) return null;
  const report = buildReport(mock);
  const stats = report.questions[live.index];
  const leaders = [...report.rows]
    .sort((a, b) => b.points - a.points)
    .slice(0, 8)
    .map((r, i) => ({ rank: i + 1, name: r.name, score: r.points * 1000, you: false }));
  return {
    index: live.index,
    total: mock.questions.length,
    phase: live.phase,
    closes_at: live.closes_at,
    question: paper(question),
    reveal:
      live.phase === 'open'
        ? null
        : {
            solution: { answer: null, text: solutionText(question) ?? '' },
            distribution: stats?.distribution ?? [],
            answered: stats?.answered ?? 0,
            your_grade: null,
            explanation: question.explanation,
          },
    leaderboard: live.phase === 'leaderboard' ? leaders : [],
  };
}
