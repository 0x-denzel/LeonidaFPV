<p align="center">
  <img src="docs/cover.jpg" alt="LeonidaFPV cover art: FPV pilots, radios and drones over Leonida at sunset" width="100%">
</p>

<div align="center">

# LeonidaFPV

**Fly a real Betaflight FPV drone across Grand Theft Auto VI on PC with your own radio or gamepad.**

By **[DeraFPV](https://derafpv.com/leonidafpv/)** (Chidera Okonkwo)

<p>
  <a href="https://github.com/0x-denzel/LeonidaFPV/releases/tag/v1.4.0"><img src="https://img.shields.io/badge/Version-v1.4.0-ff3d8b?style=for-the-badge" alt="Version v1.4.0"></a>
  <a href="https://github.com/0x-denzel/LeonidaFPV/releases"><img src="https://img.shields.io/github/downloads/0x-denzel/LeonidaFPV/total?style=for-the-badge&color=ff8a3d&label=Downloads" alt="GitHub Downloads"></a>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/Changelog-v1.4.0-4fd1c5?style=for-the-badge" alt="Changelog"></a>
  <a href="https://derafpv.com/leonidafpv/"><img src="https://img.shields.io/badge/Website-derafpv.com-1c161e?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Official Website"></a>
  <a href="https://derafpv.com/blog/how-to-fly-fpv-drone-in-gta-vi-leonidafpv-mod/"><img src="https://img.shields.io/badge/Setup%20Guide-Read%20Post-ff8a3d?style=for-the-badge" alt="Setup Guide"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-4fd1c5?style=for-the-badge" alt="GPL-3.0 License"></a>
  <a href="https://ko-fi.com/derafpv"><img src="https://img.shields.io/badge/Ko--fi-Tip%20Me-ff3d8b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi"></a>
</p>

<p>
  <a href="https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.4.0/LeonidaFPV-v1.4.0-Setup.exe"><img src="https://img.shields.io/badge/Download%20v1.4.0-Setup.exe%20(Recommended)-ff3d8b?style=for-the-badge&logo=windows&logoColor=white" alt="Download Setup.exe"></a>
  &nbsp;
  <a href="https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.4.0/LeonidaFPV-v1.4.0.zip"><img src="https://img.shields.io/badge/Download%20v1.4.0-Portable%20ZIP-1c161e?style=for-the-badge" alt="Download Portable ZIP"></a>
</p>

</div>

---

LeonidaFPV lets you fly a real Betaflight FPV drone through **Grand Theft Auto VI on PC** using your own USB radio or gamepad, from tight cinewhoop lines down Ocean Drive to full-send 5-inch skyscraper dives across Leonida.

Under the hood it runs a real Betaflight flight controller through `libfpv` and `SimITL`, so your rates, PIDs, propwash, voltage sag, and muscle memory carry straight over from the field and the simulators you already fly.

## In the Game

<table>
  <tr>
    <th width="50%">Freestyle tricks and combos</th>
    <th width="50%">Antigravity A1 OSD, returning to home</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-freestyle-trick-combos.jpg" alt="Night freestyle in LeonidaFPV with a x4 combo, trick list and score" width="100%"></td>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-antigravity-a1-osd-return-to-home.jpg" alt="Antigravity A1 OSD over Vice City at sunset during Return to Home" width="100%"></td>
  </tr>
  <tr>
    <th>DJI Avata 2 OSD</th>
    <th>Goggles and radio on your character</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-dji-avata-2-osd.jpg" alt="DJI Avata 2 OSD with gimbal ladder and stick overlay above a highway junction" width="100%"></td>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-pilot-goggles-and-radio.jpg" alt="Jason wearing FPV goggles and holding a radio beside a red car" width="100%"></td>
  </tr>
  <tr>
    <th>Launch it from the in-game phone</th>
    <th>Pick your drone in the in-game menu</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-in-game-phone-app.jpg" alt="LeonidaFPV app selected on the in-game phone" width="100%"></td>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-mod-menu-drone-selection.jpg" alt="LeonidaFPV in-game menu on the Drone tab with the Freestyler 5 inch quad and its specs" width="100%"></td>
  </tr>
  <tr>
    <th>Camera mode with zoom</th>
    <th>Grid for framing shots</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-camera-mode-zoom-osd.jpg" alt="Camera mode over a waterfront path in Vice City at sunset, with the zoom level under the tilt scale" width="100%"></td>
    <td><img src="docs/screenshots/gallery/leonidafpv-gta-vi-fpv-drone-camera-framing-grid.jpg" alt="3x3 and diagonal framing grid over buildings seen from straight above at night" width="100%"></td>
  </tr>
</table>

## Features

| Category | What's Included in v1.4.0 |
| :--- | :--- |
| **F12 / `2` Menu & Phone App** | Framed 5-tab Scaleform menu (`F12` or `2`) with **8 interface languages** (English, Español, Português BR, Français, Deutsch, 简体中文, 日本語, Українська), mouse-wheel scrolling across tabs and Saved FPV Spots, direct `FLY -> Flight mode` toggle, and a circular Vice Sunset **LeonidaFPV** tile inside GTA VI's in-game smartphone. |
| **3D Radio Setup & Controls** | Liftoff-style guided 3D calibration for any USB-HID radio (**ExpressLRS**, **EdgeTX**, **DJI FPV Remote Controller 3**), Xbox/PlayStation gamepads that fly without calibration, Stick Mode 1–4 on radios and gamepads, `Hold 0.8s` arming safety, stick arming for radios without a spare switch, and plain-English switch binding (`Arm`, `Angle`, `Acro`, `Flip upright`, `Turtle`, `Reset`, `Beeper`, `RTH`, `Toggle OSD`, `Zoom`, `Tilt`, `Gimbal dial`). |
| **5 OSDs & 4:3 Analog Feed** | Switch live between **Antigravity A1** (1:1 Vision Goggles HUD with FreeMotion/FPV horizon, circular radar & downward vision sensing), **DJI Avata 2** (53-tick gimbal ladder), **DJI O4**, **Betaflight** (`LEONIDAFPV`, single crosshair), and **Simple** HUD, or enable **Analog 4:3** RF video with navigable long-range static (`~50%` cap). |
| **14 Quads & 2 Wings** | Custom 377 g **DJI Avata 2** 3D cinewhoop with animated props and `-85°` to `+75°` live gimbal dial control, alongside 5" freestyle/race quads, 65 mm / 75 mm whoops, and 7" cruisers with `0.22×` LiPo battery drain pacing. |
| **33 Tricks, Combos & High Score** | Detects Knife Edges, Immelmanns, Orbits, Wall Taps, Perches, Backflips, Frontflips, Rolls, Double/Triple flips, Split-S, Power Loops, Matty Flips, Inverted Yaw, Power Dives, Yaw Spins, Rewinds, Juicy Flicks, Baranis, Stalls, Wall Rides, Building Dives, Proximity Skims, and Gaps up to `×10`, saving your all-time `HIGH SCORE` in `highscore.txt`. |
| **Distance-Adaptive RTH** | Auto-flips upright if inverted, climbs, cruises back up to `55 m/s`, flares down a smooth S-curve to a `4 m` landing offset beside your character, holds full disarm on touchdown until you cycle Arm, and cuts off at `0%` battery—with instant stick takeover. |
| **Camera Mode & Video Recording** | A third flight mode that flies a **DJI Mavic 3**: it brakes and holds its place when you let go of the sticks, and the picture stays level, at Cine, Normal or Sport speed. It swaps with your own drone in the air. Zoom from `1x` to `10x`, and frame your shots with a 3x3 or diagonal grid that stays out of your videos. Press `V` to save an MP4 with the game's sound, with or without the OSD. |
| **Wings, Drone Races & LEDs** | Fly the **TBS Chupito** and **Mojito GT** wings on INAV, take the game's own drone races with your own quad, rates and radio, and light the ground with your drone's LEDs. |
| **Water Splashes & Damage** | Every drone splashes when it goes into the water. The Mavic 3, Avata 2 and both wings sink and come back in the air a moment later, unless you turn `Water damage` off in `FLY`. |
| **GTA VI Compass & Spots** | Unified 1:1 GTA VI–style **Direction Radar** (`On | Off`) with warm amber `(H)` Home Point badge, 4-arc teal map-pin waypoint, in-view `(H)` downward Player Marker + edge chevrons, pause-map ped blip, and streaming-safe `FLY → Saved FPV spots` (`spots.txt`). |
| **Rates, Hotkeys & Replay** | Tune Betaflight/Raceflight/KISS/Actual/Quick curves live, paste/edit Betaflight CLI `set` rates in `RADIO → ADVANCED`, toggle persistent `Air mode`, switch hotkeys (`F-Keys` / `Numbers 1–5` / `Custom`), and watch `.fpvrec` replays from goggles or free camera (`libfpv 1.10.0`). |
| **Living Streets & War Mode** | Jason and Lucia equip physical FPV goggles and hold a radio in the world, peds duck or scatter, cars knock the drone around or carry it on roofs, and optional **War mode** turns impacts into an orbiting blast cam. |

## Requirements & Install

- **Game:** Grand Theft Auto VI on PC (Windows)
- **Launcher:** Works with Vodka (0.7.0 or later), Vodka Continued, Tequila, and compatible Larp-based launchers (Larp, Darner, Victory, CNF), also when AmericasLauncher starts them. Requires game build 1.0.2.1. Vodka Continued and Tequila need v1.3.1 or later. Tequila's experimental native renderer works too, tested on Tequila 0.8.1.
- **Controller:** A USB-HID FPV radio (ExpressLRS, EdgeTX, DJI RC 3), or an Xbox / PlayStation gamepad

> [!TIP]
> **Option 1 — Windows Installer (Recommended):** Close GTA VI and your runner, run [`LeonidaFPV-v1.4.0-Setup.exe`](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.4.0/LeonidaFPV-v1.4.0-Setup.exe), select your detected runner folder(s), and click **Install**. Existing `leonidafpv.ini`, `spots.txt`, `QuadCache`, and radio profiles are preserved automatically.

<details>
<summary><strong>Option 2 — Manual Portable ZIP Install</strong></summary>

1. Close GTA VI and your runner.
2. Download [`LeonidaFPV-v1.4.0.zip`](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.4.0/LeonidaFPV-v1.4.0.zip).
3. Extract `LeonidaFPV.dll` and the `LeonidaFPV/` folder into your runner's `mods/` directory (e.g., `Larp\mods\` or the `mods\` folder beside `vodka.exe`, `vodka-continued.exe` or `tequila.exe`).
4. Start the game as usual.

</details>

## Quick Controls

> [!TIP]
> **Both key sets work at the same time by default:** On first launch, you can use either **`F-Keys`** or top-row **`1`–`5`** without changing any settings. If you're on **Darner** (where `F1`–`F3` and `F12` are used by the runner), just use **`1`–`5`**—or pick **`Numbers`** only in `F12 / 2 → RADIO → ADVANCED → Hotkeys`.

| Action | `F-Keys` (Default) | `Numbers` (Also Active) | Gamepad / Radio |
| :--- | :--- | :--- | :--- |
| **Take off / Park / Fly on** | `F2` (hold `0.6s` fresh drone) | `1` (hold `0.6s` fresh drone) | Phone **LeonidaFPV** tile |
| **Open / Close Mod Menu** | `F12` | `2` | `Start` / Menu button |
| **Outside / LOS Camera** | `F1` (tap / hold `0.6s`) | `4` (tap / hold `0.6s`) | — |
| **Chase Camera** | `Ctrl+F1` | `Ctrl+F1` | — |
| **Record Video** | `V` | `V` | Gamepad `Back` / bound radio switch |
| **Tilt Camera Up / Down** | `PgUp` / `PgDn` | `PgUp` / `PgDn` | D-pad right / left, or `R2` / `L2` in Camera mode / gimbal dial |
| **Zoom In / Out (Camera mode)** | `+` / `-` | `+` / `-` | D-pad up / down / bound radio control |
| **Flip Upright / Save Spot** | `F3` (hold on foot/map = spot) | `3` (hold on foot/map = spot) | Gamepad `B` / `○` |
| **Return to Home (RTH)** | `R` | `5` | Bound radio switch |
| **Arm** | `Enter` (keyboard flying only) | `Enter` (keyboard flying only) | Gamepad `A` / `✕`, or the Arm switch you bind on a radio. With none bound: throttle down + yaw right for about 1 s (yaw left on the ground disarms) |
| **Turtle Mode** | `T` (keyboard flying only) | `T` (keyboard flying only) | Gamepad `Y` / `△`, or the switch you bind |
| **Clear Bound Control** | `Delete` or Right-click in `RADIO → CONTROL` | `Delete` or Right-click | — |

> `F2` or `1` in the air leaves your drone hovering while you walk around as your character. Tap it again to fly on. A wing comes down instead.
>
> `F4` is left unbound to prevent VISE clashes (the legacy developer UI lives under `RADIO → ADVANCED → Legacy PID / CLI UI`). Switch to `Numbers`-only or bind custom keys anytime in `F12 / 2 → RADIO → ADVANCED → Hotkeys`.

## Guides & Tools

- **Step-by-Step Setup & Flight Guide:** [How to Fly an FPV Drone in GTA VI with the LeonidaFPV Mod](https://derafpv.com/blog/how-to-fly-fpv-drone-in-gta-vi-leonidafpv-mod/)
- **Official Mod Page & Interactive OSD Preview:** [derafpv.com/leonidafpv](https://derafpv.com/leonidafpv/)
- **Release History:** [CHANGELOG.md](CHANGELOG.md) · [GitHub Releases](https://github.com/0x-denzel/LeonidaFPV/releases)
- **Companion Browser Tools:** [DJI RC 3 Tester](https://derafpv.com/tools/dji-rc3-controller-tester/) · [Generic EdgeTX / USB Radio Tester](https://derafpv.com/tools/fpv-controller-tester/) · [DJI Goggles 3 & O4 OSD Explorer](https://derafpv.com/tools/dji-goggles-3-osd/)

## Coming Soon

- **Multiplayer & Live Spectating:** Fly with friends in the same Leonida session, see each other's drones and spinning props in real time, and tune into another pilot's live goggles feed.
- **Community Races & Gates:** Shared race starts, Top Fun courses, timed FPV gates through Vice City and the Keys, ghost replays, and community lap leaderboards.
- **PS5 Support:** Investigating PS5 runner compatibility and DualSense / USB radio workflows so console players can fly LeonidaFPV alongside PC pilots.

## Contributing

Bug reports, test flights and code are all welcome. [PLAYTESTING.md](PLAYTESTING.md) lists flights you can pick and report on, and [CONTRIBUTING.md](CONTRIBUTING.md) covers everything else.

## Support LeonidaFPV

LeonidaFPV is 100% free and open source. If you enjoy flying across Leonida or it saved you setup time, consider leaving a tip to help fund ongoing updates, new airframe presets, and upcoming multiplayer & race features!

<p>
  <a href="https://ko-fi.com/derafpv"><img src="https://img.shields.io/badge/Support%20on%20Ko--fi-Tip%20Me%20☕-ff3d8b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Tip me on Ko-fi"></a>
</p>

## Credits & Licence

LeonidaFPV is made by **[DeraFPV](https://derafpv.com/)** (Chidera Okonkwo). It is a fork of [LarpFPV](https://github.com/Printathan/LarpFPV) and is built on [libfpv](https://github.com/hammerill/libfpv) by Hammerill, [SimITL](https://github.com/AJ92/SimITL), and [Betaflight](https://github.com/betaflight/betaflight). The wings fly on [INAV](https://github.com/iNavFlight/inav) and [JSBSim](https://github.com/JSBSim-Team/jsbsim). The extra tricks, LED lights and drone race support come from bwcon's Vice City FPV.

LeonidaFPV is an independent fan project and is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, or DJI.

Licensed under **GPL-3.0 or later**. A modified version must credit LeonidaFPV and use its own name and logo: [NOTICE](NOTICE.md) has those terms and the third-party licences. See [LICENSE](LICENSE) for the full licence, and [BUILDING](BUILDING.md) to build from source.
