export type Difficulty = 'none' | 'easy' | 'medium' | 'hard';
export type Separation = 'none' | 'good' | 'some' | 'poor' | 'negative';

/** Share of points earned, 0 to 1, in the usual classroom bands. */
export function difficulty(facility: number | null): Difficulty {
  if (facility === null) return 'none';
  if (facility >= 0.75) return 'easy';
  return facility >= 0.4 ? 'medium' : 'hard';
}

/** Upper minus lower group, -1 to 1. Bands follow common item-analysis practice. */
export function separation(discrimination: number | null): Separation {
  if (discrimination === null) return 'none';
  if (discrimination < 0) return 'negative';
  if (discrimination >= 0.3) return 'good';
  return discrimination >= 0.1 ? 'some' : 'poor';
}
