import { useState } from 'preact/hooks';
import { read, write } from '../state/storage';

export interface Progress {
  index: number;
  review: boolean;
  flags: string[];
  /** The "before you start" notices have been read. */
  briefed: boolean;
}

const key = (participantId: string) => `airquiz.exam.${participantId}`;

/** Where the student is in the paper, kept across reloads. */
export function useProgress(participantId: string, startAt: () => number) {
  const [progress, set] = useState<Progress>(
    () =>
      read<Progress>(key(participantId)) ?? {
        index: startAt(),
        review: false,
        flags: [],
        briefed: false,
      },
  );
  const update = (change: Partial<Progress>) =>
    set((before) => {
      const next = { ...before, ...change };
      write(key(participantId), next);
      return next;
    });
  return [progress, update] as const;
}
