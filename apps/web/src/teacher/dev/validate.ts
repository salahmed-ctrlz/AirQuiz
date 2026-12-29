import type { Issue } from '@shared/api/types/Issue';
import type { Quiz } from '@shared/api/types/Quiz';

/** A small stand-in for the server's checks, enough to exercise the error states. */
export function checkQuiz(quiz: Quiz): Issue[] {
  const issues: Issue[] = [];
  const need = (ok: unknown, path: string, code: Issue['code'] = 'required') => {
    if (!ok) issues.push({ path, code });
  };
  need(quiz.title.trim(), 'title');
  quiz.questions.forEach((q, i) => {
    const at = `questions.${i}`;
    need(q.prompt.trim() || q.image, `${at}.prompt`);
    const list =
      q.type === 'ordering' ? q.items : 'options' in q ? q.options : ([] as { text: string }[]);
    const name = q.type === 'ordering' ? 'items' : 'options';
    list.forEach((c, j) => {
      need(c.text.trim() || ('image' in c && c.image), `${at}.${name}.${j}.text`);
    });
    if (q.type === 'single_choice') need(q.correct, `${at}.correct`, 'no_correct_answer');
    if (q.type === 'multiple_choice') need(q.correct.length, `${at}.correct`, 'no_correct_answer');
    if (q.type === 'short_answer')
      need(
        q.accepted.some((a) => a.trim()),
        `${at}.accepted`,
      );
    if (q.type === 'matching') {
      q.pairs.forEach((p, j) => {
        need(p.left.text.trim(), `${at}.pairs.${j}.left.text`);
        need(p.right.text.trim(), `${at}.pairs.${j}.right.text`);
      });
    }
  });
  return issues;
}
