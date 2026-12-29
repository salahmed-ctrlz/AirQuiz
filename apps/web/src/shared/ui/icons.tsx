import type { JSX } from 'preact';

// Drawn on a 20-unit grid with the same round 1.75 stroke as the mark.
interface Props {
  size?: number;
  /** Arrows that point along the reading direction flip in right-to-left layouts. */
  class?: string;
}

function Icon({ size = 20, class: className, children }: Props & { children: JSX.Element }) {
  return (
    <svg
      class={className ? `icon ${className}` : 'icon'}
      width={size}
      height={size}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {children}
    </svg>
  );
}

export const IconPlus = (p: Props) => (
  <Icon {...p}>
    <path d="M10 4.5v11M4.5 10h11" />
  </Icon>
);
export const IconClose = (p: Props) => (
  <Icon {...p}>
    <path d="m5.5 5.5 9 9M14.5 5.5l-9 9" />
  </Icon>
);
export const IconMore = (p: Props) => (
  <Icon {...p}>
    <path d="M4.5 10h.01M10 10h.01M15.5 10h.01" stroke-width="2.6" />
  </Icon>
);
export const IconGrip = (p: Props) => (
  <Icon {...p}>
    <path
      d="M7.5 5h.01M12.5 5h.01M7.5 10h.01M12.5 10h.01M7.5 15h.01M12.5 15h.01"
      stroke-width="2.4"
    />
  </Icon>
);
export const IconUp = (p: Props) => (
  <Icon {...p}>
    <path d="m5.5 12 4.5-4.5L14.5 12" />
  </Icon>
);
export const IconDown = (p: Props) => (
  <Icon {...p}>
    <path d="m5.5 8 4.5 4.5L14.5 8" />
  </Icon>
);
export const IconBack = ({ class: extra, ...p }: Props) => (
  <Icon {...p} class={`mirror ${extra ?? ''}`}>
    <path d="M9 5.5 4.5 10 9 14.5M5 10h10.5" />
  </Icon>
);
export const IconUndo = ({ class: extra, ...p }: Props) => (
  <Icon {...p} class={`mirror ${extra ?? ''}`}>
    <path d="M7.5 4.5 4 8l3.5 3.5M4.5 8h7a4 4 0 0 1 0 8H9" />
  </Icon>
);
export const IconRedo = ({ class: extra, ...p }: Props) => (
  <Icon {...p} class={`mirror ${extra ?? ''}`}>
    <path d="M12.5 4.5 16 8l-3.5 3.5M15.5 8h-7a4 4 0 0 0 0 8H11" />
  </Icon>
);
export const IconImage = (p: Props) => (
  <Icon {...p}>
    <path d="M3.5 5.5a1 1 0 0 1 1-1h11a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1ZM4 14l4-4 3 3 2-2 3 3M13 8h.01" />
  </Icon>
);
export const IconSearch = (p: Props) => (
  <Icon {...p}>
    <path d="M9 14.5a5.5 5.5 0 1 0 0-11 5.5 5.5 0 0 0 0 11ZM13.2 13.2 16.5 16.5" />
  </Icon>
);
export const IconScreen = (p: Props) => (
  <Icon {...p}>
    <path d="M3.5 5a1 1 0 0 1 1-1h11a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1ZM10 13v3.5M6.5 16.5h7" />
  </Icon>
);
