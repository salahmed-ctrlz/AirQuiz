import { afterEach, describe, expect, it, vi } from 'vitest';
import { createOutbox } from './outbox';
import { storageWorks } from './storage';

const NOW = Date.UTC(2026, 0, 1);
const choice = (id: string) => ({ type: 'choice' as const, id });

afterEach(() => {
  vi.restoreAllMocks();
  localStorage.clear();
});

describe('outbox', () => {
  it('stores an answer before anything is sent, and survives a reload', () => {
    createOutbox('p', () => NOW).put('q1', choice('a'));
    const reloaded = createOutbox('p', () => NOW);
    expect(reloaded.entries()).toMatchObject([{ questionId: 'q1', answer: choice('a') }]);
  });

  it('keeps counting upwards after a reload, even within the same instant', () => {
    const first = createOutbox('p', () => NOW).put('q1', choice('a'));
    const second = createOutbox('p', () => NOW).put('q1', choice('b'));
    expect(second.seq).toBeGreaterThan(first.seq);
  });

  it('stays ahead of an earlier device after storage is lost', () => {
    const old = createOutbox('p', () => NOW);
    for (let i = 0; i < 20; i++) old.put('q1', choice('a'));
    const lastSeq = old.entries()[0]?.seq ?? 0;
    localStorage.clear();
    const fresh = createOutbox('p', () => NOW + 60_000).put('q1', choice('b'));
    expect(fresh.seq).toBeGreaterThan(lastSeq);
    expect(fresh.seq).toBeLessThan(2 ** 32);
  });

  it('removes an entry only for the sequence the server replied to', () => {
    const outbox = createOutbox('p', () => NOW);
    const first = outbox.put('q1', choice('a'));
    const second = outbox.put('q1', choice('b'));
    expect(outbox.settle('q1', first.seq)).toBe(false);
    expect(outbox.size()).toBe(1);
    expect(outbox.settle('q1', second.seq)).toBe(true);
    expect(createOutbox('p', () => NOW).size()).toBe(0);
  });

  it('remembers a cleared answer and a pending submit', () => {
    const outbox = createOutbox('p', () => NOW);
    outbox.put('q1', null);
    outbox.submitting = true;
    const reloaded = createOutbox('p', () => NOW);
    expect(reloaded.get('q1')?.answer).toBeNull();
    expect(reloaded.submitting).toBe(true);
  });

  it('falls back to memory when storage refuses', () => {
    vi.spyOn(localStorage, 'setItem').mockImplementation(() => {
      throw new DOMException('full', 'QuotaExceededError');
    });
    createOutbox('private', () => NOW).put('q1', choice('a'));
    expect(createOutbox('private', () => NOW).size()).toBe(1);
    expect(storageWorks()).toBe(false);
  });
});
