/** Small drawings served in place of `/media/{id}` while developing. */

const svg = (width: number, height: number, body: string) =>
  `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><rect width="100%" height="100%" fill="#fff"/><g fill="none" stroke="#14161c" stroke-width="3" font-family="sans-serif" font-size="22">${body}</g></svg>`,
  )}`;

const label = (x: number, y: number, text: string) =>
  `<text x="${x}" y="${y}" fill="#14161c" stroke="none">${text}</text>`;

export const PICTURES: Record<string, string> = {
  triangle: svg(
    400,
    260,
    `<path d="M60 220H340V60Z"/><path d="M315 220v-25h25"/>${label(185, 248, '8 cm')}${label(350, 148, '6 cm')}${label(170, 120, '?')}`,
  ),
  circle: svg(160, 120, '<circle cx="80" cy="60" r="44"/>'),
  square: svg(160, 120, '<path d="M38 18h84v84H38z"/>'),
  hexagon: svg(160, 120, '<path d="M58 22h44l22 38-22 38H58L36 60z"/>'),
};
