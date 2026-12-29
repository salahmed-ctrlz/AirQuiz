import type { Issue } from '@shared/api/types/Issue';
import { t } from '../../i18n';
import { questionOf } from '../editor/issues';

/** What the server refused in an imported quiz, by question. */
export function ImportProblems({ issues }: { issues: Issue[] }) {
  const lines = issues.map((issue) => {
    const at = questionOf(issue);
    const where = at === null ? t('import.general') : t('import.atQuestion', { n: at + 1 });
    return `${where}: ${t(`issue.${issue.code}`)}`;
  });
  return (
    <ul class="problems">
      {[...new Set(lines)].map((line) => (
        <li key={line}>{line}</li>
      ))}
    </ul>
  );
}
