# Protocol

The Rust types in `crates/core/src/model.rs` and `crates/core/src/protocol.rs` are the source of truth. TypeScript versions are generated into `apps/web/src/shared/api/types/` by `cargo test -p airquiz-core export_bindings`. Never edit those by hand.

All bodies are JSON unless noted. Every error is an `ApiError` with a stable `code`.

## Sign-in

Teachers hold an `airquiz_session` cookie: `HttpOnly`, `SameSite=Strict`, `Secure` when served over HTTPS. State-changing requests must carry the header `X-AirQuiz: 1`; a cross-site form cannot set it. WebSocket upgrades must have an `Origin` whose host equals `Host`.

- **Local mode** has one owner. `POST /api/auth/local` signs in without a password, only when the peer address is loopback, `Host` is `localhost`, `127.0.0.1` or `[::1]`, and there is no forwarding header. The host check defeats DNS rebinding.
- **Hosted mode** has named accounts. The first one is created with the setup token from the log. Teachers only ever see their own quizzes, sessions and media.

| Method and path | Body → result |
|---|---|
| GET `/api/health` | → `{status, version}` |
| GET `/api/auth/status` | → `AuthStatus` |
| POST `/api/auth/local` | → `User` |
| POST `/api/auth/login` | `LoginRequest` → `User` (local mode: username `teacher`) |
| POST `/api/auth/setup` | `SetupRequest` → `User` |
| POST `/api/auth/logout` | → 204 |
| POST `/api/auth/password` | `ChangePasswordRequest` → 204 |
| GET, POST `/api/users` | hosted admin: list, `CreateUserRequest` → `User` |
| PATCH, DELETE `/api/users/{id}` | hosted admin: `UpdateUserRequest` → `User`, 204 |

## Quizzes and images

| Method and path | Body → result |
|---|---|
| GET `/api/quizzes?q=` | → `QuizSummary[]`, newest first |
| POST `/api/quizzes` | `Quiz` (id and dates ignored) → `Quiz` |
| GET, PUT, DELETE `/api/quizzes/{id}` | `Quiz` → `Quiz`; 204. PUT with a stale `updated_at` → `conflict` |
| POST `/api/quizzes/{id}/duplicate` | → `Quiz` |
| POST `/api/quizzes/import?filename=` | raw file bytes → `ImportResult` |
| GET `/api/quizzes/{id}/export?format=` | `airquiz`, `json`, `csv`, `gift`, `aiken`, `moodle` → file |
| POST `/api/media` | raw image bytes, 5 MB max, PNG/JPEG/WebP/GIF by magic number → `ImageRef` |
| GET `/media/{id}` | → image, immutable. No sign-in: ids are unguessable content hashes |

## Sessions

| Method and path | Body → result |
|---|---|
| GET `/api/sessions` | → `SessionListItem[]` |
| POST `/api/sessions` | `CreateSessionRequest` → `Session` |
| GET, DELETE `/api/sessions/{id}` | → `SessionDetail`; 204 |
| PATCH `/api/sessions/{id}/settings` | `SessionSettings` → `Session`, lobby only |
| POST `/api/sessions/{id}/actions` | `SessionAction` → `Session` |
| POST `/api/sessions/{id}/participants/{pid}/actions` | `ParticipantAction` → 204 |
| PUT `/api/sessions/{id}/grades` | `GradeRequest` → `Response` |
| GET `/api/sessions/{id}/report` | → `SessionReport` |
| GET `/api/sessions/{id}/export?format=` | `csv`, `xlsx`, `html` (printable) → file |

A session keeps its own frozen copy of the quiz, so editing or deleting the quiz never changes a past or running session.

## Computer and network

| Method and path | Body → result |
|---|---|
| GET `/api/network` | → `NetworkStatus` |
| POST, DELETE `/api/network/share` | `ShareRequest` → `NetworkStatus` |
| GET `/api/qr.svg?data=` | → SVG, 512 characters max |
| GET, PUT `/api/settings` | `AppSettings` |
| GET `/api/backup` | → `.zip` of the database and images |
| POST `/api/restore` | raw `.zip` → 204, local mode only |
| POST `/api/quit` | → 204, local mode, host computer only |

Until the teacher shares, the server listens on loopback only. Sharing opens a second listener on the chosen address (port 80 if free, else 8000 to 8019); stopping closes it and its connections.

## Joining

| Method and path | Body → result |
|---|---|
| GET `/api/join/{code}` | → `JoinInfo` |
| POST `/api/join/{code}` | `JoinRequest` → `JoinResponse` |

A participant is a name plus their field values, compared ignoring case and repeated spaces. If that participant already exists, `rejoin` decides: `automatic` issues a new token at once, `approve` returns `pending: true` and asks the teacher. Capacity counts new participants only.

## `/ws/play`

1. Client sends `hello` with its token within 10 seconds.
2. Server sends `welcome`, then `paper` (exam running), `live` (live running) or `results` (released).
3. Client sends `answer`; server stores it, **commits, then** sends `ack` with the same `seq`. A client keeps every unacknowledged answer in local storage and resends after reconnecting. A lower `seq` than the stored one is acknowledged and ignored, so replays are harmless.
4. Answers are accepted up to 3 seconds after a participant's own deadline.
5. Clients ping every 15 seconds; the server drops a socket silent for 45. Reconnect with full-jitter backoff from 0.5 to 8 seconds.

`server_time` lets clients correct their own clock. Never trust the device clock for the deadline.

A second connection with the same token replaces the first, which gets `bye: replaced` and must not reconnect by itself.

## `/ws/teach`

`watch` a session to get a `snapshot`, then coalesced `delta`s, plus `live` in live mode. `network` messages arrive whether or not a session is watched.
