<img src="assets/brand/icon-192.png" width="72" alt="">

# AirQuiz

Quizzes and exams for a room full of phones. The teacher runs one program and picks a network; everyone else scans a code and answers in their browser. It needs no internet, no accounts and no app on the phones.

[Download](https://github.com/salahmed-ctrlz/AirQuiz/releases/latest) · [Teacher guide](docs/TEACHER_GUIDE.md) · [Host it on a server](docs/HOSTING.md) · [Contribute](CONTRIBUTING.md)

![The class's answer sheet during an exam: one row for each person, one circle for each question](assets/screenshots/sheet.webp)

<p>
<img src="assets/screenshots/phone-picture.webp" width="24%" alt="A question with a picture on a phone">
<img src="assets/screenshots/phone-order.webp" width="24%" alt="Putting items in order on a phone">
<img src="assets/screenshots/phone-live-ar.webp" width="24%" alt="Choosing between pictures, in Arabic">
<img src="assets/screenshots/phone-results.webp" width="24%" alt="Results on a phone">
</p>

| Pick a network | Show the code |
|---|---|
| ![Choosing the network to share on](assets/screenshots/share.webp) | ![The projector view with the address, code and QR code](assets/screenshots/projector-code.webp) |

The people and results shown are invented.

## What it does

- **One program.** Install it, open it, choose **Share**, pick your network. Nothing else to set up.
- **A paper of their own.** In an exam, each person can get their own questions in their own order, with the options shuffled too.
- **Or all together.** In live mode the class answers one question at a time and sees the result on the projector.
- **Answers are not lost.** Each one is kept on the phone until the teacher's computer has saved it to disk. A phone that drops off the Wi-Fi or restarts carries on where it was.
- **See the whole room.** One row per person, one circle per question, filling in as they work.
- **Nine kinds of question:** one or several correct options, true or false, short answer, number, ordering, matching, written answer, and poll. Questions and options can have pictures.
- **Results you can use.** Marks, which questions were too hard, and exports to CSV, Excel or print.
- **Bring your questions.** Import from Excel, CSV, Moodle XML, GIFT or Aiken.
- **English, French, Arabic and Spanish,** with proper right-to-left layout.

It was made for university exams and works as well for a school class, a workshop, staff training or a club.

## Get it

| | |
|---|---|
| Windows | `AirQuiz_…-setup.exe`, or the portable zip to run from a USB stick |
| macOS | the `.dmg` |
| Linux | the `.AppImage` or `.deb` |
| Server | `docker compose up -d`, see [Hosting](docs/HOSTING.md) |

The programs are not code-signed yet, so Windows and macOS will warn you the first time. The [teacher guide](docs/TEACHER_GUIDE.md#the-warning-on-first-start) shows what to do.

## Good to know

- AirQuiz is for a room with a teacher in it. It counts how often someone leaves the quiz page, but it does not lock phones or watch anyone.
- On a local network the connection is not encrypted. Use a network you trust, or [host it](docs/HOSTING.md) behind HTTPS.
- Many school networks stop devices from reaching each other. [Networking](docs/NETWORKING.md) explains how to tell, and what to use instead.

## How it is built

A Rust server with SQLite inside, a Tauri window around it, and two small Preact apps, one for phones and one for the teacher. The whole thing is one file to run. [Architecture](docs/ARCHITECTURE.md) explains the parts and the reasons.

```bash
cd apps/web && npm ci && npm run build && cd ../..
cargo run -p airquiz-cli -- serve --mode local
```

Then open the address it prints. [CONTRIBUTING.md](CONTRIBUTING.md) covers the rest.

Version 1, in Python, was used in real exams at an Algerian university. It lives on the [`legacy/v1`](https://github.com/salahmed-ctrlz/AirQuiz/tree/legacy/v1) branch; version 2 is a complete rewrite of it and [opens its quiz files](docs/FORMATS.md).

## Licence

[MIT](LICENSE). Made by [Salah Eddine Medkour](https://salahmed-ctrlz.github.io/salaheddine-medkour-portfolio/).
