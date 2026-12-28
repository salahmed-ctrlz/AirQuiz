# Design

AirQuiz is used standing up, in a noisy room, by someone with thirty people waiting, and by students on whatever phone they own. It should feel like good school equipment: plain, sturdy, obvious.

## The one idea

**The answer sheet.** Printed multiple-choice sheets have rows of small lettered circles that you fill in. AirQuiz uses that everywhere it means something:

- An option's marker is a circle with its letter. Choosing it fills the circle solid blue.
- The question navigator on the phone is a strip of numbered circles: hollow is blank, filled is answered, a corner notch is flagged.
- The teacher's live view is the whole class's answer sheet: one row per person, one circle per question, filling in as they work.
- Reports reuse the sheet, with shape as well as colour for right and wrong.

Nothing else is decorative. If an element carries no information, remove it.

## Colour

| Token | Light | Dark | Use |
|---|---|---|---|
| `--ink` | `#14161c` | `#eceef2` | text |
| `--ink-2` | `#535a68` | `#a3aab8` | secondary text, never below 4.5:1 |
| `--paper` | `#ffffff` | `#15171c` | page |
| `--shade` | `#f1f3f6` | `#1e2128` | bars, table headers, inputs at rest |
| `--line` | `#d5d9e0` | `#333843` | hairlines |
| `--line-strong` | `#8b93a3` | `#6b7383` | input borders, empty circles (3:1) |
| `--blue` | `#2447d1` | `#7d97ff` | the brand, the one primary action, filled circles |
| `--right` / `--wrong` / `--warn` | `#17703c` `#b3261e` `#8a5300` | `#5fc98a` `#ff8a80` `#f0b55b` | meaning only, always with a shape or word |

The brand blue may fill a whole surface (the student join screen's header, the projector's code screen). It is never a tint, glow or gradient.

## Type

**Atkinson Hyperlegible Next**, drawn by the Braille Institute so that similar letters cannot be confused, for Latin scripts. **IBM Plex Sans Arabic** for Arabic. Both are bundled, subset, and loaded only when needed. Tabular figures for codes, clocks and scores.

Sizes: 14, 16, 18, 22, 28, 40, and `clamp()` for the projector. Weights 400 and 700 only. Body text 16 minimum on phones. Sentence case everywhere.

## Shape and space

- 4 px radius on controls, 6 px on dialogs. Circles are reserved for the answer sheet.
- Structure comes from alignment and hairlines, not boxes. Lists are tables or plain rows.
- Shadows only on things that float: menus and dialogs, one level.
- Spacing scale 4, 8, 12, 16, 24, 32, 48. Controls are 44 px high on touch, 36 on a pointer.
- Motion: 120 ms for state, none for decoration. A circle fills; a dialog appears. Respect `prefers-reduced-motion`.

## Words

- Say what happens: "Start exam", "Share on Lycee-WiFi", "End for everyone".
- Status is a word in a sentence: "24 of 31 finished", not a badge.
- Errors say what to do next.
- No exclamation marks from the interface, no filler praise.

## Not allowed

These make a product look generated, and none may appear:

- Gradients, glows, glass or blur, mesh or blob backgrounds, noise.
- Cards inside cards, a grid of equal icon-title-text cards, a row of big-number stat cards.
- Icons in tinted rounded squares; emoji or sparkles as icons; an icon beside every label.
- Pills and badges as decoration; coloured left borders on cards; dashed boxes with a cloud icon.
- Small uppercase letter-spaced labels above headings; numbered "01 02 03" sections.
- Cream paper with a serif and a terracotta accent; purple or indigo-to-violet anything; default Inter.
- Hover lift or scale; staggered fade-in on load; shimmer.
- Centred heroes with two buttons; marketing phrases such as "seamless", "effortless", "supercharge", "unlock".

## Layout

- **Phone (320 px up):** one column, primary action pinned at the bottom inside the safe area. Works at 200% zoom, and in landscape at 360 px height.
- **Teacher, wide:** a 48 px top bar: mark, Quizzes, Sessions, Settings, and on the right the sharing control, always visible, saying where students can connect. Content is left-aligned and uses the width.
- **Teacher, phone:** same bar, sections move to a bottom bar.
- **Projector:** code and QR readable from the back row; nothing else on screen.

Right-to-left is a first-class layout: logical properties only (`margin-inline`, `inset-inline`), directional icons mirrored, codes and URLs kept left-to-right.

## Accessibility

WCAG 2.2 AA. Everything works by keyboard; focus is a 2 px blue outline offset by 2 px. Ordering and matching have button controls, not only drag. The timer announces at 5 minutes, 1 minute and 10 seconds, not every second.
