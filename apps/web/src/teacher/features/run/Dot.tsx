import type { Verdict } from '@shared/api/types/Verdict';

/** What one circle says. With `reveal` off, only whether something was answered. */
export function dotState(verdict: Verdict, reveal: boolean) {
  if (verdict === 'blank') return 'empty';
  if (!reveal || verdict === 'ungraded') return 'filled';
  return verdict;
}
