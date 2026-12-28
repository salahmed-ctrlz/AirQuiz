import type { ComponentChildren } from 'preact';

function Icon({ children, mirrored }: { children: ComponentChildren; mirrored?: boolean }) {
  return (
    <svg
      class={mirrored ? 'icon icon--mirrored' : 'icon'}
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export const BackIcon = () => (
  <Icon mirrored>
    <path d="M14 6l-6 6 6 6" />
  </Icon>
);
export const ForwardIcon = () => (
  <Icon mirrored>
    <path d="M10 6l6 6-6 6" />
  </Icon>
);
export const UpIcon = () => (
  <Icon>
    <path d="M6 14l6-6 6 6" />
  </Icon>
);
export const DownIcon = () => (
  <Icon>
    <path d="M6 10l6 6 6-6" />
  </Icon>
);
export const FlagIcon = () => (
  <Icon>
    <path d="M6 21V4h11l-2 4 2 4H6" />
  </Icon>
);
export const GripIcon = () => (
  <Icon>
    <path d="M5 9h14M5 15h14" />
  </Icon>
);
