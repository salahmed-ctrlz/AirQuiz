/** The AirQuiz tick with its signal. Inherits the text colour. */
export function Mark({ size = 24 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="96 72 368 320" fill="none" aria-hidden="true">
      <g stroke="currentColor" stroke-width="44">
        <path d="M128 281 205 362 328 205" stroke-linecap="round" stroke-linejoin="round" />
        <path d="M326 153a72 72 0 0 1 55 58" stroke-width="26" />
        <path d="M342 94a130 130 0 0 1 99 107" stroke-width="26" />
      </g>
    </svg>
  );
}
