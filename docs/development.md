# Development

## Rules

- No comments in the code. Names say what it does, and these docs say why.
- Keep code that needs no operating system out of `src/win`, and test it.

## Commands

```
cargo test
cargo build --release
```

From Linux, build for Windows with `rustup target add x86_64-pc-windows-gnu`, the `mingw-w64` package, and `cargo build --release --target x86_64-pc-windows-gnu`.

Set `GHOST_DIR` to use another recordings folder while testing.

## Helpers

- `cargo run --example logo 8 > ghost.pam` draws the ghost at 8 times its size.
- `cargo run --example course <folder>` prints the race course for the latest recording.
- `cargo run --example drive "glide 600 300 400" click "keys 17 18 71"` moves the real mouse and presses keys, for testing on Windows.
