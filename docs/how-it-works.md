# How it works

The code has no comments. This page holds the reasons.

## Files

| File | Job |
| --- | --- |
| `src/track.rs` | What a sample is, and where the ghost stands at any moment |
| `src/store.rs` | The recording format, and saving, loading and forgetting days |
| `src/recorder.rs` | Which mouse readings are worth keeping, and saving them |
| `src/screens.rs` | Moving a recording onto the screens you have now |
| `src/haunt.rs` | Who haunts you right now, and saying so |
| `src/race.rs` | Building a course and running a race |
| `src/trail.rs` | A day as a picture, and its distance |
| `src/settings.rs` | Choices, the settings file and the win streak |
| `src/sprite.rs` | Drawing the ghost, rings, trail and banner shapes |
| `src/win/mod.rs` | Start-up, the message loop, the hotkeys |
| `src/win/app.rs` | The app: ties the parts together and answers the menu |
| `src/win/spirit.rs` | One ghost on the desktop, with its trail and click ripple |
| `src/win/contest.rs` | A race on the desktop |
| `src/win/banner.rs` | Messages, and finding a free spot for them |
| `src/win/layer.rs` | See-through windows and text |
| `src/win/monitors.rs` | Listing the monitors |
| `src/win/shell.rs` | Tray icon, menu, start with Windows, folders, full-screen check |

Everything outside `src/win` has no Windows code, so its tests run on any system.

## Recording

A timer reads the mouse position about 64 times a second while something is happening, 20 times a second when all is still, and twice a second when both the ghost and recording are off. A sample is kept when the mouse moved and 30 ms have passed, or when a button was pressed. There is no keyboard or mouse hook, so the app can't slow input down.

Recording rests while an app is full screen. Games often hold the pointer in one place, which would only record noise.

Samples are written every 5 seconds. If that fails, they wait in memory and are tried again, even past midnight.

### File format

Each day is one file named like `2026-12-23.ghost`, made of 9-byte records, little endian:

| Bytes | Meaning |
| --- | --- |
| 4 | Milliseconds since local midnight |
| 2 | X, or a screen's left edge or width |
| 2 | Y, or a screen's top edge or height |
| 1 | Kind |

| Kind | Meaning |
| --- | --- |
| 0 | The mouse moved |
| 1 | A button was pressed |
| 2 | Position of the first screen in a new layout |
| 3 | Position of another screen in that layout |
| 4 | Size of the screen before it |

A layout is written before the first sample after a start, a new day, or a change of monitors.

A crash can leave part of a record at the end of a file, which would shift everything after it, so the leftover is cut off before the next write. The file is opened for writing rather than appending, because Windows refuses to shorten a file opened for appending.

### When the clock steps back

This happens when summer time ends, or when a wrong clock is corrected. The new samples replace the older ones that came later in the day, so the samples are always in time order and recording never stops.

### Forgetting

The newest seven recorded days are kept, counting today. The rule counts days instead of measuring age, and leaves days after today alone, so a wrong clock can't wipe everything. Only files whose name is exactly a date plus `.ghost` are ever deleted.

### Settings

`settings.txt` is written to a draft, flushed to the disk, and then renamed over the old one. If the file is ever damaged and doesn't say whether to record, recording stays off until you turn it on.

"Start with Windows" also reads the switch Task Manager keeps, so the tick is only there when Windows will really start the app.

## Replaying

"Yesterday" is the newest past day with something within 5 minutes of this time of day. So Monday can bring back Friday, and a late start yesterday doesn't mean an empty morning. When no day fits, the ghost is you, one minute ago.

Between samples the ghost glides. During a pause it holds still, fades out after 4 seconds, and fades back in just before it moves again.

If the screen a sample was recorded on is still there, nothing changes. If not, the position is stretched onto the screen that now covers the middle of the old one, or onto the main screen.

The ghost hides while an app is full screen, using the same signal Windows uses to hold back notifications.

## The race

1. Pauses longer than 250 ms are cut to 250 ms.
2. Clicks closer than 120 px to the last ring, or off every screen, are skipped.
3. The fastest streak of nine rings becomes the course. Four is the fewest. A streak where two rings would cover each other is only used when there is no other.

The course comes from the newest past day that has enough clicks, then from today, and then from a built-in practice course.

A winning run is saved in `best.run` with its day and rings. It becomes the ghost as long as that same course comes up. Reaching the last ring at the same moment as the ghost, or later, is a loss.

The player's path between two readings counts as a line, so a fast swipe through a ring is not missed. Esc is taken over only while a race is on.

## The trail picture

Lines are added up as light, so places you pass often glow brighter. Colour runs from the first sample of the day to the last, the short bar above the text is the key, and a ghost sits where the day stopped. The distance assumes 96 dots per inch at 100% scaling, so it is an estimate. A busy day takes a few seconds to draw, so it happens off the main thread and the ghost keeps moving.

## Drawing

Every visible thing is its own small see-through window that mouse clicks pass through. Moving a small window is cheap, while redrawing a full-screen one 60 times a second is not. The shapes are drawn in code at the scale of the monitor they are on.

Motion never redraws a picture. A click ripple is three rings drawn ahead of time and shown one after another, and the glow around the next race ring only changes how see-through it is.
