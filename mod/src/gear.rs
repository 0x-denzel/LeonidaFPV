//! Pilot gear: while the FPV view is on (pilot_gear On), the
//! character wears a native visor and holds a Boxer. Keep the clothing path for legacy mode.
//! A cap or glasses would stick through the visor, and nothing tells which items those are. The
//! game knows: putting its own headset on drops what is in the way, so that is worn for a moment
//! and taken off again. What is left is the outfit for the flight; the whole one comes back after.
//! One serialized reconciler: at most one outfit apply is outstanding, and each next step is
//! decided from what the ped wears and the last completed apply. Home thread only.

use alloc::vec::Vec;
use core::cell::UnsafeCell;

use zrox::appearance::{Item, Outfit};
use zrox::commands::Args;
use zrox::{Game, ScriptHandle};

/// (hash, handler RVA the static reading found): bone index by bone hash.
const BONE_INDEX: (u64, usize) = (0x3893_edb1_4535_7016, 0x03c0_9b00);
/// joaat32 bone name of the right hand's prop bone.
pub const PH_R_HAND: u32 = 0x81d2_d8be;
/// The variant every worn item had in testing (0x44e21c90); variant 0 is refused.
const WORN_VARIANT: u32 = 1_155_669_136;
/// gogglestech catalogue preset id: a black VR-style headset; the game drops the cap for it.
const GOGGLES: u32 = 0xbea2_cbb6;
/// Restore (and put-on) submissions per want phase before giving up.
const TRIES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    PutOn,
    /// The outfit without what the headset replaces.
    Bare,
    Restore,
}

/// The outfit captured before the goggles went on: the only record of the cap.
struct Worn {
    ped: ScriptHandle,
    addr: usize,
    captured: Vec<Item>,
}

/// Getting the cap and glasses out of the visor's way (see the top).
struct Bare {
    /// (an outfit, what the headset left of it), so it is worn only once for each outfit.
    learned: Option<(Vec<Item>, Vec<Item>)>,
    /// The headset has been on and was taken off again.
    stripped: bool,
    seen: Vec<Item>,
    same: u8,
    since: u64,
    /// The next look at whether something came back on.
    look: u64,
    done: bool,
}
/// Updates an outfit must stay the same before it counts.
const STEADY: u8 = 3;
/// The goggles don't wait longer than this for the outfit.
const BARE_MS: u64 = 6_000;

struct State {
    worn: Option<Worn>,
    bare: Bare,
    was_native: bool,
    /// Counts the applies: one that was given up on must not report on the next.
    serial: u32,
    /// The one outstanding apply (set when apply returns Ok, cleared by its callback).
    busy: Option<Op>,
    /// The last completed apply and whether it ended Ok.
    last: Option<(Op, bool)>,
    /// After the first completed put-on: (the capture it was made from, what the ped wore then).
    /// Applying that list matches exactly, so later put-ons finish in a few frames.
    on: Option<(Vec<Item>, Vec<Item>)>,
    tries: u8,
    gave_up: bool,
    was_want: bool,
    radio: crate::boxer::Kit,
    visor: crate::boxer::Headset,
}

struct Slot(UnsafeCell<State>);
// SAFETY: only touched on Z-ROX's home thread, like lib.rs's FLIGHT (apply callbacks run there too).
unsafe impl Sync for Slot {}
static STATE: Slot = Slot(UnsafeCell::new(State {
    worn: None,
    bare: Bare { learned: None, stripped: false, seen: Vec::new(), same: 0, since: 0, look: 0, done: false },
    was_native: false,
    serial: 0,
    busy: None,
    last: None,
    on: None,
    tries: 0,
    gave_up: false,
    was_want: false,
    radio: crate::boxer::Kit::new(),
    visor: crate::boxer::Headset::new(),
}));

fn state() -> &'static mut State {
    // SAFETY: home thread only, see `Slot`; callers don't hold the reference across another call.
    unsafe { &mut *STATE.0.get() }
}

fn sorted(mut v: Vec<Item>) -> Vec<Item> {
    v.sort_unstable_by_key(|i| (i.hash, i.variant));
    v
}

/// What a ped wears now, sorted by (hash, variant).
fn wearing(game: &Game<'_>, ped: &zrox::Ped<'_>) -> Option<Vec<Item>> {
    let o = Outfit::of(game, ped).ok()?;
    let v = o.items(game);
    o.release(game);
    Some(sorted(v))
}

fn checksum(items: &[Item]) -> u64 {
    items.iter().fold(0xcbf2_9ce4_8422_2325, |s, i| (s ^ (i.hash as u64 | (i.variant as u64) << 32)).wrapping_mul(0x100_0000_01b3))
}

/// Submits one apply of `items` on `ped` (apply dresses from a copy, so the list is the outfit).
fn submit(game: &Game<'_>, s: &mut State, ped: &zrox::Ped<'_>, op: Op, items: &[Item]) {
    s.serial = s.serial.wrapping_add(1);
    let serial = s.serial;
    let done = move |game: &Game<'_>, r: zrox::Result<()>| {
        let s = state();
        if s.serial != serial {
            return Ok(());
        }
        s.busy = None;
        s.last = Some((op, r.is_ok()));
        let me = game.player().ok();
        let goggles = me.as_ref().map(|p| p.is_wearing(GOGGLES));
        zrox::log!("leonidafpv: gear: {op:?} done: {r:?}, goggles {goggles:?}");
        // Recorded again whenever the capture changed (other clothes), so later put-ons match exactly.
        let base = s.worn.as_ref().map(|w| &w.captured);
        if op == Op::PutOn && goggles == Some(Ok(true)) && s.on.as_ref().map(|(b, _)| b) != base {
            if let (Some(w), Some(now)) = (s.worn.as_ref(), me.as_ref().and_then(|p| wearing(game, p))) {
                zrox::log!("leonidafpv: gear: worn with the goggles: {} items (kept for later put-ons)", now.len());
                s.on = Some((w.captured.clone(), now));
            }
        }
        Ok(())
    };
    let r = Outfit::new(game).and_then(|o| {
        let r = items.iter().try_for_each(|&i| o.add(game, i)).and_then(|_| o.apply(game, ped, done));
        o.release(game);
        r
    });
    zrox::log!("leonidafpv: gear: {op:?} submitted: {r:?}");
    if r.is_ok() {
        s.busy = Some(op);
    }
}

/// Stop waiting for the apply under way, if any.
fn forget(s: &mut State) {
    s.serial = s.serial.wrapping_add(1);
    s.busy = None;
}

/// The cap and glasses come off `me`, one step a tick, until `s.bare.done`.
fn bare_tick(game: &Game<'_>, s: &mut State, me: &zrox::Player<'_>) {
    let now = game.now_ms();
    if s.bare.done && s.worn.is_some() {
        // The game dresses a character some frames after it is asked: something asked for before
        // may still land.
        if now >= s.bare.look {
            s.bare.look = now + 1000;
            if me.is_wearing(GOGGLES) == Ok(true) {
                let _ = me.take_off(GOGGLES);
            }
            let of = s.worn.as_ref().map(|w| &w.captured);
            if let Some((base, bare)) = s.bare.learned.as_ref().filter(|(base, _)| Some(base) == of) {
                for i in base.iter().filter(|i| !bare.iter().any(|b| b.hash == i.hash)) {
                    if me.is_wearing(i.hash) == Ok(true) {
                        let _ = me.take_off(i.hash);
                    }
                }
            }
        }
        return;
    }
    let Some(wears) = wearing(game, me) else { return };
    if s.worn.is_none() {
        let Ok(ped) = me.handle() else { return };
        zrox::log!("leonidafpv: gear: captured the outfit: {} items, sum {:#x}", wears.len(), checksum(&wears));
        s.worn = Some(Worn { ped, addr: me.address(), captured: wears.clone() });
        s.last = None;
        s.tries = 0;
        s.bare = Bare { learned: s.bare.learned.take(), stripped: false, seen: Vec::new(), same: 0, since: now, look: 0, done: false };
    }
    if now.saturating_sub(s.bare.since) > BARE_MS {
        zrox::log!("leonidafpv: gear: the outfit did not settle in time; the goggles go on over it");
        forget(s);
        let _ = me.take_off(GOGGLES);
        s.bare.done = true;
        return;
    }
    if s.bare.seen == wears {
        s.bare.same = s.bare.same.saturating_add(1);
    } else {
        s.bare.seen = wears.clone();
        s.bare.same = 0;
    }
    let captured = s.worn.as_ref().map(|w| w.captured.clone()).unwrap_or_default();
    if let Some((_, bare)) = s.bare.learned.as_ref().filter(|(of, _)| *of == captured) {
        if *bare == wears {
            zrox::log!("leonidafpv: gear: ready for the goggles, {} of {} items on", wears.len(), captured.len());
            s.bare.done = true;
        } else if s.busy.is_none() && s.tries < TRIES {
            s.tries += 1;
            let bare = bare.clone();
            // Taking items off is quick; dressing again only when something has to come on.
            if s.tries == 1 && bare.iter().all(|i| wears.contains(i)) {
                for i in wears.iter().filter(|i| !bare.contains(i)) {
                    let _ = me.take_off(i.hash);
                }
            } else {
                submit(game, s, me, Op::Bare, &bare);
            }
        }
        return;
    }
    let headset = me.is_wearing(GOGGLES) == Ok(true);
    if headset && s.bare.same >= STEADY {
        forget(s);
        s.bare.stripped = true;
        s.bare.same = 0;
        zrox::log!("leonidafpv: gear: headset on, {} items; taking it off: {:?}", wears.len(), me.take_off(GOGGLES));
    } else if !headset && s.bare.stripped && s.bare.same >= STEADY {
        s.bare.learned = Some((captured, wears));
        s.tries = 0;
    } else if !headset && !s.bare.stripped && s.busy.is_none() {
        if s.tries < TRIES {
            s.tries += 1;
            let mut v = captured;
            v.push(Item { hash: GOGGLES, variant: WORN_VARIANT });
            submit(game, s, me, Op::PutOn, &v);
        } else {
            zrox::log!("leonidafpv: gear: this character can't wear the headset; the goggles go on over the outfit");
            for i in wears.iter() {
                zrox::log!("leonidafpv: gear: wears {:#x} variant {}", i.hash, i.variant);
            }
            s.bare.done = true;
        }
    }
}

/// The reconciler, every tick, flight or not. `want`: the FPV view is on and pilot_gear was On.
pub fn tick(game: &Game<'_>, want: bool, paused: bool, tracking: bool) {
    let s = state();
    let Ok(me) = game.player() else {
        s.radio.unload(game);
        s.visor.unload(game);
        return;
    };
    let native = want && crate::boxer::native_visor(&me);
    let dressed = s.worn.as_ref().is_some_and(|w| w.addr == me.address() && me.handle().ok() == Some(w.ped));
    if native != s.was_native {
        s.was_native = native;
        s.tries = 0;
        s.gave_up = false;
        forget(s);
        // Back in the air before the outfit was whole again: go on from the one kept.
        s.last = None;
        s.bare.done = false;
        s.bare.stripped = false;
        s.bare.same = 0;
        s.bare.since = game.now_ms();
    }
    // Another character's outfit is given back first.
    let ours = native && (s.worn.is_none() || dressed);
    if ours && !paused && !game.cutscene_active() {
        bare_tick(game, s, &me);
    }
    let ready = ours && s.bare.done;
    let wait = paused || s.busy.is_some();
    s.visor.tick(game, &me, ready, wait, tracking);
    s.radio.tick(game, &me, ready || (want && !native && dressed), wait);
    if ours {
        return;
    }
    let want = want && !native;
    if want != s.was_want {
        s.was_want = want;
        s.tries = 0;
        s.gave_up = false;
    }
    if s.busy.is_some() {
        return;
    }
    if want {
        if s.worn.is_none() {
            let (Some(captured), Ok(h)) = (wearing(game, &me), me.handle()) else { return };
            zrox::log!("leonidafpv: gear: captured the outfit: {} items, sum {:#x}", captured.len(), checksum(&captured));
            s.worn = Some(Worn { ped: h, addr: me.address(), captured });
        }
        let Some(w) = s.worn.as_ref() else { return };
        // Handle too: a new player ped reusing the pool slot must not get the old character's clothes.
        if w.addr != me.address() || me.handle().ok() != Some(w.ped) || me.is_wearing(GOGGLES) != Ok(false) {
            return;
        }
        if s.tries >= TRIES {
            if !s.gave_up {
                s.gave_up = true;
                zrox::log!("leonidafpv: gear: FAILED to put the goggles on after {TRIES} tries");
            }
            return;
        }
        s.tries += 1;
        // `on` belongs to the capture it was made from: another ped or other clothes need a fresh one.
        let items = match s.on.as_ref().filter(|(base, _)| *base == w.captured) {
            Some((_, on)) => on.clone(),
            None => {
                let mut v = w.captured.clone();
                v.push(Item { hash: GOGGLES, variant: WORN_VARIANT });
                v
            }
        };
        submit(game, s, &me, Op::PutOn, &items);
        return;
    }
    let Some(w) = s.worn.as_ref() else { return };
    let ped = game.ped_from_handle(w.ped).filter(|p| p.address() == w.addr);
    let Some(ped) = ped else {
        zrox::log!("leonidafpv: gear: the dressed ped is gone; captured outfit released");
        s.worn = None;
        return;
    };
    if s.last.is_none() && wearing(game, &ped).as_ref() == Some(&w.captured) {
        s.worn = None; // nothing had to come off
    } else if s.last == Some((Op::Restore, true)) {
        let now = wearing(game, &ped);
        zrox::log!(
            "leonidafpv: gear: released: equal {}, {} items",
            now.as_ref() == Some(&w.captured),
            now.as_ref().map_or(0, |v| v.len())
        );
        s.worn = None;
    } else if s.tries < TRIES {
        s.tries += 1;
        let items = w.captured.clone();
        submit(game, s, &ped, Op::Restore, &items);
    } else if !s.gave_up {
        s.gave_up = true;
        // The capture is kept: the next flight's restore still has the cap.
        zrox::log!("leonidafpv: gear: FAILED to restore the outfit after {TRIES} tries; captured outfit kept; goggles stripped as a last resort: {:?}", ped.take_off(GOGGLES));
    }
}

/// The command's handler is the one the static reading found (else the call is skipped).
pub fn checked(game: &Game<'_>, (hash, rva): (u64, usize)) -> bool {
    game.command_handler(hash) == Some(zrox::hooks::game_base() + rva)
}

/// The bone index of a joaat bone name on an entity (-1: no such bone); None if the command is unverified.
pub fn bone_index(game: &Game<'_>, entity: ScriptHandle, bone: u32) -> Option<i32> {
    if !checked(game, BONE_INDEX) {
        return None;
    }
    let mut a = Args::new();
    a.handle(entity).u32(bone);
    // SAFETY: (Handle entity, u32 bone hash) -> i32, as tested in the game.
    unsafe { game.call_by_hash(BONE_INDEX.0, &a, 1) }.map(|r| r.i32())
}

/// Remove our prop and stop only our animation before unloading.
pub fn unload(game: &Game<'_>) {
    state().radio.unload(game);
    state().visor.unload(game);
}
