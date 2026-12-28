import type { Answer } from '@shared/api/types/Answer';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { cleanup, fireEvent, render } from '@testing-library/preact';
import { useState } from 'preact/hooks';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PAPER } from '../dev/paper';
import { AnswerControl } from './AnswerControl';
import { completeness } from './completeness';
import { pair } from './pairs';

const onChange = vi.fn<(answer: Answer | null, typed?: boolean) => void>();
const question = (type: PaperQuestion['type']) =>
  PAPER.find((q) => q.type === type) as PaperQuestion;

function Harness({ q, start }: { q: PaperQuestion; start?: Answer }) {
  const [answer, setAnswer] = useState(start);
  return (
    <AnswerControl
      question={q}
      answer={answer}
      onChange={(next, typed) => {
        onChange(next, typed);
        setAnswer(next ?? undefined);
      }}
    />
  );
}

const show = (type: PaperQuestion['type'], start?: Answer) =>
  render(<Harness q={question(type)} start={start} />);
const last = () => onChange.mock.calls.at(-1)?.[0];
const narrow = () =>
  vi.spyOn(window, 'matchMedia').mockReturnValue({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
  } as unknown as MediaQueryList);

afterEach(() => {
  cleanup();
  onChange.mockReset();
  vi.restoreAllMocks();
});

describe('choices', () => {
  it('uses native radios, so arrows and space work', () => {
    const view = show('single_choice');
    const radios = view.getAllByRole('radio') as HTMLInputElement[];
    expect(new Set(radios.map((r) => r.name)).size).toBe(1);
    fireEvent.click(radios[1] as HTMLInputElement);
    expect(last()).toEqual({ type: 'choice', id: 'b' });
    fireEvent.click(view.getByText('Clear answer'));
    expect(last()).toBeNull();
  });

  it('collects several in the order shown, and empties to nothing', () => {
    const view = show('multiple_choice');
    const [a, , c] = view.getAllByRole('checkbox') as HTMLInputElement[];
    fireEvent.click(c as HTMLInputElement);
    fireEvent.click(a as HTMLInputElement);
    expect(last()).toEqual({ type: 'choices', ids: ['a', 'c'] });
    fireEvent.click(a as HTMLInputElement);
    fireEvent.click(c as HTMLInputElement);
    expect(last()).toBeNull();
  });

  it('answers true or false as a boolean', () => {
    const view = show('true_false');
    fireEvent.click(view.getByRole('radio', { name: /False/ }));
    expect(last()).toEqual({ type: 'bool', value: false });
  });

  it('treats a single-answer poll like one choice', () => {
    const view = show('poll');
    fireEvent.click(view.getAllByRole('radio')[2] as HTMLElement);
    expect(last()).toEqual({ type: 'choice', id: 'c' });
  });
});

describe('typed answers', () => {
  it('marks typing so it can be held back', () => {
    const view = show('short_answer');
    fireEvent.input(view.getByRole('textbox'), { target: { value: 'Canberra' } });
    expect(onChange).toHaveBeenLastCalledWith({ type: 'text', value: 'Canberra' }, true);
    fireEvent.input(view.getByRole('textbox'), { target: { value: '   ' } });
    expect(last()).toBeNull();
  });

  it('counts down characters and cuts at the limit', () => {
    const view = show('open_text');
    const box = view.getByRole('textbox') as HTMLTextAreaElement;
    fireEvent.input(box, { target: { value: '😀'.repeat(401) } });
    expect(Array.from(box.value)).toHaveLength(400);
    expect(view.getByText('0 characters left')).toBeTruthy();
  });

  it('accepts a comma and Arabic digits, and explains rubbish on leaving', () => {
    const view = show('numeric');
    const box = view.getByRole('textbox');
    fireEvent.input(box, { target: { value: '١٠,٥' } });
    expect(last()).toEqual({ type: 'number', value: 10.5 });
    fireEvent.input(box, { target: { value: '10x' } });
    expect(last()).toBeNull();
    expect(view.queryByText(/not a number/)).toBeNull();
    fireEvent.blur(box);
    expect(view.getByText(/not a number/)).toBeTruthy();
    expect(box.getAttribute('aria-invalid')).toBe('true');
  });
});

describe('ordering', () => {
  const ids = () => (last() as Extract<Answer, { type: 'order' }>).ids;

  it('moves items with buttons and announces it', () => {
    const view = show('ordering');
    fireEvent.click(view.getByRole('button', { name: /Move The printing press.* up/ }));
    expect(ids()).toEqual(['p', 'm', 'w', 'f']);
    expect(view.getByText(/is now number 1/)).toBeTruthy();
  });

  it('ignores a move past either end', () => {
    const view = show('ordering');
    fireEvent.click(view.getByRole('button', { name: /Move First person.* up/ }));
    expect(onChange).not.toHaveBeenCalled();
  });

  it('lets the given order be chosen', () => {
    const view = show('ordering');
    fireEvent.click(view.getByText('This order is correct'));
    expect(ids()).toEqual(['m', 'p', 'w', 'f']);
  });

  function drag(end: 'pointerup' | 'pointercancel') {
    const view = show('ordering');
    const rows = view.container.querySelectorAll('li');
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (
      this: Element,
    ) {
      const i = Array.from(this.parentElement?.children ?? []).indexOf(this);
      return { top: i * 50, bottom: i * 50 + 49 } as DOMRect;
    });
    const grip = rows[0]?.querySelector('.order__grip') as HTMLElement;
    fireEvent(grip, new PointerEvent('pointerdown', { button: 0, bubbles: true }));
    window.dispatchEvent(new PointerEvent('pointermove', { clientY: 120 }));
    window.dispatchEvent(new PointerEvent(end));
  }

  it('drags by the handle', () => {
    drag('pointerup');
    expect(ids()).toEqual(['p', 'w', 'm', 'f']);
  });

  it('forgets a drag the system interrupts', () => {
    drag('pointercancel');
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe('matching', () => {
  it('gives a match to one item only', () => {
    expect(pair([['l1', 'r1']], 'l2', 'r1')).toEqual([['l2', 'r1']]);
    expect(pair([['l1', 'r1']], 'l1', null)).toEqual([]);
  });

  it('pairs with drop-downs on a narrow screen', () => {
    narrow();
    const view = show('matching');
    const select = view.getAllByRole('combobox')[0] as HTMLSelectElement;
    fireEvent.change(select, { target: { value: 'r1' } });
    expect(last()).toEqual({ type: 'pairs', pairs: [['l1', 'r1']] });
  });

  it('pairs by tapping left then right, and unpairs by tapping again', () => {
    const view = show('matching');
    const tiles = () =>
      Array.from(view.container.querySelectorAll<HTMLElement>('.tile > button:first-child'));
    fireEvent.click(tiles()[0] as HTMLElement);
    fireEvent.click(tiles()[5] as HTMLElement);
    expect(last()).toEqual({ type: 'pairs', pairs: [['l1', 'r1']] });
    // The next unmatched item is already chosen.
    expect(tiles()[1]?.getAttribute('aria-pressed')).toBe('true');
    fireEvent.click(tiles()[3] as HTMLElement);
    expect(last()).toEqual({
      type: 'pairs',
      pairs: [
        ['l1', 'r1'],
        ['l2', 'r2'],
      ],
    });
    fireEvent.click(tiles()[0] as HTMLElement);
    fireEvent.click(tiles()[5] as HTMLElement);
    expect(last()).toEqual({ type: 'pairs', pairs: [['l2', 'r2']] });
  });

  it('counts as partly answered until every item is matched', () => {
    const q = question('matching');
    expect(completeness(q, undefined)).toBe('blank');
    expect(completeness(q, { type: 'pairs', pairs: [['l1', 'r1']] })).toBe('partial');
  });
});
