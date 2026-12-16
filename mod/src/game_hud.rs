//! None of the game's own UI over the FPV view: while a flight runs (and the game isn't paused),
//! every movie of the game's on screen (its HUD, the minimap, markers, popups, subtitles) is taken
//! off the screen each tick; when the flight ends or the game pauses they all go back. LeonidaFPV's own
//! movies are not in the game's list, so the OSD stays.

use alloc::vec::Vec;
use core::cell::UnsafeCell;

use zrox::{Game, GameMovie};

struct Hidden(UnsafeCell<Vec<GameMovie>>);
unsafe impl Sync for Hidden {}
static HIDDEN: Hidden = Hidden(UnsafeCell::new(Vec::new()));

fn hidden() -> &'static mut Vec<GameMovie> {
    // SAFETY: home thread only, like the flight.
    unsafe { &mut *HIDDEN.0.get() }
}

/// Called every tick: `hide` while flying and the game runs. When `keep_minimap` is true,
/// GTA VI's native `"minimap"` movie stays visible so its radar and GPS route remain active.
pub fn update(game: &Game<'_>, hide: bool, keep_minimap: bool) {
    let list = hidden();
    if hide {
        if keep_minimap {
            let mut i = 0;
            while i < list.len() {
                if list[i].name == "minimap" {
                    let m = list.remove(i);
                    let _ = game.show_game_movie(&m);
                } else {
                    i += 1;
                }
            }
        }
        for m in game.game_movies() {
            if keep_minimap && m.name == "minimap" {
                continue;
            }
            game.hide_game_movie(&m);
            if !list.iter().any(|h| h.component == m.component) {
                zrox::log!("leonidafpv: game UI \"{}\" hidden during the flight", m.name);
                list.push(m);
            }
        }
    } else if !list.is_empty() {
        for m in list.drain(..) {
            let _ = game.show_game_movie(&m);
        }
        zrox::log!("leonidafpv: game UI back");
    }
}
