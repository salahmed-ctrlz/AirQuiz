// Lays out the Instagram posts and portfolio images from the screenshots.
// Run from a folder with Playwright installed: node make.mjs <chrome> <screenshots> <repository>
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const { chromium } = createRequire(`${process.cwd()}/`)('playwright-core');
const [, , chrome, shots, repo] = process.argv;
const data = (path, type) => `data:${type};base64,${readFileSync(path).toString('base64')}`;
const font = (file) => data(`${repo}/apps/web/${file}`, 'font/woff2');
const shot = (name) => data(`${shots}/${name}.png`, 'image/png');
const mark = (color) => `<svg class="mark" viewBox="96 72 368 320" fill="none" stroke="${color}"><path d="M128 281 205 362 328 205" stroke-width="44" stroke-linecap="round" stroke-linejoin="round"/><path d="M326 153a72 72 0 0 1 55 58M342 94a130 130 0 0 1 99 107" stroke-width="26"/></svg>`;

const css = `
@font-face{font-family:A;src:url(${font('node_modules/@fontsource-variable/atkinson-hyperlegible-next/files/atkinson-hyperlegible-next-latin-wght-normal.woff2')});font-weight:200 800}
@font-face{font-family:B;src:url(${font('node_modules/@fontsource/ibm-plex-sans-arabic/files/ibm-plex-sans-arabic-arabic-700-normal.woff2')});font-weight:700}
*{box-sizing:border-box;margin:0}
body{width:var(--w);height:var(--h);overflow:hidden;position:relative;font-family:A,B;color:#14161c;background:#fff}
body.blue{background:#2447d1;color:#fff}
h1{font-size:var(--big);line-height:1.08;font-weight:700;letter-spacing:-.01em;position:absolute;inset:var(--m) var(--m) auto;text-wrap:balance}
p{position:absolute;font-size:var(--small);line-height:1.35}
img{position:absolute;display:block}
.line{border:2px solid #d5d9e0}
.brand{position:absolute;left:var(--m);bottom:var(--m);display:flex;align-items:center;gap:14px;font-size:38px;font-weight:700}
.mark{width:52px;height:52px}
.dots{position:absolute;display:grid;gap:22px}
.dots i{display:block;width:54px;height:54px;border-radius:50%;border:5px solid #fff}
.dots i.on{background:#fff}`;

const post = { w: 1080, h: 1350, m: 80, big: 92, small: 40 };
const wide = { w: 1600, h: 1000, m: 72, big: 68, small: 30 };
const sheet = [6, 9, 4, 8, 3].map((n) => Array.from({ length: 11 }, (_, i) => `<i class="${i < n ? 'on' : ''}"></i>`).join('')).join('');
const pages = {
  'instagram-1': [post, 'blue', `<h1>An exam on thirty phones, with no internet</h1>
    <div class="dots" style="left:80px;top:560px;grid-template-columns:repeat(11,54px);column-gap:32px;row-gap:46px">${sheet}</div>
    <div class="brand">${mark('#fff')}AirQuiz</div>`],
  'instagram-2': [post, '', `<h1>The class scans the code and is in</h1>
    <img class="line" src="${shot('projector-code')}" style="left:80px;top:440px;width:920px">
    <p style="left:80px;top:1020px;right:80px">No app to install and no account to make. The teacher picks the network and shows this screen.</p>`],
  'instagram-3': [post, '', `<h1>One row for each student, one circle for each answer</h1>
    <div style="position:absolute;left:80px;top:470px;width:1000px;height:880px;overflow:hidden;border:solid #d5d9e0;border-width:2px 0 0 2px"><img src="${shot('sheet')}" style="left:-60px;top:-575px;width:2700px"></div>`],
  'instagram-4': [post, '', `<h1 style="right:80px">If the Wi-Fi drops, the answer waits on the phone</h1>
    <img class="line" src="${shot('phone-picture')}" style="left:80px;top:440px;width:400px">
    <p style="left:540px;top:440px;width:460px">It says Saved only when the teacher’s computer has written the answer to disk.</p>`],
  'instagram-5': [post, '', `<h1>In Arabic, French, Spanish and English</h1>
    <img class="line" src="${shot('phone-live-ar')}" style="left:80px;top:400px;width:445px">
    <img class="line" src="${shot('phone-live-result-ar')}" style="left:555px;top:400px;width:445px">`],
  'instagram-6': [post, 'blue', `<h1>Free, open source, and one program to run</h1>
    <p style="left:80px;top:470px;right:80px;font-size:46px">Windows, macOS and Linux.<br>Or Docker, for a school server.</p>
    <p style="left:80px;top:690px;right:80px;font-size:46px;font-weight:700">github.com/salahmed-ctrlz/AirQuiz</p>
    <div class="brand">${mark('#fff')}AirQuiz</div>`],
  'portfolio-1-cover': [wide, 'blue', `<h1 style="right:auto;width:620px">Exams for a room full of phones</h1>
    <p style="left:72px;top:340px;width:520px">One program on the teacher’s computer. No internet, no accounts, nothing to install on the phones.</p>
    <div class="brand">${mark('#fff')}AirQuiz</div>
    <img src="${shot('sheet')}" style="left:960px;top:130px;width:1184px">
    <img src="${shot('phone-picture')}" style="left:640px;top:330px;width:290px">`],
  'portfolio-2-share': [wide, '', `<h1>Pick a network, and the class can join</h1>
    <img class="line" src="${shot('share')}" style="left:72px;top:200px;width:1010px">
    <img src="${shot('projector-code')}" style="left:900px;top:520px;width:628px;border:8px solid #fff">`],
  'portfolio-3-live': [wide, '', `<h1>The projector and every phone show the same letters</h1>
    <img class="line" src="${shot('projector-live-ar')}" style="left:72px;top:270px;width:1050px">
    <img class="line" src="${shot('phone-live-result-ar')}" style="left:1180px;top:270px;width:350px">`],
  'portfolio-4-report': [wide, '', `<h1>Which questions were too hard</h1>
    <img class="line" src="${shot('report-questions')}" style="left:72px;top:200px;width:1456px">`],
};

const browser = await chromium.launch({ executablePath: chrome });
for (const [name, [size, tone, body]] of Object.entries(pages)) {
  const page = await browser.newPage({ viewport: { width: size.w, height: size.h } });
  const vars = `--w:${size.w}px;--h:${size.h}px;--m:${size.m}px;--big:${size.big}px;--small:${size.small}px`;
  await page.setContent(`<style>${css}</style><body class="${tone}" style="${vars}">${body}</body>`);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: `${repo}/assets/social/${name}.png` });
  await page.close();
}
await browser.close();
