# Contributing

Bug reports, translations, documentation and code are all welcome. For anything large, please open an issue first so we can agree on the shape of it.

## Set up

You need Rust (stable), Node 24, and a C compiler for SQLite: Visual Studio Build Tools on Windows, Xcode command line tools on macOS, `build-essential` on Linux. The desktop app on Linux also needs [Tauri's packages](https://tauri.app/start/prerequisites/).

```bash
cd apps/web && npm ci && npm run build && cd ../..

cargo run -p airquiz-cli -- demo --data-dir data          # invented quizzes and results
cargo run -p airquiz-cli -- serve --mode local            # then open the address it prints
cargo run -p airquiz-desktop                              # or the desktop app
```

To work on the screens, keep the server running with `--listen 127.0.0.1:7319` and start `npm run dev` in `apps/web`. Without a server, add `?mock` to the address to use made-up data.

## Before a pull request

```bash
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test
cd apps/web && npm run lint && npm run typecheck && npm test && npm run build
```

If you change `crates/core/src/model.rs` or `protocol.rs`, `cargo test` also rewrites the TypeScript types. Commit them too.

## What we care about

- **An answer is never lost.** Changes to saving, reconnecting or timing need a test.
- **Participants never receive an answer key** before results are released.
- **It stays light.** Old phones on weak Wi-Fi are the normal case. New dependencies in the student app need a good reason.
- **[Design](docs/DESIGN.md)** is short and binding.
- **Every string exists in all four languages.** If you cannot write one of them, use English there and say so in the pull request.

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
