# Playtests you can pick

These are flights we can't do ourselves, or that need more than one person to confirm. Pick any of them, fly it, and send a [playtest report](https://github.com/0x-denzel/LeonidaFPV/issues/new?template=playtest.yml). You don't have to reserve one: two reports from different PCs tell us more than one. "It worked fine" is a useful result too.

If something breaks that isn't on this list, send a [bug report](https://github.com/0x-denzel/LeonidaFPV/issues/new?template=bug.yml) instead.

## Before you fly

1. Install the [latest release](https://github.com/0x-denzel/LeonidaFPV/releases/latest) and check the version on the menu's `ABOUT` page.
2. Save your game.
3. Note your frame rate, and whether frame generation is on.

## After you fly

1. Close the game, and copy the logs before you start it again, because a new start can replace them. They are in the `mods\LeonidaFPV` folder of your launcher: `LeonidaFPV.log`, `fpvhost.log` and `zrox.log`.
2. Look through them before you post. They can contain folder paths with your Windows user name.
3. If it's something you see, add a short video. `V` starts and stops a recording, and the videos are in `Videos\LeonidaFPV`.

## Shaking and freezes

This is the problem we most want to solve, and we don't know the cause yet.

| Test | What to do | What to tell us |
|---|---|---|
| **P1. Freeze without the mod** | Close the game and move `LeonidaFPV.dll` out of the `mods` folder. Start the game and turn the camera slowly on foot for two minutes. Put the file back and do the same again, still on foot. | We see a freeze of about 0.1 seconds every 7 to 8 seconds. Do you see it with the mod, without it, or both? |
| **P2. Orbit** | In Camera mode, circle a parked car for 30 seconds at 1x and again at 5x, once slowly and once at full stick. Record it. | Does the car shake in the picture? At which zoom and speed? |
| **P3. Straight flight** | Fly along a road at an even speed for 30 seconds in Acro, then in Camera mode with the camera pointing down. Do it with frame generation off, then on. | Is it smooth, and what was the frame rate each time? |

## Things we can't test ourselves

| Test | What you need | What to do |
|---|---|---|
| **P4. Drone races** | A save where the game's drone races are open | Start a race with `FLY → Fly drone races` on. Your own drone should wait at the start line until you arm and raise the throttle. Do the gates and the timer count, does `R` put you back on your line, and does the game show its own result at the finish? Try a pause, a retry and quitting too. |
| **P5. Gamepad stick modes** | An Xbox or PlayStation gamepad, and a pilot used to Mode 1, 3 or 4 | Unplug your radio and set `Stick mode` in `RADIO`. Do all four directions match your mode, and is it still set after a restart? |
| **P6. Arming with the sticks** | A radio, best of all one without switches | Leave `Arm / Disarm` empty in `RADIO → CONTROL`. Throttle down and yaw right for a second should arm. After landing, throttle down and yaw left should disarm. In the air, the same sticks must not stop the motors, so try that high up. |
| **P7. HDR** | An HDR screen with HDR on in the game | Turn on each `Grid` in `CAMERA` and look at it over bright sky and dark streets. Are the lines easy to see, and does the OSD look right? |
| **P8. Other PCs and launchers** | An AMD or Intel graphics card, or a launcher other than Vodka and Tequila | Open the menu, fly for five minutes, switch `Analog` on and off, and record a short video. Does all of it work? |
| **P9. Real 5" quad** | A Betaflight blackbox log from your own quad | Cut the throttle from fast level flight a few times. We want to compare how it falls and slows down with the 5" in the mod. |

## Needs a second opinion

| Test | What to do |
|---|---|
| **P10. Wings** | Fly the Chupito or the Mojito GT. Arm at idle, then raise the throttle past 30% to launch. Try Acro, Manual, Loiter and Home. |
| **P11. Menu languages** | Go through every tab in your own language. Tell us about wrong or odd words and text that is cut off. |
| **P12. Tequila native** | Fly an orbit in Camera mode, then quit from the game's own menu. Does it close without a crash? |
| **P13. Air mode** | In Acro, cut the throttle in the air and flick a roll, with `Air mode` on and then off. It should stop cleanly when on, and wobble a little when off. |
| **P14. Landing on a car** | Land on a parked car, then on one that drives, with the throttle at zero. Does the drone stay on? |
| **P15. Hard tricks** | Try a Wall Tap, an Orbit and a Perch. Does the trick counter notice them? |

A test leaves this list once enough reports agree.
