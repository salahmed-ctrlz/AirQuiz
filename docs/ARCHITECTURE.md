# Architecture

One Rust server, embedded in two programs: a desktop app for teachers and a command-line binary for Docker and servers. It stores everything in one SQLite file and serves two small web apps from its own executable.

```
apps/desktop  Tauri window, tray, installer ─┐
crates/cli    `airquiz serve|load-test|demo` ─┴─> crates/server ─> crates/store ─> SQLite
                                                     │   └───────> crates/net   ─> Wi-Fi, mDNS, QR
                                                     └───────────> crates/core  (pure logic)
apps/web      student app at /, teacher app at /teacher, embedded in the server
```

| Part | Rule |
|---|---|
| `core` | No I/O, clock or network. Papers, marking, validation, statistics, file formats. Defines every shared type. |
| `store` | The only place with SQL. |
| `net` | Everything that differs between operating systems. |
| `server` | HTTP, WebSockets, sign-in, live sessions. |
| `apps/web` | Preact. Student and teacher are separate bundles; `src/shared` holds only what both need. |

## Why these choices

- **Rust, one process.** A teacher runs one program with nothing to install first. Memory stays in the tens of megabytes.
- **The desktop window shows the same web app** a browser would, over loopback HTTP. There is one teacher interface, not two.
- **SQLite in WAL mode with one writer thread.** An answer is acknowledged only after its commit. Answers arriving together share a commit.
- **Sessions freeze their quiz.** Edits never reach back into a past exam.
- **Plain WebSockets with acknowledgements,** not a framework: the student app stays under 40 KB of JavaScript, gzipped.
- **Images are shrunk in the teacher's browser** before upload, so neither the server nor the phones handle large files.
- **Not shared until asked.** The server listens on loopback until the teacher picks a network.

## Not goals

Proctoring, surveillance or lockdown browsers. AirQuiz is for classrooms where a teacher is present.
