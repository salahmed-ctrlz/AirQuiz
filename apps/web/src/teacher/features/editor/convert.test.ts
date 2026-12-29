import { describe, expect, it } from 'vitest';
import { changeKind } from './convert';
import { fitWithin } from './images';
import { blankQuestion, newChoice } from './model';

const base = blankQuestion();
const cat = newChoice('Cat');
const dog = newChoice('Dog');
const single = {
  ...base,
  prompt: 'Which barks?',
  points: 3,
  type: 'single_choice' as const,
  options: [cat, dog],
  correct: dog.id,
};

describe('changeKind', () => {
  it('keeps options and the marked answer between choice kinds', () => {
    const multiple = changeKind(single, 'multiple_choice');
    expect(multiple).toMatchObject({ options: [cat, dog], correct: [dog.id], points: 3 });
    expect(multiple.prompt).toBe('Which barks?');
  });

  it('turns the correct option into the accepted text', () => {
    expect(changeKind(single, 'short_answer')).toMatchObject({ accepted: ['Dog'] });
  });

  it('gives polls no points and ordering at least three items', () => {
    expect(changeKind(single, 'poll').points).toBe(0);
    const ordering = changeKind(single, 'ordering');
    expect(ordering.type === 'ordering' && ordering.items.length).toBe(3);
  });
});

describe('fitWithin', () => {
  it('shrinks the longer side to the limit and never enlarges', () => {
    expect(fitWithin(4000, 3000, 1600)).toEqual({ width: 1600, height: 1200 });
    expect(fitWithin(300, 200, 1600)).toEqual({ width: 300, height: 200 });
    expect(fitWithin(8000, 2, 1600)).toEqual({ width: 1600, height: 1 });
  });
});
