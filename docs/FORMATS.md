# Quiz and report formats

## Importing

AirQuiz looks at the content of a file first and its name second. Text files may be UTF-8 (with or without a byte order mark), UTF-16, Windows-1252 or Windows-1256. Files over 20 MB are refused.

A question that cannot be read is left out and listed with its number; the rest of the file is imported. A file is rejected only when nothing in it can be used. At most 2000 questions are read from one file, and pictures over 5 MB are left out. Imported ids are always replaced with new random ones.

| Format | Recognised by |
|---|---|
| `.airquiz` | a zip holding `quiz.json` |
| Excel `.xlsx` | a zip holding a workbook; the first sheet is read |
| JSON | starts with `{` or `[` |
| Moodle XML | starts with `<` and contains `<quiz` |
| CSV, TSV | a header row naming the columns |
| Aiken | option lines and `ANSWER:` lines |
| GIFT | answers in `{ }` |

## Spreadsheet layout (CSV, TSV, XLSX)

The first row names the columns. Comma, semicolon and tab are all accepted.

```
type,question,option1,option2,option3,option4,correct,points,explanation,tags,time
single,What is the capital of Algeria?,Oran,Algiers,Constantine,Annaba,B,1,,geography,30
multiple,Which are prime numbers?,2,4,7,9,A;C,2,,maths,
truefalse,Water boils at 100 °C at sea level.,,,,,true,1,,,
```

Only `question` and one of `correct`, `type` or an option column are required. Up to `option10`.

| `type` | Options | `correct` |
|---|---|---|
| `single` | the choices | a letter (`B`), a number from 1 (`2`), or the exact text |
| `multiple` | the choices | several of the above: `A;C` or `1;3` |
| `truefalse` | none | `true` or `false` |
| `short` | none | accepted answers separated by `;` |
| `numeric` | `option1`: unit, optional | `2.25` or `2.25±0.01` (also `+-` or `:`); a decimal comma works |
| `ordering` | items in the right order | empty |
| `matching` | one pair each: `France -> Paris` | empty |
| `open` | `option1`: character limit, optional | marking notes |
| `poll` | the choices | `multiple` to allow several |

When `type` is empty it is worked out: options make a single or multiple choice question, `true` or `false` makes a true or false question, other text a short answer, and nothing an open answer.

`points` defaults to 1 (polls are always 0). `time` is in seconds. `tags` are separated by `;` or `,`.

Header names ignore case and accents, and these alternatives work:

| Column | Also accepted |
|---|---|
| `type` | type de question, tipo, النوع |
| `question` | prompt, text, énoncé, intitulé, pregunta, السؤال |
| `optionN` | choice N, choix N, opción N, خيار N, الخيار N |
| `correct` | answer, réponse, bonne réponse, respuesta, correcta, الإجابة, الإجابة الصحيحة |
| `points` | score, marks, barème, puntos, النقاط, الدرجة |
| `explanation` | feedback, explication, explicación, الشرح |
| `tags` | category, catégorie, mots clés, etiquetas, الوسوم |
| `time` | time limit, seconds, durée, temps, tiempo, الوقت |

Type and true/false words are also understood in French, Spanish and Arabic (`vrai`, `faux`, `verdadero`, `صح`, `خطأ`).

## JSON and `.airquiz`

```json
{ "airquiz": 2, "quiz": { "title": "…", "questions": [ … ] } }
```

The question shape is the `Question` type in `crates/core/src/model.rs`. A bare quiz object is accepted too, as are AirQuiz 1 files (`title`, and `questions` with `text`, `options`, `correct` or `correct_index`, `time`, `image`). In version 1 files a picture is kept when it is a `data:` URL.

A `.airquiz` file is a zip holding `quiz.json` in the envelope above and the pictures under `media/`, named after their image ids. Use it to move a quiz with its pictures; a `.json` file carries none.

## GIFT

Supported: titles, `//` comments, `$CATEGORY` (kept as a tag), `[html]` text, escapes, single and multiple choice with weights, true or false, short answer, numbers with `:tolerance` or `low..high`, matching, essay, feedback and general feedback (`####`, kept as the explanation).

A multiple choice question whose wrong answers all weigh `%-100%` is marked all or nothing; otherwise it gives partial credit.

## Aiken

Single choice only:

```
What is the capital of Algeria?
A. Oran
B. Algiers
ANSWER: B
```

## Moodle XML

`multichoice`, `truefalse`, `shortanswer`, `numerical`, `matching`, `essay` and `ordering`. Formatting is reduced to plain text. The first embedded picture of each text is kept.

## What each export keeps

| | `.airquiz` | JSON | CSV | GIFT | Aiken | Moodle XML |
|---|---|---|---|---|---|---|
| All question types | yes | yes | yes | no ordering or polls | single choice, true or false | no polls |
| Pictures | yes | no | no | no | no | yes, not on the right of a pair |
| Points | yes | yes | yes | no | no | yes |
| Explanation | yes | yes | yes | yes | no | yes |
| Tags | yes | yes | yes | first one | no | yes |
| Time limit | yes | yes | yes | no | no | no |

Anything that is left out is reported with the question number.

## Session reports

| Format | Content |
|---|---|
| CSV | one row per participant: name, join details, status, score, times, then the points for each question |
| XLSX | sheets `Results`, `Questions` and `Answers` |
| HTML | a printable A4 page with the summary, score distribution, results and question analysis; no scripts and nothing loaded from elsewhere |

Removed participants are listed but not counted in statistics. Text that a spreadsheet would treat as a formula is written as plain text (CSV cells get a leading apostrophe).

- **Average score** of a question is the mean share of its points among everyone who was given it. A blank counts as zero; answers not yet marked are left out.
- **Discrimination** is that figure for the top 27% of the class minus the bottom 27%. It is shown from 10 participants.
- **Standard deviation** is the population value.
