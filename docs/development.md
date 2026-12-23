# Development

## Rules

- No comments in the code. Names say what it does, and these docs say why.
- Keep code that needs no operating system out of `src/win`, and test it.
- Never put a real desktop or a real recording in a screenshot.

## Commands

```
cargo test
cargo build --release
```

From Linux, build for Windows with `rustup target add x86_64-pc-windows-gnu`, the `mingw-w64` package, and `cargo build --release --target x86_64-pc-windows-gnu`.

Set `GHOST_DIR` to use another folder for recordings, settings and pictures while testing.

## Tests on real Windows

`tests/windows-smoke.ps1` runs the built app with made-up recordings, wins a race, uses the menu, and checks what was saved. It moves the mouse and presses keys, so run it on a spare machine. GitHub runs it for every push to `main` and keeps the screenshots.

## Helpers

- `cargo run --example fake <folder> 2026-12-22 36000000 10 1600 900` makes up ten minutes of recording from 10:00.
- `cargo run --example course <folder>` prints the race course for the latest recording.
- `cargo run --example logo 8 > ghost.pam` draws the ghost at 8 times its size.
- `cargo run --example drive "glide 600 300 400" click menu "keys 27"` moves the real mouse, opens the app's menu and presses keys. Windows only.

## Releasing

1. Raise the version in `Cargo.toml`, run `cargo build`, and update `CHANGELOG.md` and `docs/release-notes.md`.
2. Commit and push `main`, and wait for the tests.
3. Push a tag such as `v1.0.0`. GitHub tests again, builds the zip, and publishes the release.
