# Contributing to LeonidaFPV

You don't have to write code to help. Flying the mod and describing exactly what went wrong is just as useful.

## Report a problem

Send a [bug report](https://github.com/0x-denzel/LeonidaFPV/issues/new?template=bug.yml). The form asks for:

- the LeonidaFPV version from the menu's `ABOUT` page
- how you run the game: Vodka, Vodka Continued, Tequila (classic or native), Larp or another launcher, and its version
- your graphics card, resolution, frame rate, and whether frame generation is on
- the drone, the flight mode and the controller or radio
- what you did, what you expected and what happened, with a short video if it is something you see
- `LeonidaFPV.log`, `fpvhost.log` and `zrox.log` from the `mods\LeonidaFPV` folder

Copy the logs before you start the game again, because a new start can replace them. They can contain folder paths with your Windows user name, so look through them before you post.

Questions, ideas and flying talk go in [Discussions](https://github.com/0x-denzel/LeonidaFPV/discussions).

## Fly a playtest

[PLAYTESTING.md](PLAYTESTING.md) lists flights we can't do ourselves or that need a second opinion, such as the drone races, the wings and the shaking in orbit shots. Pick one, fly it and send a [playtest report](https://github.com/0x-denzel/LeonidaFPV/issues/new?template=playtest.yml) with your logs.

## Where else help is wanted

- **Launchers:** test the mod in launchers and versions we don't use ourselves.
- **Radios and gamepads:** tell us which ones work, and what their switches and dials show up as in `RADIO`.
- **Flight feel:** Betaflight blackbox logs from a real 5" quad, above all with throttle cuts from fast level flight. We want to tune the default 5" against a real one.
- **Frame rate:** compare the same flight on different graphics cards, with frame generation off and on.
- **Code:** pick an open issue, or propose something of your own.

Before you start on something large, open an issue or a discussion first. That way two people don't build the same thing, and you know whether it fits the mod.

## Change the code

1. Fork the repository and make a branch from `main`.
2. Follow [BUILDING.md](BUILDING.md). It covers the tools, each part of the build and the tests that run without the game.
3. Keep a pull request to one change.
4. Run the tests for the parts you touched, then fly the change in the game if you can.
5. Add a line under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md) if players will notice the change.
6. In the pull request, say what changed, which tests you ran, and what you flew and in which launcher. If you couldn't try it in the game, say so and someone else can.

| Folder | What it is |
|---|---|
| `mod/` | The part inside the game: menu, OSD, camera, effects (Rust), and the menu and OSD movie in `mod/movie` (Haxe) |
| `fpvhost/` | Flight, radio input, recording, analog video, and the OSD on screen while a video without it records (C and C++) |
| `loader/` | Starts the mod with the game (Rust) |
| `installer/` | The Setup program (Rust) |
| `patches/` | Our changes to libfpv, Betaflight and SDL |

A few things we keep to:

- Each control has one default. Other ways to do the same thing are bindings the player picks in `RADIO`.
- Fix the cause of a problem, not only what it looks like, and add a test when it can be tested without the game.
- The game is already heavy, so say what a new feature costs in frame rate.
- An OSD change in `mod/movie` also goes into `fpvhost/pilot_osd.h` or `fpvhost/pilot_styles.h`, which draw the same OSD while a video without it records.
- Don't add game files, or code and art you don't have the right to share.

## Send it back here

If you add or fix something, please open a pull request here instead of releasing a separate version. Everyone who flies the mod then gets it, and it keeps working with the next update. Contributors are credited by name in the release notes.

GitHub needs a fork for a pull request, so making one for that is fine.

If you do release your own version:

- **Credit LeonidaFPV.** Keep the copyright notices and [NOTICE.md](NOTICE.md), and put "Based on LeonidaFPV by DeraFPV (Chidera Okonkwo)" with a link to this repository in your README and in your menu's `ABOUT` page.
- **Say what you changed,** and don't present it as the original or as an official version.
- **Use your own name and logo.** The LeonidaFPV and DeraFPV names, logos and wordmarks are not yours to use, in the menu either.
- **Share your source code** under the GPL, as the licence requires.

[NOTICE.md](NOTICE.md) has the exact terms.

## Licence

LeonidaFPV is under the GPL, version 3 or later, with the terms in [NOTICE.md](NOTICE.md), and your contribution will be too. If you use someone else's work, name it and its licence there.
