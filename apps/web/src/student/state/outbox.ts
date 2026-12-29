import type { Answer } from '@shared/api/types/Answer';
import { read, remove, write } from './storage';

export interface Entry {
  questionId: string;
  answer: Answer | null;
  seq: number;
}

interface Stored {
  last: number;
  submit: boolean;
  items: Record<string, { answer: Answer | null; seq: number }>;
}

const key = (participantId: string) => `airquiz.outbox.${participantId}`;
const SEQ_EPOCH = Date.UTC(2025, 0, 1);

/**
 * Answers the server has not confirmed yet. Written before anything is sent, so
 * a reload, a dead battery or an hour offline loses nothing.
 */
export function createOutbox(participantId: string, serverNow: () => number) {
  const data: Stored = read<Stored>(key(participantId)) ?? { last: 0, submit: false, items: {} };
  const save = () => write(key(participantId), data);

  return {
    /**
     * The sequence follows the server's clock in tenths of a second, so it stays
     * ahead even after storage is wiped or the student moves to another phone.
     */
    put(questionId: string, answer: Answer | null): Entry {
      data.last = Math.max(data.last + 1, Math.floor((serverNow() - SEQ_EPOCH) / 100));
      data.items[questionId] = { answer, seq: data.last };
      save();
      return { questionId, answer, seq: data.last };
    },
    /** Removes the entry only if it is still the change the server replied to. */
    settle(questionId: string, seq: number): boolean {
      if (data.items[questionId]?.seq !== seq) return false;
      delete data.items[questionId];
      save();
      return true;
    },
    get(questionId: string): Entry | undefined {
      const item = data.items[questionId];
      return item && { questionId, ...item };
    },
    entries(): Entry[] {
      return Object.entries(data.items)
        .map(([questionId, item]) => ({ questionId, ...item }))
        .sort((a, b) => a.seq - b.seq);
    },
    size: () => Object.keys(data.items).length,
    /** The student pressed Submit and the server has not confirmed it. */
    get submitting() {
      return data.submit;
    },
    set submitting(value: boolean) {
      data.submit = value;
      save();
    },
    destroy: () => remove(key(participantId)),
  };
}

export type Outbox = ReturnType<typeof createOutbox>;
