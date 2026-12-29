import type { Question } from '@shared/api/types/Question';
import { t } from '../../i18n';

/**
 * The name of one bar of an answer distribution. The server's labels for
 * fixed outcomes are English, so those are named here from their key.
 */
export function answerLabel(type: Question['type'], key: string, label: string): string {
  if (key === '') return t('analysis.other');
  if (type === 'true_false') return t(key === 'true' ? 'editor.true' : 'editor.false');
  if (type === 'ordering' || type === 'matching') {
    return t(key === 'correct' ? 'verdict.correct' : 'verdict.incorrect');
  }
  return label;
}
