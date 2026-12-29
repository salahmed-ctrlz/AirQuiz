// Draws the demo pictures. Run with Playwright installed: node draw.mjs <chrome path>
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const { chromium } = createRequire(`${process.cwd()}/`)('playwright-core');
const here = fileURLToPath(new URL('.', import.meta.url));
const ink = '#14171f';
const blue = '#2347d6';

const mitochondrion = (x, y, turn) => `<g transform="translate(${x} ${y}) rotate(${turn})">
  <ellipse rx="46" ry="22" fill="#fff" stroke="${ink}" stroke-width="4"/>
  <path d="M-32 -8v16M-18 -15v22M-4 -8v24M10 -17v24M24 -8v20" stroke="${ink}" stroke-width="3" fill="none"/></g>`;
const ribosomes = [[250, 150], [285, 420], [505, 118], [560, 395], [330, 128], [215, 300], [470, 440], [590, 215]]
  .map(([x, y]) => `<circle cx="${x}" cy="${y}" r="5" fill="${ink}"/>`).join('');
const cell = `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="540" viewBox="0 0 800 540">
  <rect width="800" height="540" fill="#fff"/>
  <path d="M170 280C160 130 300 55 430 62S660 150 655 285 520 482 390 480 180 420 170 280Z" fill="#f2f4fb" stroke="${ink}" stroke-width="5"/>
  <circle cx="420" cy="270" r="88" fill="#fff" stroke="${ink}" stroke-width="5"/>
  <circle cx="440" cy="288" r="24" fill="${ink}"/>
  <path d="M372 238q14 -20 28 0t28 0M364 268q12 -16 24 0" stroke="${ink}" stroke-width="3" fill="none"/>
  ${mitochondrion(262, 215, -35)}${mitochondrion(305, 385, 25)}${mitochondrion(565, 320, 70)}${ribosomes}
  <path d="M735 90L502 222" stroke="${blue}" stroke-width="6"/><path d="M494 227l24 -2 -11 -19z" fill="${blue}"/>
  <circle cx="752" cy="78" r="26" fill="${blue}"/>
  <text x="752" y="88" text-anchor="middle" font-family="Arial" font-weight="700" font-size="28" fill="#fff">X</text></svg>`;

const bar = (parts, shaded) => {
  const width = 440 / parts;
  const cells = Array.from({ length: parts }, (_, i) =>
    `<rect x="${20 + i * width}" y="20" width="${width}" height="80" fill="${i < shaded ? blue : '#fff'}" stroke="${ink}" stroke-width="4"/>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="480" height="120"><rect width="480" height="120" fill="#fff"/>${cells.join('')}</svg>`;
};

const pictures = { cell, 'bar-3-4': bar(4, 3), 'bar-2-4': bar(4, 2), 'bar-3-5': bar(5, 3), 'bar-4-5': bar(5, 4) };
const browser = await chromium.launch({ executablePath: process.argv[2] });
const page = await browser.newPage({ deviceScaleFactor: 2 });
for (const [name, svg] of Object.entries(pictures)) {
  await page.setContent(`<style>*{margin:0}svg{display:block}</style>${svg}`);
  await page.locator('svg').screenshot({ path: `${here}${name}.png` });
}
await browser.close();
