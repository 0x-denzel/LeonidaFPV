<p align="center">
  <img src="docs/cover.jpg" alt="LeonidaFPV cover art: FPV pilots, radios and drones over Leonida at sunset" width="100%">
</p>

# LeonidaFPV

By [DeraFPV](https://derafpv.com/leonidafpv/).

LeonidaFPV lets you fly a real Betaflight FPV drone through Grand Theft Auto VI on PC using your own radio or gamepad, from tight cinewhoop lines down Ocean Drive to full-send 5-inch skyscraper dives across Leonida.

Under the hood it runs a real Betaflight flight controller through `libfpv` and `SimITL`, so your rates, PIDs, propwash, voltage sag, and muscle memory carry straight over from the field and the sims you already fly.

## Download (v1.0.0)

- **Windows GUI Installer (recommended):** [LeonidaFPV-v1.0.0-Setup.exe](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.0.0/LeonidaFPV-v1.0.0-Setup.exe) — auto-detects Vodka, Larp, Darner, Victory, and CNF folders, preserves existing settings (`leonidafpv.ini`, `spots.txt`, `QuadCache`), and includes clean uninstall and update checks.
- **Portable Release ZIP:** [LeonidaFPV-v1.0.0.zip](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.0.0/LeonidaFPV-v1.0.0.zip)
- **Official Page & Interactive OSD/Radio Guides:** [derafpv.com/leonidafpv](https://derafpv.com/leonidafpv/)

## Features

- **5-Tab `F12` Scaleform Menu & Native Phone App:** Framed GTA-style mod menu (`F12` or `2`, plus `ABOUT` with 7 languages and Ko-fi QR) alongside a circular Vice Sunset **LeonidaFPV** tile inside GTA VI's in-game smartphone to launch or park on foot.
- **Guided 3D Radio Calibration & Switch Binding:** Liftoff-style step-by-step setup with interactive 3D controller prompts for any USB-HID radio (ExpressLRS, EdgeTX, RadioMaster, DJI FPV Remote Controller 3) or gamepad, Stick Mode 1–4 picker, `Hold 0.8s` arming safety, and plain-English bindings (`Arm`, `Angle`, `Acro`, `Turtle`, `Reset`, `Beeper`, `RTH`, `Toggle OSD`, `Gimbal dial`).
- **4 Switchable OSDs + 4:3 Analog Feed:** Cycle between **DJI Avata 2**, **DJI O4**, **Betaflight** (`LEONIDAFPV` craft/pilot telemetry, single crosshair), and **Simple** HUD, or turn on **Analog** 4:3 RF video with scanlines and distance-based signal breakup.
- **11 Drone Presets Including Custom 3D DJI Avata 2:** Fly a custom 377 g **DJI Avata 2** cinewhoop (with animated props and live `-85°` to `+75°` gimbal dial control), 5" freestyle quads, 65 mm and 75 mm whoops, and 7" quads with `0.22×` LiPo battery drain pacing.
- **Trick Combo Scoring & High Score:** Detects Backflips, Frontflips, Rolls, Double/Triple flips, Split-S, Power Loops, Matty Flips, Inverted Yaw, Power Dives, Proximity Skims, and Gaps with a 3-second combo chain up to `×10` and persistent `HIGH SCORE` tracking (`highscore.txt`).
- **Distance-Adaptive 3-Phase Return to Home (RTH):** Auto-flips upright if inverted, climbs, cruises fast back toward the pilot (up to `55 m/s` on long-range runs), flares along a smooth S-curve to a `4 m` landing offset beside your character, and auto-disarms—with instant stick takeover at any time and a 0% battery cutoff.
- **Direction Radar, Pilot Marker & Saved FPV Spots:** 4-way radar (`Compass`, GTA VI `Minimap`, `Both`, or `Off`), in-view cyan `PILOT` reticle, pause-map ped blip, and `FLY → Saved FPV spots` (add, inline rename, 1-click teleport, and delete in `spots.txt`).
- **Live Rates, Hotkeys & Flight Replay:** Tune Betaflight/Raceflight/KISS/Actual/Quick rates live, paste and edit Betaflight CLI `set` rates in `RADIO → ADVANCED`, toggle persistent `Air mode`, switch quick-action hotkeys between `F-Keys`, `Numbers (1–5)`, or `Custom`, and replay recorded `.fpvrec` flights from goggles or free camera (`libfpv 1.8.0`).
- **Living Streets, Pilot Gear & War Mode:** Jason and Lucia wear FPV goggles and hold a radio in the world, pedestrians duck or scatter, cars knock the drone around or carry it on roofs, and optional **War mode** turns impacts into an orbiting blast cam.

## Requirements

- Grand Theft Auto VI on PC (Windows)
- [Vodka](https://github.com/skuza-oss/vodka) 0.7.0 or later (recommended), or a compatible Larp / CNF runner (Larp, Darner, Victory, CNF)
- A USB-HID FPV radio (ExpressLRS, EdgeTX, DJI RC 3), or an Xbox / PlayStation gamepad

## Install

### Option 1: Windows Installer (Recommended)
1. Close GTA VI and your runner (Vodka / Larp / CNF).
2. Run [`LeonidaFPV-v1.0.0-Setup.exe`](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.0.0/LeonidaFPV-v1.0.0-Setup.exe).
3. Select your detected runner folder(s) and click **Install**.

### Option 2: Portable ZIP
1. Close GTA VI and your runner.
2. Extract `LeonidaFPV.dll` and the `LeonidaFPV/` folder from [`LeonidaFPV-v1.0.0.zip`](https://github.com/0x-denzel/LeonidaFPV/releases/download/v1.0.0/LeonidaFPV-v1.0.0.zip) into your runner's `mods/` directory (for example `Larp\mods\` or the `mods\` folder beside `vodka.exe`).
3. Start the game as usual.

## Quick Controls

| Action | Default Keys / Input |
| :--- | :--- |
| **Take off / Park / Fly on** | `F2`, `1`, or Phone **LeonidaFPV** tile (hold `0.6s` for fresh drone) |
| **Open Mod Menu** | `F12` or `2` (`F4` left unbound for VISE; legacy F4 UI in `RADIO → ADVANCED`) |
| **Outside / LOS Camera** | Tap `F1` for outside view, hold `F1` for pilot ground LOS tracking |
| **Flip Upright / Save Spot** | `F3` (or Gamepad `B` / `○`); hold `F3` on foot/map to save spot |
| **Return to Home (RTH)** | `R` or bound radio switch |
| **Turtle Mode / Arm** | `T` (`Y` / `△` / `AUX4`) · Arm via `Space` or bound switch (`Hold 0.8s`) |
| **Clear Bound Control** | `Delete` or Right-click inside `RADIO → CONTROL` |

> Quick-action hotkeys (`F-Keys`, top-row `Numbers 1–5`, or custom keys) can be changed anytime under `F12 → RADIO → ADVANCED → Hotkeys`.

## Guides

- **Step-by-Step Setup & Flight Guide:** [How to Fly an FPV Drone in GTA VI with the LeonidaFPV Mod](https://derafpv.com/blog/how-to-fly-fpv-drone-in-gta-vi-leonidafpv-mod/)
- **Official Mod Page & Feature Matrix:** [derafpv.com/leonidafpv](https://derafpv.com/leonidafpv/)
- **Companion Browser Tools:** [DJI FPV Remote Controller 3 Tester](https://derafpv.com/tools/dji-rc3-controller-tester/) · [Generic EdgeTX / USB Radio Tester](https://derafpv.com/tools/fpv-controller-tester/) · [DJI Goggles 3 & O4 OSD Explorer](https://derafpv.com/tools/dji-goggles-3-osd/)

## Coming Soon

- **Multiplayer & Live Spectating:** Fly with friends in the same Leonida session, see each other's drones and spinning props in real time, and tune into another pilot's live goggles feed.
- **Community Races & Gates:** Shared race starts, Top Fun courses, timed FPV gates through Vice City and the Keys, ghost replays, and community lap leaderboards.
- **PS5 Support:** Investigating PS5 runner compatibility and DualSense / USB radio workflows so console players can fly LeonidaFPV alongside PC pilots.

## Credits

LeonidaFPV is made by [DeraFPV](https://derafpv.com/) (Chidera Okonkwo). It is a fork of [LarpFPV](https://github.com/Printathan/LarpFPV), and is built on [libfpv](https://github.com/hammerill/libfpv) by Hammerill, [SimITL](https://github.com/AJ92/SimITL), and [Betaflight](https://github.com/betaflight/betaflight). The original upstream README is preserved in [LARPFPV-README.md](LARPFPV-README.md).

LeonidaFPV is an independent fan project. It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, or DJI.

## Licence

GPL-3.0. See [LICENSE](LICENSE).
