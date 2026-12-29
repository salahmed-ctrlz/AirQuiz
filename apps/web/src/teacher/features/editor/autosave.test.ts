import { ApiFailure } from '@shared/api/client';
import type { Quiz } from '@shared/api/types/Quiz';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createAutosave, type SaveState } from './autosave';
import { blankQuiz } from './model';

const loaded: Quiz = { ...blankQuiz(), id: 'q1', updated_at: 5 };

function setup(save: (quiz: Quiz) => Promise<Quiz>) {
  const states: SaveState['kind'][] = [];
  const autosave = createAutosave({
    save,
    onState: (state) => states.push(state.kind),
    onSaved: () => {},
    delay: 100,
  });
  autosave.start(loaded);
  return { autosave, states };
}

describe('autosave', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('sends only the last of several quick changes, with the known version', async () => {
    const save = vi.fn(async (quiz: Quiz) => ({ ...quiz, updated_at: 6 }));
    const { autosave, states } = setup(save);
    autosave.change({ ...loaded, title: 'a' });
    autosave.change({ ...loaded, title: 'ab' });
    await vi.advanceTimersByTimeAsync(100);
    expect(save).toHaveBeenCalledTimes(1);
    expect(save.mock.calls[0]?.[0]).toMatchObject({ title: 'ab', updated_at: 5 });
    expect(states.at(-1)).toBe('saved');
  });

  it('stops on a conflict until the teacher chooses', async () => {
    const save = vi
      .fn(async (quiz: Quiz) => quiz)
      .mockRejectedValueOnce(new ApiFailure('conflict', 'changed', 409));
    const { autosave, states } = setup(save);
    autosave.change({ ...loaded, title: 'mine' });
    await vi.advanceTimersByTimeAsync(100);
    autosave.change({ ...loaded, title: 'mine again' });
    await vi.advanceTimersByTimeAsync(1000);
    expect(save).toHaveBeenCalledTimes(1);
    expect(states.at(-1)).toBe('conflict');
    await autosave.overwrite({ ...loaded, updated_at: 9 });
    expect(save.mock.calls[1]?.[0]).toMatchObject({ title: 'mine again', updated_at: 9 });
  });

  it('retries after a network failure without losing the change', async () => {
    const save = vi
      .fn(async (quiz: Quiz) => quiz)
      .mockRejectedValueOnce(new ApiFailure('offline', 'gone'));
    const { autosave } = setup(save);
    autosave.change({ ...loaded, title: 'kept' });
    await vi.advanceTimersByTimeAsync(100);
    expect(autosave.dirty).toBe(true);
    await vi.advanceTimersByTimeAsync(2000);
    expect(save.mock.calls[1]?.[0]).toMatchObject({ title: 'kept' });
    expect(autosave.dirty).toBe(false);
  });
});
