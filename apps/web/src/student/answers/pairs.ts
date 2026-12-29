export type Pairs = [string, string][];

/** Matches `left` with `right`, taking `right` away from whoever had it. */
export function pair(pairs: Pairs, left: string, right: string | null): Pairs {
  const others = pairs.filter(([l, r]) => l !== left && r !== right);
  return right ? [...others, [left, right]] : others;
}
