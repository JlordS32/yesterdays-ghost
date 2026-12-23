# How it works

The code has no comments. This page holds the reasons.

## Files

| File | Job |
| --- | --- |
| `src/track.rs` | What a sample is, and where the ghost stands at any moment |
| `src/store.rs` | Reading, writing and forgetting daily recordings |
| `src/race.rs` | Building a course and running a race |
| `src/sprite.rs` | Drawing the ghost, rings, trail and banner shapes |
| `src/win/mod.rs` | Start-up, the message loop, the hotkey |
| `src/win/app.rs` | The app: record, replay, race, menu actions |
| `src/win/layer.rs` | See-through windows and text |
| `src/win/shell.rs` | Tray icon, menu, start with Windows, open folder |

The first four have no Windows code, so their tests run on any system.

## Recording

A timer asks Windows for the mouse position about 64 times a second. A sample is kept when the mouse moved and 30 ms have passed, or when a button was pressed. There is no keyboard or mouse hook, so the app can't slow input down.

Each day is one file named like `2026-12-23.ghost`. A sample is 9 bytes, little endian:

| Bytes | Meaning |
| --- | --- |
| 4 | Milliseconds since local midnight |
| 2 | X, signed |
| 2 | Y, signed |
| 1 | 1 if a button was pressed, else 0 |

Samples are written every 5 seconds. A crash can leave half a sample at the end of a file, which would shift everything after it, so the leftover is cut off before the next write. Samples are sorted when loaded, because the clock can step back.

The newest seven recorded days are kept. Only files whose name is exactly a date plus `.ghost` are ever deleted.

## Replaying

The ghost comes from the latest day before today that has a recording, so on Monday it may be Friday's. It is placed where the mouse was at this time of day. Between samples it glides. During a pause it holds still, fades out after 4 seconds, and fades back in just before it moves again.

On the first day the ghost follows today's recording, one minute late.

## The race

1. Pauses longer than 250 ms are cut to 250 ms.
2. Clicks closer than 120 px to the last ring, or off every screen, are skipped.
3. The fastest streak of nine rings becomes the course. Four is the fewest.

The ghost runs its real recorded path at its real speed. The player's path between two readings counts as a line, so a fast swipe through a ring is not missed.

## Drawing

Every visible thing is its own small see-through window that mouse clicks pass through. Moving a small window is cheap, while redrawing a full-screen one 60 times a second is not. The shapes are drawn in code, so there are no image files to ship.
