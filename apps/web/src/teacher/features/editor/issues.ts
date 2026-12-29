import type { Issue } from '@shared/api/types/Issue';
import { t } from '../../i18n';

/** The message for a field, from the server's `questions.3.options.1.text` style paths. */
export function issueAt(issues: Issue[], path: string): string | undefined {
  const found = issues.find((issue) => issue.path === path);
  return found && t(`issue.${found.code}`);
}

export const hasIssueUnder = (issues: Issue[], path: string) =>
  issues.some((issue) => issue.path === path || issue.path.startsWith(`${path}.`));

/** Which question an issue belongs to, or `null` for the quiz itself. */
export function questionOf(issue: Issue): number | null {
  const match = /^questions\.(\d+)(\.|$)/.exec(issue.path);
  return match ? Number(match[1]) : null;
}
