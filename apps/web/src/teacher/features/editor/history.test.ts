import { describe, expect, it } from 'vitest';
import { moveItem, pastedLines } from './edits';
import { MERGE_MS, record, redo, startHistory, undo } from './history';

describe('history', () => {
  it('undoes and redoes one step at a time', () => {
    const history = record(record(startHistory('a'), 'b'), 'c');
    expect(undo(history).present).toBe('b');
    expect(redo(undo(history)).present).toBe('c');
  });

  it('merges quick typing in one field into a single step', () => {
    let history = record(startHistory(''), 'h', 'title', 1000);
    history = record(history, 'hi', 'title', 1100);
    expect(undo(history).present).toBe('');
    history = record(history, 'hi there', 'title', 1100 + MERGE_MS);
    expect(undo(history).present).toBe('hi');
  });

  it('forgets the redo steps after a new change', () => {
    const history = record(undo(record(startHistory('a'), 'b')), 'c');
    expect(redo(history).present).toBe('c');
  });
});

describe('edits', () => {
  it('moves within bounds and keeps the list when nothing moves', () => {
    const items = [1, 2, 3];
    expect(moveItem(items, 0, 9)).toEqual([2, 3, 1]);
    expect(moveItem(items, 0, -1)).toBe(items);
  });

  it('splits a pasted list and strips its numbering', () => {
    expect(pastedLines('1. Cat\r\n- Dog\n\n(c) Eel')).toEqual(['Cat', 'Dog', 'Eel']);
    expect(pastedLines('just one line')).toBeNull();
  });
});
