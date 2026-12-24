<p align="center">
  <img src="assets/readme/banner.png" alt="Yesterday's Ghost. Your mouse, haunted by you." width="800">
</p>

<p align="center">
  <b>A ghost cursor for Windows that does today what your mouse did yesterday. You can race it.</b>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-b0d6ff" alt="MIT licence"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-cfb0ff" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/made%20with-Rust-ffbd94" alt="Made with Rust">
  <a href="https://github.com/JlordS32/yesterdays-ghost/actions/workflows/test.yml"><img src="https://github.com/JlordS32/yesterdays-ghost/actions/workflows/test.yml/badge.svg" alt="Tests"></a>
</p>

<p align="center">
  <a href="#get-it">Get it</a> · <a href="#race-yourself">Race yourself</a> · <a href="#your-day-as-a-picture">Pictures</a> · <a href="#what-it-records">Privacy</a> · <a href="#docs">Docs</a>
</p>

<p align="center">
  <img src="assets/readme/haunt.gif" alt="A see-through ghost cursor replays yesterday's mouse movement on a desktop while the real cursor works" width="800">
</p>

It's 10:42. Yesterday at 10:42 you were clicking around a spreadsheet. So is your ghost.

Yesterday's Ghost is a free, open source app for Windows 10 and 11. It records your mouse movement and replays it a day later as a second, see-through cursor on your screen, like a desktop pet made out of you.

## Get it

1. Download the zip from [Releases](https://github.com/JlordS32/yesterdays-ghost/releases) and unzip it anywhere.
2. Run `yesterdays-ghost.exe`. There is nothing to install.
3. Click the ghost by the clock for the menu. Windows may tuck it behind the <kbd>^</kbd> arrow, so drag it out to keep it in sight.
4. Turn on **Start with Windows** in the menu, so there is always a yesterday.

The app isn't signed yet, so Windows may say it protected your PC. Choose **More info**, then **Run anyway**.

On the first day there is no yesterday, so your ghost copies you one minute late.

## Race yourself

<p align="center">
  <img src="assets/readme/race.gif" alt="Numbered rings appear on the desktop and the player beats the ghost through them" width="800">
</p>

Press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>G</kbd>. The rings are your fastest streak of clicks from yesterday, and the ghost runs them just as you did, with long pauses cut out.

- Rest your mouse on **Start**, then touch the rings in order. You never click, so nothing on your desktop gets pressed.
- Win, and that run becomes the ghost to beat.
- Win on days in a row to grow a streak.
- <kbd>Esc</kbd> leaves the race.

## Invite the whole week

<p align="center">
  <img src="assets/readme/week.png" alt="Four ghosts in different colours on one desktop" width="800">
</p>

Pick **Haunted by**, then **The whole week at once**, and every day you have kept comes along. The four colours take turns.

## Your day as a picture

<p align="center">
  <img src="assets/readme/trail.png" alt="A day of mouse movement drawn as glowing lines, with gold dots for clicks" width="800">
</p>

**Save a mouse trail picture** draws a whole day, from blue when you started to gold when you stopped, with how far your mouse went. It is saved in your Pictures folder, which OneDrive may back up.

## The menu

| | |
| --- | --- |
| **Hide for an hour** | For meetings. While an app is full screen, the ghost hides and recording pauses by itself. |
| **Haunted by** | Yesterday, you one minute ago, or the whole week |
| **Looks** | Four colours, three sizes, trail on or off |
| **Record my mouse** | Turn it off and the ghost by the clock falls asleep |
| **Delete all recordings** | Every recording, your best run and your streak. Pictures you saved stay. |
| **Race keys** | If another app already uses Ctrl+Alt+G |
| **Start with Windows** | So there is always a yesterday |

## What it records

Where your mouse was, when you clicked, and the size of your screens. That's all.

It never records keys, window names, or what is on the screen. There is no internet code in the app. Recordings stay in `%LOCALAPPDATA%\YesterdaysGhost`, which holds the last seven days you used your PC. Older ones are deleted.

A trail picture shows where you moved and clicked, but not what you clicked on.

## Remove it

Turn off **Start with Windows**, choose **Delete all recordings**, then **Quit**. Delete the app and the folder `%LOCALAPPDATA%\YesterdaysGhost`.

## Docs

- [How it works](docs/how-it-works.md)
- [Development and releasing](docs/development.md)
- [Plan](docs/plan.md), with macOS and Linux
- [Changelog](CHANGELOG.md)

## Star history

<p align="center">
  <a href="https://www.star-history.com/#JlordS32/yesterdays-ghost&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/image?repos=JlordS32/yesterdays-ghost&type=date&theme=dark&legend=top-left">
      <img src="https://api.star-history.com/image?repos=JlordS32/yesterdays-ghost&type=date&legend=top-left" alt="Star history" width="700">
    </picture>
  </a>
</p>

---

MIT licence. The screenshots show the real app on a made-up desktop with made-up recordings.
