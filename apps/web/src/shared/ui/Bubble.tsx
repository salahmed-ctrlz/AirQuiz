import type { ComponentChildren } from 'preact';

export type BubbleState = 'empty' | 'filled' | 'correct' | 'partial' | 'incorrect' | 'pending';

interface Props {
  state?: BubbleState;
  small?: boolean;
  current?: boolean;
  /** Spoken instead of the letter or number inside. Omit when the parent already has a label. */
  label?: string;
  children?: ComponentChildren;
}

/** The answer-sheet circle: the one visual motif of AirQuiz. */
export function Bubble({ state = 'empty', small, current, label, children }: Props) {
  return (
    <span
      class={small ? 'bubble bubble--small' : 'bubble'}
      data-state={state}
      data-current={current ? 'true' : undefined}
      {...(label ? { role: 'img', 'aria-label': label } : { 'aria-hidden': true })}
    >
      {children}
    </span>
  );
}
