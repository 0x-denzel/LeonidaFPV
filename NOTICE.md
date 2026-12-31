# NOTICE

LeonidaFPV
Copyright (c) 2026 DeraFPV (Chidera Okonkwo), https://derafpv.com/

LeonidaFPV is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. It comes with no warranty. See `LICENSE` for the full text.

## Modification notice

LeonidaFPV is a modified version of LarpFPV (https://github.com/Printathan/LarpFPV). DeraFPV has modified it since 14 December 2026; `CHANGELOG.md` lists the changes.

The extra tricks, the LED lights and the support for the game's drone races are ported from Vice City FPV (https://github.com/bwcon/vice-city-fpv) and its libfpv fork (https://github.com/bwcon/libfpv), both by bwcon, GPL-3.0.

Native function names were checked against public references, including the NativeDB (CC BY 4.0). Only facts were used; no code was copied.

## Source code

https://github.com/0x-denzel/LeonidaFPV. The source for each release is the matching `v<version>` tag. Build instructions are in `BUILDING.md`.

## Third-party components

| Component | Licence | In the repo | In the release `licenses\` folder |
|---|---|---|---|
| libfpv | GPL-3.0, with parts under MIT | `refs/libfpv/LICENSE`, `refs/libfpv/LICENSE-MIT` (cloned at build time) | `libfpv-GPL-3.0.txt`, `libfpv-MIT.txt` |
| Betaflight (inside libfpv) | GPL-3.0 | `refs/libfpv/third_party/betaflight/LICENSE` | `GPL-3.0.txt` |
| SimITL (inside libfpv) | GPL-3.0 | `refs/libfpv/third_party/SimITL/LICENSE` | `GPL-3.0.txt` |
| INAV (inside the wing DLLs) | GPL-3.0 | `refs/inav/LICENSE` (cloned at build time) | `INAV-LICENSE.txt`, `INAV-AUTHORS.txt` |
| JSBSim (inside the wing DLLs) | LGPL-2.1, with Expat and GeographicLib under MIT | `refs/jsbsim/COPYING` (cloned at build time) | `JSBSim-LGPL-2.1.txt`, `JSBSim-Expat.txt`, `JSBSim-GeographicLib.txt` |
| Zstandard (inside libfpv) | BSD-3-Clause | `refs/libfpv/third_party/zstd/LICENSE` | `zstd-BSD.txt` |
| Z-ROX | GPL-3.0-or-later | `zrox/LICENSE` | `Z-ROX-LICENSE.txt` |
| vicerpf | MIT | `tools/zdr/LICENSE.vicerpf` | `vicerpf-MIT.txt` |
| VISE skate plugin | MIT | `tools/zdr/LICENSE.third-party` | `vise-skate-MIT.txt` |
| DJI Mavic 3 model, from "Mavic 3 Cine" by aurumjuda747 (https://sketchfab.com/3d-models/mavic-3-cine-60d4a042a6eb4a1e944b1af2d4e9368b) | Published on Sketchfab as CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/); its page says it was taken from DJI's website. Converted for this mod, with the propellers split off. Not under the GPL | `loader/quad/lfpv_mavic3_*.mesh`, `hero_mavic3` | `NOTICE.txt` |
| Pictures of the game's own drones in the menu | Rendered from Grand Theft Auto VI, artwork by Rockstar Games, not under the GPL. The models themselves are not included: the loader reads them from the player's own game (`loader/src/game_drones.rs`) | `hero_gta`, `hero_fluid75`, `hero_slayer` and `hero_nomade` in `mod/src/hero_assets/` (`.rle`) and `mod/movie/` (`.png`) | None |
| Quad model | CC0 | `tools/quad/README.md`, `tools/quad/NOTICE.txt` | `quad-CC0.md`, `quad-dependencies.txt` |
| DejaVu Sans | Bitstream Vera / DejaVu licence | `mod/movie/DejaVu-LICENSE` | `DejaVu-LICENSE.txt` |
| Betaflight OSD font | GPL-3.0 | `mod/movie/BFONT-README.md` | `Betaflight-font.md` |
| Saira, Saira Condensed | SIL OFL 1.1 | `mod/movie/Saira-OFL.txt` | `Saira-OFL.txt` |
| Chakra Petch | SIL OFL 1.1 | `mod/movie/ChakraPetch-OFL.txt` | `ChakraPetch-OFL.txt` |
| Open Sans | SIL OFL 1.1 | `mod/movie/OpenSans-OFL.txt` | `OpenSans-OFL.txt` |
| Noto Sans SC and Noto Sans JP (cut down to the characters the Chinese and Japanese menu text uses, resized, with Latin letters from Saira Condensed, renamed "Noto Sans SC LFPV" and "Noto Sans JP LFPV") | SIL OFL 1.1 | `mod/movie/NotoSansCJK-OFL.txt` | `NotoSansCJK-OFL.txt` |
| Open Sans LFPV (Open Sans cut down to the characters the Ukrainian menu text uses, resized, with Latin letters from Saira Condensed) | SIL OFL 1.1 | `mod/movie/OpenSans-OFL.txt` | `OpenSans-OFL.txt` |

## Additional terms: credit, names and logos

These terms add to the GPL as its section 7 allows. They cover the material DeraFPV added to LeonidaFPV, including the menu. The work of others keeps its own terms.

1. **Keep the credit (section 7(b)).** Copies and modified versions must keep the copyright notices and this file, and must keep this credit in their README and, if they have a menu, on its `ABOUT` page or the equivalent: "Based on LeonidaFPV by DeraFPV (Chidera Okonkwo), https://github.com/0x-denzel/LeonidaFPV".
2. **Say that it is modified (section 7(c)).** A modified version must be clearly marked as different from LeonidaFPV, and must not be presented as the original, as official, or as the work of someone who did not make it.
3. **Use your own name and logo (section 7(e)).** The LeonidaFPV and DeraFPV names, logos and wordmarks are not licensed under the GPL. A modified version must have its own name and branding, in the menu too. The names may be used to give the credit above and to say truthfully what a version is based on.

The menu's code is under the GPL like the rest, so it may be reused and changed under these terms.
