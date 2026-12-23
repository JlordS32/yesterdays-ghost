# Plan

Where the project goes after the small version. Three stages, with 1.0 as the launch.

## 1.0, Windows

**The ghost is always worth having on**

- If yesterday has nothing at this time of day, use the newest kept day that does, and else you from one minute ago.
- Choose who haunts you: the latest day, one minute ago, or the whole week at once.
- Hide by itself in full-screen games, films and presentations. Hide for an hour from the menu.
- Follow monitor changes: each recording knows its screens, and moves onto the ones you have now.
- Right size on every monitor, whatever its scaling.

**The race is worth doing daily**

- Your winning run becomes the next ghost, so each win raises the bar.
- Days in a row with a win, instant rematch, Esc to leave.
- A practice course for the first day.

**Something to share**

- Save a day's mouse trail as a picture, with the distance and clicks.

**Yours to control**

- Delete everything from the menu. The icon shows when recording is off.
- Ghost colour, size, trail and race keys.

**Ready to ship**

- Icon and version details in the exe, tests on real Windows for every push, and a zip built from a version tag.

## 1.1, more ways to get it

- winget package. It needs a public download first.
- Code signing, so Windows stops warning about an unknown publisher. It costs money, so it is Jaylou's choice.
- Save a won race as a GIF.

## 2.0, other systems

`track`, `store`, `race`, `sprite`, `settings` and `trail` have no Windows code. A port replaces `src/win`.

| System | Possible? | What it needs |
| --- | --- | --- |
| Linux with X11 | Yes | Shaped click-through windows, pointer polling, a tray icon |
| macOS | Yes | Click-through panels and a menu bar item. Needs a Mac to test |
| Linux with Wayland | Mostly no | Wayland does not let an app read the pointer outside its own windows |

## Not planned

Accounts, cloud sync, online leaderboards, or recording keys, windows or the screen. The recordings stay on the PC, and that is the promise.
