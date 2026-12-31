//! LeonidaFPV in-game mod. F2 puts an FPV drone on the ground in front of the player and shows its
//! camera; F2 again parks the drone (it disarms and comes to rest) and brings the normal camera
//! back, and F2 once more flies on from there. Holding F2 puts a fresh drone in front of the player.
//! F1 during a flight shows the game's own camera, to watch the drone (the game's drone prop flies
//! where it is) from outside. The flying itself happens in fpvhost.dll
//! (libfpv, the radio, Betaflight), which writes the drone camera into the script camera made
//! here about 500 times a second. This mod runs on the game's thread a few dozen times a second:
//! it creates and keeps the camera, and asks fpvhost to spawn and remove the drone.
#![no_std]

extern crate alloc;

mod airframe;
mod antigravity;
mod boxer;
mod bridge;
pub(crate) mod math {
    pub use ::libm::{atan2f, hypotf, tanf};
}
mod camera_guard;
mod chase;
mod dji;
mod gear;
mod game_hud;
mod hero_tex;
mod listener;
mod lights;
mod los;
mod menu;
mod menu_mouse;
mod model;
mod nav;
mod native_quad;
mod spin_files;
mod overlay;
mod pad_block;
mod peds;
mod phone;
mod preset;
mod race;
#[cfg(feature = "jitter-test")]
mod jitter_test;
mod race_run;
mod reflection;
mod replay;
mod rest;
#[cfg(feature = "splash-test")]
mod splash_test;
mod spots;
mod takeoff;
mod tricks;
mod war;
mod water;
mod wind;
mod world;

use airframe::Airframe;
use core::cell::UnsafeCell;
use takeoff::Settle;

use zrox::controls::{self, Control};
use zrox::query::Hits;
use zrox::{look_direction, Camera, Error, Flow, Game, Mod, Result, Rotation, Vec3};

/// `camBaseCamera* GetCameraFromHandle(i32)`: what the SET_CAM_* commands resolve a handle with
/// (game build 1.0.2.1).
const CAM_FROM_HANDLE_RVA: u32 = 0x0585_5030;
/// How long the stop guard holds without a renewal (the mod renews it every call).
const HOLD_MS: u64 = 1500;
/// VK_F2: start and stop a flight. Larp has F5-F10 (F5 on-foot keys, F6 the mouse, F7 first
/// person, F8 vehicle camera auto-center, F9 its panel, F10 its menu); F4 is the settings window.
const FLY_KEY: i32 = 0x71;
/// Quick keyboard shortcuts when menu closed (active alongside F-Keys in the default preset; Numpad left free).
const ALT_FLY_KEY: i32 = 0x31;
const ALT_FLIP_KEY: i32 = 0x33;
const ALT_VIEW_KEY: i32 = 0x34;
const ALT_RTH_KEY: i32 = 0x35;
/// Holding F2 this long gives a fresh drone in front of the player; a shorter press parks the
/// drone or flies on.
const FRESH_HOLD_MS: u64 = 600;
/// VK_F3: flip the drone upright.
const FLIP_KEY: i32 = 0x72;
/// Holding F3 this long while no drone flies saves a map spot (or removes the one nearby).
const SPOT_HOLD_MS: u64 = 600;
/// VK_F1: during a flight, the game's own camera (to see the drone from outside) or the FPV view.
const VIEW_KEY: i32 = 0x70;
/// VK_R: toggle Return-to-Home (RTH) while flying.
const RTH_KEY: i32 = 0x52;
/// VK_V: start and stop recording the flight. F4 belongs to VISE.
const RECORD_KEY: i32 = 0x56;
/// Page Up and Page Down: the lens' tilt, whatever else is bound to it.
const TILT_KEYS: [i32; 2] = [0x21, 0x22];
/// + and -, on the main keys and the number pad: camera mode's zoom.
const ZOOM_KEYS: [[i32; 2]; 2] = [[0xBB, 0x6B], [0xBD, 0x6D]];
/// The game counts as paused once its timer has stood still this long.
const PAUSE_AFTER_MS: u64 = 150;
/// ...and over this many of our ticks. In a stutter the game runs no ticks at all, and the first one
/// after it can still see the old timer: that was taken for the pause menu.
const PAUSE_AFTER_TICKS: u32 = 4;

/// Kept from the game during a flight (with every action on the same inputs), so the controller,
/// keyboard and mouse don't move, turn or act with the character while the drone flies. Pause
/// (Start / Esc) stays with the game.
const FLY_BLOCKED: [Control; 51] = [
    controls::MOVE_LR,
    controls::MOVE_UD,
    controls::LOOK_LR,
    controls::LOOK_UD,
    Control::named("INPUT_MOVE_UP_ONLY"),
    Control::named("INPUT_MOVE_DOWN_ONLY"),
    Control::named("INPUT_MOVE_LEFT_ONLY"),
    Control::named("INPUT_MOVE_RIGHT_ONLY"),
    controls::SPRINT,
    controls::JUMP,
    controls::DUCK,
    controls::COVER,
    controls::ENTER,
    controls::CONTEXT,
    Control::named("INPUT_CONTEXT_SECONDARY"),
    controls::PHONE,
    controls::ATTACK,
    Control::named("INPUT_ATTACK2"),
    controls::AIM,
    controls::RELOAD,
    Control::named("INPUT_MELEE_ATTACK_LIGHT"),
    Control::named("INPUT_MELEE_ATTACK_HEAVY"),
    Control::named("INPUT_MELEE_BLOCK"),
    Control::named("INPUT_CLIMB"),
    Control::named("INPUT_DIVE"),
    Control::named("INPUT_PICKUP"),
    Control::named("INPUT_TALK"),
    Control::named("INPUT_NEXT_CAMERA"),
    Control::named("INPUT_LOOK_BEHIND"),
    Control::named("INPUT_SELECT_WEAPON"),
    Control::named("INPUT_OPEN_WHEEL_MENU"),
    Control::named("INPUT_CHARACTER_WHEEL"),
    controls::VEH_ACCELERATE,
    Control::named("INPUT_VEH_BRAKE"),
    Control::named("INPUT_VEH_HANDBRAKE"),
    Control::named("INPUT_VEH_EXIT"),
    Control::named("INPUT_VEH_HORN"),
    Control::named("INPUT_SCRIPT_RDOWN"),
    Control::named("INPUT_SCRIPT_RRIGHT"),
    Control::named("INPUT_SCRIPT_RLEFT"),
    Control::named("INPUT_SCRIPT_RUP"),
    Control::named("INPUT_SCRIPT_LB"),
    Control::named("INPUT_SCRIPT_RB"),
    Control::named("INPUT_SCRIPT_LT"),
    Control::named("INPUT_SCRIPT_RT"),
    Control::named("INPUT_SCRIPT_LS"),
    Control::named("INPUT_SCRIPT_RS"),
    Control::named("INPUT_SCRIPT_PAD_UP"),
    Control::named("INPUT_SCRIPT_PAD_DOWN"),
    Control::named("INPUT_SCRIPT_PAD_LEFT"),
    Control::named("INPUT_SCRIPT_PAD_RIGHT"),
];

struct Flight {
    camera: Camera,
    started: u64,
    next_report: u64,
    next_model_check: u64,
    model_attempts: u32,
    recoveries: u32,
    /// World probe rounds since the last report.
    probes: u32,
    next_focus: u64,
    /// Where the drone is until fpvhost has handled the take-off (or flying on).
    start: Vec3,
    /// The take-off point of this drone: the OSD altitude is the height above it.
    home: Vec3,
    /// Whether physics is waiting for collision at a launch, resume or F4 respawn.
    settle: Settle,
    /// Where the drone was at the last call, and when, to notice a jump home.
    seen: Option<(Vec3, u64)>,
    /// Last uninterrupted armed FPV tick, for the velocity at the last rendered pose.
    last_fpv: Option<(u64, Vec3)>,
    /// Map contact measured at launch or respawn, discarded on departure.
    launch_floor: Option<bridge::Plane>,
    footing: Footing,
    /// pilot_gear was On at take-off or flying on: the character wears the gear while flying.
    gear: bool,
    /// The game's drone prop where the drone is (leonidafpv.ini drone_model).
    model: Option<model::Model>,
    recorded: replay::Scene,
    /// F1: the game's own camera shows instead of the drone's; the drone flies on.
    outside: bool,
    was_armed: bool,
    /// The flight mode (0 Angle, 1 Acro, 2 Camera) the OSD last told, and one that may follow it.
    mode_told: Option<usize>,
    mode_next: usize,
    mode_since: u64,
    mode_toast_until: u64,
    zoom_hint_until: u64,
    /// The OSD is switched off, and how long the note on that stays.
    osd_was_off: bool,
    osd_toast_until: u64,
    arm_toast_until: u64,
    arm_toast_armed: bool,
    last_gimbal_deg: Option<i32>,
    gimbal_toast_deg: i32,
    gimbal_toast_until: u64,
    /// Pilot tracking, chase or glass inspection. The host keeps its FPV camera.
    los: Option<los::Tracking>,
    /// Confirmed flight geometry, independent of which render object we got.
    kind: Airframe,
    candidate: Airframe,
    next_selection: u64,
    render_kind: Airframe,
    retry_native_at: u64,
    /// The game's own drone race, flown by libfpv.
    race: Option<race::Race>,
}

/// The take-off point of the parked drone, kept for when it flies on.
struct HomeSlot(UnsafeCell<Option<Vec3>>);
unsafe impl Sync for HomeSlot {}
static HOME: HomeSlot = HomeSlot(UnsafeCell::new(None));

fn home() -> &'static mut Option<Vec3> {
    // SAFETY: home thread only, like FLIGHT.
    unsafe { &mut *HOME.0.get() }
}

/// The game's drone prop of the parked drone, left where the drone rests.
struct ModelSlot(UnsafeCell<Option<model::Model>>);
unsafe impl Sync for ModelSlot {}
static PARKED_MODEL: ModelSlot = ModelSlot(UnsafeCell::new(None));

fn parked_model() -> &'static mut Option<model::Model> {
    // SAFETY: home thread only, like FLIGHT.
    unsafe { &mut *PARKED_MODEL.0.get() }
}

/// Only touched on Z-ROX's home thread (actions and timers both run there).
struct Slot(UnsafeCell<Option<Flight>>);
unsafe impl Sync for Slot {}
static FLIGHT: Slot = Slot(UnsafeCell::new(None));

struct MenuSlot(UnsafeCell<menu::Menu>);
unsafe impl Sync for MenuSlot {}
static MENU: MenuSlot = MenuSlot(UnsafeCell::new(menu::Menu::new()));

struct TrickSlot(UnsafeCell<tricks::TrickTracker>);
unsafe impl Sync for TrickSlot {}
static TRICKS: TrickSlot = TrickSlot(UnsafeCell::new(tricks::TrickTracker::new()));

fn trick_tracker() -> &'static mut tricks::TrickTracker {
    // SAFETY: home thread only.
    unsafe { &mut *TRICKS.0.get() }
}

fn highscore_path() -> zrox_rt::sys::WidePath {
    zrox_rt::sys::WidePath::join(&[&zrox_rt::sys::exe_dir()], "highscore.txt")
}

fn load_highscore() -> u32 {
    let p = highscore_path();
    let Some(bytes) = zrox_rt::sys::read_file(&p, 64) else { return 0 };
    core::str::from_utf8(&bytes)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

fn save_highscore(best: u32) {
    let p = highscore_path();
    let body = alloc::format!("{best}\n");
    let _ = zrox_rt::sys::write_file_atomic(&p, body.as_bytes());
}

fn flight() -> &'static mut Option<Flight> {
    // SAFETY: single-threaded use, see `Slot`.
    unsafe { &mut *FLIGHT.0.get() }
}

/// A missing row means the host has not published yet or predates that option.
fn menu_value(i: usize) -> Option<i32> {
    // SAFETY: home thread only, see `MenuSlot`; no `&mut` to MENU is live across this call.
    unsafe { &*MENU.0.get() }.values().get(i).copied()
}

/// Polls a Win32 virtual key via `GetAsyncKeyState`: returns `(held_now, tapped_since_last_poll)`
/// so quick single taps never drop between frames at low FPS (e.g. 20 FPS / 50 ms frame times).
pub(crate) fn poll_vk(vk: i32) -> (bool, bool) {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        if let Some(api) = zrox_rt::win32::api() {
            // SAFETY: plain Win32 key-state query.
            let st = unsafe { (api.get_async_key_state)(vk) };
            return (st < 0, (st & 1) != 0);
        }
    }
    (zrox_rt::win32::async_key_down(vk), false)
}

fn option(i: usize) -> i32 {
    menu_value(i).unwrap_or(0)
}

zrox::register!(register);

fn register(module: &mut Mod) {
    module.description("LeonidaFPV: fly an FPV drone with your radio (F2/1 flies or parks, hold for a fresh drone, F3/3 flips upright or saves a spot, F1/4 outside/LOS view, Ctrl+F1 chase view, R/5 RTH, F12/2 menu)");
    match module.setting_u64("bridge") {
        Some(at) => bridge::set(at),
        None => zrox::log!("leonidafpv: no bridge in the config; is fpvhost.dll next to LeonidaFPV.dll's folder?"),
    }
    peds::configure(module);
    model::configure(module);
    boxer::configure(module);
    spots::configure(module);
    war::configure(module);
    module.on_game_event(|_game, ev| {
        nav::on_event(&ev);
        Ok(())
    });
    module.on_unload(|game| {
        war::unload(game);
        gear::unload(game);
        spots::unload(game);
        nav::clear_blip(game);
        hero_tex::unload(game);
        menu_mouse::unload(bridge::get().ok());
        // Nothing of ours outlives the mod: the game's sound back to the camera, the drone props gone.
        listener::set_player(None);
        if let Some(c)=flight().as_mut().and_then(|f|f.los.take()){
            camera_guard::release();
            lights::stop();
            let _=game.stop_rendering_cameras(0);
            los::destroy(Some(c));
        }
        if let Some(f) = flight().as_mut() { f.recorded.clear(); }
        if let Some(m) = flight().as_mut().and_then(|f| f.model.take()) {
            m.remove();
        }
        if let Some(m) = parked_model().take() {
            m.remove();
        }
        native_quad::release_types();
        Ok(())
    });
    module.on_start(|game| {
        camera_guard::install();
        listener::install();
        lights::install();
        overlay::load(game);
        match bridge::get() {
            Ok(b) => zrox::log!("leonidafpv: started; fpvhost says \"{}\" (state {})", b.message(), b.state()),
            Err(e) => zrox::log!("leonidafpv: started without fpvhost: {e}"),
        }
        // Larp does not pass every key into the game's own keyboard table (F9 never arrived
        // there), so read the key from Windows, only while the game window has the focus.
        let (mut was_down, mut pressed_at, mut held) = (false, 0u64, false);
        let mut flip_was_down = false;
        // F3 held while no drone flies: save or remove a map spot (spots.rs).
        let (mut spot_pressed_at, mut spot_done) = (0u64, false);
        // Parking leaves the same physical frame moving until it comes to rest.
        // Keep the confirmed preset even if its drawable was disabled or failed.
        let mut probe_kind = Airframe::Stock;
        let mut view_key = los::Key::default();
        let mut ctrl_view = false;
        let mut rth_was_down = false;
        let mut record_was_down = false;
        #[cfg(feature = "jitter-test")]
        let mut jitter = jitter_test::JitterTest::default();
        #[cfg(feature = "splash-test")]
        let mut splash = splash_test::SplashTest::default();
        let mut last_trick_ms = 0u64;
        // The knocks and the belly touches counted so far.
        let mut last_touch = (0u32, 0u32);
        let mut saved_best = load_highscore();
        trick_tracker().set_best(saved_best);
        let (mut last_timer, mut timer_moved, mut timer_still, mut was_paused) = (0u32, 0u64, 0u32, false);
        game.every(1, move |game| {
            #[cfg(feature = "jitter-test")]
            let _tick = jitter_test::Tick::start(flight().is_some());
            // libfpv's settings window (fpvhost) is a window of this process too: while it is
            // open the keys are its, not the game's or ours.
            let settings_open = bridge::get().map(|b| b.overlay_open()).unwrap_or(false);
            let f1_settings = bridge::get().map(|b| b.f1_is_settings_key()).unwrap_or(false);
            let focused = zrox_rt::win32::focused_window().is_some()
                && !settings_open
                && !bridge::get().is_ok_and(|b| b.choosing_folder());
            let watching = flight().as_ref().is_some_and(|f| f.recorded.track.watching());
            let (hotkeys, hk_preset_fkeys, menu_typing, menu_open, radio_flip) = {
                // SAFETY: home thread only, see `MenuSlot`.
                let m = unsafe { &mut *MENU.0.get() };
                let rf = if !watching && focused && !m.blocks_controls() && !m.is_typing() && flight().is_some() {
                    bridge::get().ok().is_some_and(|b| m.poll_flip_radio(&b.raw_radio()))
                } else {
                    m.hold_flip_radio();
                    false
                };
                (m.hotkeys(), m.hotkey_is_default_fkeys(), m.is_typing(), m.blocks_controls(), rf)
            };
            let [hk_fly, hk_flip, hk_view, hk_rth, _hk_menu] = hotkeys;
            let flip_down = !watching && focused && !menu_open && !menu_typing
                && (zrox_rt::win32::async_key_down(hk_flip)
                    || (hk_preset_fkeys && zrox_rt::win32::async_key_down(ALT_FLIP_KEY)));
            if ((flip_down && !flip_was_down) || radio_flip) && flight().is_some() {
                if let Ok(b) = bridge::get() {
                    if b.idle() {
                        b.flip();
                        zrox::log!("leonidafpv: flip upright");
                    }
                }
            }
            if flip_down && !flip_was_down {
                spot_pressed_at = game.now_ms();
                spot_done = false;
            }
            if flip_down && !spot_done && flight().is_none() && game.now_ms().saturating_sub(spot_pressed_at) >= SPOT_HOLD_MS {
                spot_done = true;
                spots::toggle(game, was_paused);
            }
            flip_was_down = flip_down;
            let view_down = zrox_rt::win32::async_key_down(hk_view)
                || (hk_preset_fkeys && zrox_rt::win32::async_key_down(ALT_VIEW_KEY));
            let allowed = !watching && focused && !menu_open && !menu_typing && !f1_settings && !was_paused && flight().is_some()
                && !zrox_rt::win32::async_key_down(hk_fly) && !was_down;
            // Latch Ctrl while the View key is down so release order doesn't matter. Ctrl+4 is libfpv's.
            if allowed && zrox_rt::win32::async_key_down(hk_view) && zrox_rt::win32::async_key_down(0x11) {
                ctrl_view = true;
            }
            if let Some(action) = view_key.poll(view_down, allowed, game.now_ms()) {
                if let Some(f) = flight().as_mut() {
                    let inspect = ctrl_view && !f.kind.wing() && !f.outside && model::inspection_enabled();
                    let chase = ctrl_view && !inspect;
                    let target = if chase { los::View::Chase }
                        else if inspect { los::View::Inspection } else { los::View::Pilot };
                    match action {
                        _ if chase && f.los.is_some_and(|v| v.view == los::View::Chase) => toggle_view(game, f),
                        los::Action::Tap if !inspect && !chase => toggle_view(game, f),
                        _ if !bridge::get().ok().filter(|b| b.idle() && b.state()==bridge::STATE_FLYING)
                            .and_then(|b| b.props()).is_some_and(|p| chase || f.kind.supports_los(&p)) => {
                            overlay::unsupported_los(game);
                        }
                        _ => if let Err(e)=los::enter(game,f,target) {
                            zrox::log!("leonidafpv: could not enter outside view: {e}");
                        },
                    }
                }
            }
            if !allowed || !view_down { ctrl_view = false; }
            // A tap parks the drone or flies on; a hold gives a fresh drone.
            // Use both held (bit 15) and latched-tap (bit 0) so light taps never drop at 20 FPS.
            let (f2_held, f2_tapped) = if !menu_open && !menu_typing {
                poll_vk(hk_fly)
            } else {
                (false, false)
            };
            let (k1_held, k1_tapped) = if hk_preset_fkeys && !menu_open && !menu_typing && !was_paused {
                poll_vk(ALT_FLY_KEY)
            } else {
                (false, false)
            };
            let down = focused && (f2_held || k1_held);
            let quick_tap = focused && !down && !was_down && (f2_tapped || k1_tapped);
            let now = game.now_ms();
            if down && !was_down {
                pressed_at = now;
                held = false;
            }
            let result = if down && !held && now.saturating_sub(pressed_at) >= FRESH_HOLD_MS {
                held = true;
                if let Some(r) = flight().as_mut().and_then(|f| f.race.as_mut()) {
                    // A race has one drone: back to its start.
                    r.restart();
                    was_down = down;
                    return Ok(Flow::Continue);
                }
                zrox::log!("leonidafpv: F2 held: a fresh drone");
                let ended = end_flight(game, "F2 held");
                let result = match race::waiting(game) {
                    Some(seat) => take_over(game, seat),
                    None => take_off(game),
                };
                // No fresh drone after all: the one that flew would fly on with no camera (and its
                // sound) until the next F2, so park it where it is.
                if let Some(settle) = ended.filter(|_| result.is_err()) {
                    park_drone(settle);
                }
                result
            } else if ((!down && was_down && !held) || quick_tap) && focused {
                if flight().is_some() {
                    park(game, "F2");
                    Ok(())
                } else {
                    launch(game)
                }
            } else {
                Ok(())
            };
            if let Err(e) = result {
                zrox::log!("leonidafpv: F2: {e}");
            }
            was_down = down;
            pad_block::install();
            // The game's pause menu (and loading screens) stop the game timer: then the drone
            // pauses and the controller goes back to the game, until the timer runs again.
            let timer = zrox::commands::game_timer(game);
            let now = game.now_ms();
            if timer != last_timer {
                last_timer = timer;
                timer_moved = now;
                timer_still = 0;
            } else {
                timer_still = timer_still.saturating_add(1);
            }
            let paused = timer_still >= PAUSE_AFTER_TICKS && now.saturating_sub(timer_moved) >= PAUSE_AFTER_MS;
            if paused != was_paused && flight().is_some() {
                zrox::log!("leonidafpv: game {}", if paused { "paused: drone paused, controller back to the game" } else { "resumed: drone flying again" });
            }
            was_paused = paused;
            // A flight still waiting for the world around it stays held: keep_flying lets it go
            // once the ground is ready. Saying "running" here first would let the drone fly (and
            // fall) for the few ms the probes take, every tick.
            let settling = flight().as_ref().is_some_and(|f| f.settle != Settle::Flying);
            if let Ok(b) = bridge::get() {
                b.set_game_running(!paused && !settling);
                // The game's wind, every tick: for the drone, and for libfpv's window before a
                // flight too (F4 > Fly > Wind turns it off or scales it).
                b.set_wind(wind::mean(game, now));
            }
            if flight().is_none() && !paused {
                if let Ok(b) = bridge::get() {
                    // Taken at once, or tried again at the next look while the host is busy.
                    if race::look(game, b, now) {
                        if let Some(Err(e)) = race::waiting(game).map(|seat| take_over(game, seat)) {
                            zrox::log!("leonidafpv: race: {e}");
                        }
                    }
                }
            }
            let altitude = if flight().is_some() {
                keep_flying(game, paused, &mut probe_kind)
            } else {
                keep_parked(game, probe_kind);
                None
            };
            if let Ok(b) = bridge::get() {
                let f = flight().as_mut();
                let fpv = f.as_ref().filter(|f| f.race.is_none() && !f.recorded.track.watching()).and_then(|f| match &f.los {
                    Some(view) => view.chase_camera(),
                    None => (!f.outside).then_some(f.camera),
                });
                if water::tick(game, b, fpv.as_ref(), probe_kind.wing()) {
                    if let Some(r) = f.and_then(|f| f.race.as_mut()) { r.back(); }
                }
            }
            // War mode: the drone explodes on a vehicle or a person.
            let racing = flight().as_ref().is_some_and(|f| f.race.is_some());
            let war_on = !racing && !probe_kind.wing() && option(bridge::OPT_WAR_MODE) == 1;
            match reacting_drone().filter(|_| war_on && !paused) {
                Some((at, velocity)) => {
                    let (armed, rotation) = bridge::get().map_or((false, [f32::NAN; 4]), |b| (b.armed(), b.rotation()));
                    let own = flight().as_ref().and_then(|f| f.model.as_ref()).map_or(0, |m| m.address());
                    let player = game.player().ok();
                    let ignore = player.as_ref().map(|p| p.entity());
                    if let Some((blast, incoming)) = war::hit(game, at, velocity, rotation, armed, ignore.as_ref(), own) {
                        detonate(game, blast, incoming);
                    }
                }
                None => war::reset(),
            }
            war::tick(game);
            let cinematic = war::cinematic();
            if cinematic && !paused {
                for c in FLY_BLOCKED {
                    controls::disable_with_related(game, c);
                }
            }
            // People react only to a drone in the air: not parked, not paused, not waiting for
            // the world to load around it.
            let reactions = menu_value(bridge::OPT_NPC_REACTIONS).map(|v| v == 1);
            peds::update(game, if paused || racing { None } else { reacting_drone() }, reactions);
            // Goggles on while a flight is on (take_off/fly_on), off once end_flight (or park) ends it.
            let pilot = flight().as_ref();
            let tracking = pilot.and_then(|f| f.los).is_some_and(|v| v.view == los::View::Pilot);
            gear::tick(game, pilot.is_some_and(|f| f.gear), paused, tracking);
            // None of the game's own UI over the FPV view (except native minimap if selected); all of it back on pause.
            let menu_ref = unsafe { &*MENU.0.get() };
            let radar_minimap = menu_ref.radar_minimap();
            game_hud::update(game, ((flight().is_some() && !racing) || cinematic) && !paused, radar_minimap);
            // SAFETY: home thread only, like FLIGHT.
            let menu_blocking = focused && !paused && menu_open;
            let rth_down = focused && !was_paused && !menu_blocking && !menu_typing && flight().is_some()
                && (zrox_rt::win32::async_key_down(hk_rth)
                    || (hk_preset_fkeys && zrox_rt::win32::async_key_down(ALT_RTH_KEY)));
            if rth_down && !rth_was_down {
                if let Some(r) = flight().as_mut().and_then(|f| f.race.as_mut()) {
                    r.back();
                } else if let Ok(b) = bridge::get() {
                    b.toggle_rth();
                }
            }
            rth_was_down = rth_down;
            let keys_fly = focused && !was_paused && !watching && !menu_blocking && !menu_typing && flight().is_some();
            // A quick action bound to V keeps it.
            let record_down = keys_fly && !hotkeys.contains(&RECORD_KEY) && zrox_rt::win32::async_key_down(RECORD_KEY);
            if let Ok(b) = bridge::get() {
                if record_down && !record_was_down {
                    b.toggle_recording();
                }
                let way = if keys_fly {
                    zrox_rt::win32::async_key_down(TILT_KEYS[0]) as i32 - zrox_rt::win32::async_key_down(TILT_KEYS[1]) as i32
                } else {
                    0
                };
                b.set_tilt_input(way);
                let held = |keys: [i32; 2]| keys.iter().any(|k| !hotkeys.contains(k) && zrox_rt::win32::async_key_down(*k)) as i32;
                let zoom = if keys_fly { held(ZOOM_KEYS[0]) - held(ZOOM_KEYS[1]) } else { 0 };
                b.set_zoom_input(if b.camera_mode().is_some() { zoom } else { 0 });
                if zoom != 0 && b.camera_mode().is_none() {
                    if let Some(f) = flight().as_mut() {
                        f.zoom_hint_until = game.now_ms().saturating_add(2000);
                    }
                }
            }
            record_was_down = record_down;
            #[cfg(feature = "jitter-test")]
            jitter.tick(game, focused && !paused && !watching && !menu_blocking && !menu_typing);
            #[cfg(feature = "splash-test")]
            splash.tick(game, focused && !paused && !watching && !menu_blocking && !menu_typing);
            if altitude.is_some() {
                let marker_on = unsafe { &*MENU.0.get() }.player_marker();
                nav::sync_blip(game, (marker_on || radar_minimap) && !paused && !racing);
                if !paused && !racing {
                    if let Ok(b) = bridge::get() {
                        let dt = if last_trick_ms == 0 {
                            0.016
                        } else {
                            (now.saturating_sub(last_trick_ms) as f32 / 1000.0).clamp(0.0, 0.1)
                        };
                        let flags = b.flags();
                        let (v, at) = (b.velocity(), b.position());
                        let (impacts, taps) = (b.impact_count(), b.tap());
                        let (hits, tapped) = core::mem::replace(&mut last_touch, (impacts, taps));
                        let footing = flight().as_ref().map_or_else(Footing::default, |f| f.footing);
                        // Someone beside it: a touch on a person is no tap on a wall.
                        let person = || world::touches().iter().any(|c| c.kind == world::Touched::Ped && c.distance < 0.6);
                        let tap = match if taps != tapped { taps & 3 } else { 0 } {
                            1 if !person() => Some(tricks::Trick::WallTap),
                            2 if !person() => Some(tricks::Trick::CeilingTap),
                            _ => None,
                        };
                        trick_tracker().step(dt, &tricks::Pose {
                            armed: (flags & bridge::FLAG_ARMED) != 0,
                            on_ground: (flags & bridge::FLAG_ON_GROUND) != 0,
                            crashed: (flags & bridge::FLAG_CRASHED) != 0,
                            hit: impacts != hits,
                            tap,
                            rotation: b.rotation(),
                            spin: b.angular_velocity(),
                            velocity: [v.x, v.y, v.z],
                            position: [at.x, at.y, at.z],
                            // Nothing below: high up.
                            altitude: world::ground_clearance().unwrap_or(100.0),
                            throttle: b.throttle_stick(),
                            uptilt: b.uptilt().clamp(0.0, 70.0),
                            surface: footing.surface,
                            edge: footing.edge,
                            perch: footing.perch,
                        });
                        for t in trick_tracker().landed.drain(..) {
                            zrox::log!("leonidafpv: trick: {}", t.name(1));
                        }
                        let cur_best = trick_tracker().best();
                        if cur_best > saved_best {
                            saved_best = cur_best;
                            save_highscore(saved_best);
                        }
                    }
                }
                last_trick_ms = now;
            } else {
                last_trick_ms = 0;
            }
            phone::tick(game, flight().is_none() && !paused && !menu_blocking);
            if phone::take_launch_request() && !paused {
                if flight().is_none() {
                    let res = launch(game);
                    if let Err(e) = res {
                        zrox::log!("leonidafpv: phone start flight: {e:?}");
                    }
                } else {
                    park(game, "phone FPV tile");
                }
            }
            // The game's own race menus and results take the controller.
            let flying = flight().as_ref().is_some_and(|f| !f.race.as_ref().is_some_and(|r| r.game_has_controls()));
            pad_block::set((flying || cinematic || settings_open || menu_blocking) && !paused, settings_open || menu_blocking);
            if settings_open || menu_blocking {
                for c in FLY_BLOCKED.into_iter().chain(menu::BLOCKED) {
                    controls::disable_with_related(game, c);
                }
            }
            show_overlay(game, focused, paused, altitude, probe_kind);
            // SAFETY: home thread only, after show_overlay calls menu.tick().
            if let Some(action) = unsafe { &mut *MENU.0.get() }.take_action() {
                match action {
                    menu::MenuAction::StartFlight => {
                        if flight().is_none() {
                            let res = launch(game);
                            if let Err(e) = res {
                                zrox::log!("leonidafpv: menu start flight: {e:?}");
                            }
                        }
                    }
                    menu::MenuAction::OpenF4 => {
                        if let Ok(b) = bridge::get() {
                            b.send_host_cmd(3);
                        }
                    }
                    menu::MenuAction::OpenGimbalSetup => {
                        if let Ok(b) = bridge::get() {
                            b.send_host_cmd(4);
                        }
                    }
                    menu::MenuAction::ToggleSpot => {
                        spots::toggle(game, false);
                    }
                    menu::MenuAction::RemoveSpot(idx) => {
                        spots::remove_at(game, idx);
                    }
                    menu::MenuAction::RenameSpot(idx) => {
                        spots::rename_cycle(game, idx);
                    }
                    menu::MenuAction::RenameSpotTo(idx, name) => {
                        spots::rename_to(game, idx, &name);
                    }
                    menu::MenuAction::TeleportSpot(idx) => {
                        if flight().is_some() {
                            let _ = end_flight(game, "teleport to spot");
                        }
                        if let Some(m) = parked_model().take() {
                            m.remove();
                        }
                        if let Ok(b) = bridge::get() {
                            b.despawn();
                        }
                        spots::teleport_to(game, idx);
                    }
                }
            }
            spots::tick(game);
            Ok(Flow::Continue)
        });
        Ok(())
    });
}

/// Whether fpvhost can take a new drone or a parked one now.
fn ready(game: &Game<'_>) -> Result<&'static bridge::Bridge> {
    if game.cameras_rendering() {
        return Err(Error::Refused("another scripted camera is showing"));
    }
    host_ready()
}

fn host_ready() -> Result<&'static bridge::Bridge> {
    let b = bridge::get()?;
    match b.state() {
        // A drone still flying here has no camera any more (F2 held): the fresh one replaces it.
        bridge::STATE_READY | bridge::STATE_PARKED | bridge::STATE_FLYING => {}
        bridge::STATE_STARTING => return Err(Error::Refused("libfpv is still starting; try again in a moment")),
        _ => {
            zrox::log!("leonidafpv: fpvhost failed: {}", b.message());
            return Err(Error::Refused("libfpv failed to start (see fpvhost.log)"));
        }
    }
    if flight().is_some() {
        return Err(Error::Refused("a drone is already flying"));
    }
    if !b.idle() {
        return Err(Error::Refused("fpvhost is still busy with the last request"));
    }
    Ok(b)
}

/// The script camera fpvhost draws the drone's view into, showing from now on, and its object.
fn start_camera(game: &Game<'_>, at: Vec3, yaw: f32) -> Result<(Camera, usize)> {
    let camera = game.create_camera(at, Rotation { yaw, ..Rotation::default() }, 90.0)?;
    if let Err(e) = game.render_cameras(&camera, 0) {
        camera.destroy();
        return Err(e);
    }
    // The game's near clip (about 0.15 m) lets a camera pressed against a wall or roof see
    // through it; a real FPV camera sits a few centimetres behind its lens.
    let (near, far) = game.rendered_clip();
    if let Err(e) = camera.set_clip(0.02, far.max(500.0)) {
        zrox::log!("leonidafpv: could not set the near clip: {e}");
    }
    zrox::log!("leonidafpv: game clip was {near:.3} .. {far:.0}; now 0.02");
    let object = camera_object(camera);
    if object == 0 {
        let _ = game.stop_rendering_cameras(0);
        camera.destroy();
        return Err(Error::Refused("could not find the script camera's object"));
    }
    camera_guard::begin(game.now_ms() + HOLD_MS);
    Ok((camera, object))
}

fn new_flight(game: &Game<'_>, camera: Camera, start: Vec3, home: Vec3, model: Option<model::Model>) -> Flight {
    let now = game.now_ms();
    Flight {
        camera,
        started: now,
        next_report: now + 3000,
        next_model_check: now + 500,
        model_attempts: 0,
        recoveries: 0,
        probes: 0,
        next_focus: now,
        start,
        home,
        settle: Settle::start(now),
        seen: None,
        last_fpv: None,
        launch_floor: None,
        footing: Footing::default(),
        gear: option(bridge::OPT_PILOT_GEAR) == 1,
        kind: Airframe::Stock,
        render_kind: model.as_ref().map_or(Airframe::Stock, |m| m.kind),
        retry_native_at: 0,
        candidate: Airframe::Stock,
        recorded: Default::default(),
        model,
        outside: false,
        los: None,
        next_selection: 0,
        was_armed: false,
        mode_told: None,
        mode_next: 0,
        mode_since: 0,
        mode_toast_until: 0,
        zoom_hint_until: 0,
        osd_was_off: false,
        osd_toast_until: 0,
        arm_toast_until: 0,
        arm_toast_armed: false,
        last_gimbal_deg: None,
        gimbal_toast_deg: 0,
        gimbal_toast_until: 0,
        race: None,
    }
}

/// The race's drone if the player sits in it, else the parked drone, else a fresh one.
fn launch(game: &Game<'_>) -> Result<()> {
    if let Some(seat) = race::waiting(game) {
        take_over(game, seat)
    } else if bridge::get().is_ok_and(|b| b.state() == bridge::STATE_PARKED) {
        fly_on(game)
    } else {
        take_off(game)
    }
}

/// Flies the game's own drone race: a fresh drone where the race's is, which follows it.
fn take_over(game: &Game<'_>, seat: race::Seat) -> Result<()> {
    if preset::selected().is_some_and(|p| p.contains("chupito") || p.contains("mojito")) {
        // It can't launch from standing still, and a race starts from there.
        race::decline(seat.address);
        let _ = game.notify("LeonidaFPV: pick a quad to fly this race with your own drone");
        return Err(Error::Refused("a wing can't start a drone race"));
    }
    let b = host_ready()?;
    let player = game.player()?;
    let _ = game.set_streaming_focus(None, 0);
    let (camera, object) = start_camera(game, seat.at, seat.heading)?;
    let (planes, water) = world::surroundings(game, seat.at, Vec3::ZERO, Some(&player.entity()), seat.address, None);
    b.publish_world(&planes, water, None);
    b.set_race_in(true, true);
    b.set_game_running(false);
    b.spawn(seat.at, seat.heading, seat.at.z - takeoff::SPAWN_LIFT);
    b.attach_camera(object);
    if let Some(m) = parked_model().take() { m.remove(); }
    *home() = None;
    trick_tracker().reset_all();
    let now = game.now_ms();
    let mut fresh = new_flight(game, camera, seat.at, seat.at, None);
    fresh.gear = false;
    fresh.race = Some(race::Race::begin(game, seat, now));
    *flight() = Some(fresh);
    Ok(())
}

/// Flies the parked drone on from where it waits.
fn fly_on(game: &Game<'_>) -> Result<()> {
    let b = ready(game)?;
    let drone = b.position();
    if !drone.is_finite() {
        return Err(Error::Refused("the parked drone has no position"));
    }
    let player = game.player().ok();
    let feet = player.as_ref().and_then(|p| p.position().ok());
    // A drone parked far away: let the world there stream in first.
    if feet.is_some_and(|p| p.distance(drone) > 60.0) {
        let _ = game.set_streaming_focus(Some(drone), 2500);
    }
    let yaw = game.gameplay_camera().rotation.yaw;
    let (camera, object) = start_camera(game, drone, yaw)?;
    // Reuse a parked model. For a new one, wait for the flight's geometry
    // instead of allocating a temporary stock prop and immediately deleting it.
    let model = parked_model().take();
    if model.is_none() && b.drone_model() != 0 { native_quad::request_types(); }
    let own = model.as_ref().map_or(0, |m| m.address());
    let ignore = player.as_ref().map(|p| p.entity());
    let (planes, water) = world::surroundings(game, drone, Vec3::ZERO, ignore.as_ref(), own, None);
    b.publish_world(&planes, water, None);
    if planes.is_empty() {
        // Held until surfaces show up around it (see keep_flying).
        b.set_game_running(false);
    }
    b.resume();
    b.attach_camera(object);
    zrox::log!(
        "leonidafpv: flying on from ({:.2}, {:.2}, {:.2}), {} surfaces there, camera {} object {object:#x}",
        drone.x, drone.y, drone.z, planes.len(), camera.id()
    );
    let start_home = home().unwrap_or(drone);
    *flight() = Some(new_flight(game, camera, drone, start_home, model));
    Ok(())
}

/// A fresh drone on the ground in front of the player.
fn take_off(game: &Game<'_>) -> Result<()> {
    let b = ready(game)?;
    let player = game.player()?;
    // The world may still be streaming around the last drone, far away: bring it back here.
    let _ = game.set_streaming_focus(None, 0);
    let at = player.position()?;
    let view = game.gameplay_camera();
    let yaw = view.rotation.yaw;
    let forward = look_direction(Rotation { yaw, ..Rotation::default() });
    let target = at + forward * 2.0;
    let hit = game.raycast(target + Vec3::UP * 2.0, target - Vec3::UP * 10.0, Hits::MAP, Some(&player.entity()))?
        .filter(|h| h.position.is_finite() && h.normal.is_finite() && h.normal.z.abs() > 0.5)
        .ok_or(Error::Refused("no solid take-off surface ahead"))?;
    let ground = hit.position.z;
    let n = if hit.normal.z < 0.0 { hit.normal * -1.0 } else { hit.normal };
    let mut launch_floor = Some(takeoff::map_floor([target.x, target.y, ground], [n.x, n.y, n.z]));
    let spawn = Vec3::new(target.x, target.y, ground + takeoff::SPAWN_LIFT);

    let (camera, object) = start_camera(game, spawn + Vec3::UP * 0.05, yaw)?;
    let centre = spawn + Vec3::UP * 0.1;
    let (mut planes, water) = world::surroundings(game, centre, Vec3::ZERO, Some(&player.entity()), 0, None);
    takeoff::support(&mut launch_floor, [centre.x, centre.y, centre.z], &mut planes);
    b.publish_world(&planes, water, None);
    zrox::log!("leonidafpv: {} surfaces around the take-off point, water {:?}", planes.len(), water);
    b.set_game_running(false);
    b.spawn(spawn, yaw, ground);
    b.attach_camera(object);
    // Avoid destroying a complete whoop and creating a temporary stock drone
    // in the same tick that switches cameras and replaces the physics body.
    let rows = zrox_rt::math::basis(yaw);
    let enabled = b.drone_model() != 0;
    let model = parked_model().take().and_then(|mut m| {
        if enabled && m.relaunch(game, centre, rows) { return Some(m); }
        m.remove();
        None
    });
    if enabled && model.is_none() { native_quad::request_types(); }
    zrox::log!(
        "leonidafpv: take-off at ({:.2}, {:.2}, {:.2}) heading {:.3}, camera {} object {object:#x}",
        spawn.x, spawn.y, spawn.z, yaw, camera.id()
    );
    *home() = Some(spawn);
    trick_tracker().reset_all();
    let mut fresh = new_flight(game, camera, centre, spawn, model);
    fresh.launch_floor = launch_floor;
    *flight() = Some(fresh);
    Ok(())
}

/// The game's object behind a script camera handle, which fpvhost writes the view into.
fn camera_object(camera: Camera) -> usize {
    let lookup: extern "C" fn(i32) -> usize =
        // SAFETY: the loader only links this mod into game build 1.0.2.1, where this is the
        // handle lookup the SET_CAM_* commands use; called under the script lock as they do.
        unsafe { core::mem::transmute(zrox::hooks::game_base() + CAM_FROM_HANDLE_RVA as usize) };
    zrox_rt::engine::script_locked(|| lookup(camera.id()))
}

/// The world streams around the drone, not the character, once the drone is this far from him
/// sideways (checked every FOCUS_EVERY_MS). The game keeps vehicles solid only within about 30 m of
/// its focus: with the handover at 60 m, the drone flew through cars and buses between about 30
/// and 68 m from the character and landed on them closer in or farther out.
const FOCUS_FROM_M: f32 = 15.0;
/// Often enough that a fast drone (36 m/s at 130 km/h) does not outrun its own solid zone.
const FOCUS_EVERY_MS: u64 = 300;

fn follow_view(
    game: &Game<'_>, f: &mut Flight, drone: Vec3, rotation: [f32; 4],
    now: u64, surfaces: &[bridge::Plane],
) -> Option<Vec3> {
    let cam = f.los.as_mut()?;
    let velocity = bridge::get().map_or(Vec3::ZERO, |b| b.velocity());
    match los::follow(game, cam, drone, rotation, velocity, f.kind, now, surfaces) {
        Ok(dir) => dir,
        Err(e) => {
            zrox::log!("leonidafpv: LOS unavailable ({e}), returning to FPV");
            if cam.view == los::View::Chase {
                // The drone was already placed for this frame. Hide it before switching back.
                if let Some(m) = f.model.as_mut() { m.suspend(game); }
            }
            toggle_view(game, f);
            None
        }
    }
}

/// Keeps the flight going; returns the drone's height above the take-off point.
fn keep_flying(game: &Game<'_>, paused: bool, probe_kind: &mut Airframe) -> Option<f32> {
    let now = game.now_ms();
    let f = flight().as_mut()?;
    if !f.camera.exists() {
        park(game, "the game removed the camera");
        return None;
    }
    if !paused && f.race.as_mut().is_some_and(|r| !r.goes_on(game, now)) {
        end_flight(game, "the race is over");
        return None;
    }
    let race_menus = f.race.as_ref().is_some_and(|r| r.game_has_controls());
    // The game clears a disable at its next input update, so this is renewed every call.
    if !paused && !race_menus {
        for c in FLY_BLOCKED {
            controls::disable_with_related(game, c);
        }
    }
    if !f.outside && !water::showing() {
        camera_guard::renew(now + HOLD_MS);
        // The race may show its result with a camera of its own.
        if !race_menus && (!game.cameras_rendering() || !f.camera.is_rendering()) {
            if game.render_cameras(&f.camera, 0).is_ok() {
                f.recoveries += 1;
                if f.recoveries <= 5 {
                    zrox::log!("leonidafpv: took the screen back ({})", f.recoveries);
                }
            }
        }
    }
    let b = bridge::get().ok()?;
    // fpvhost handled the take-off but has no drone (it could not create one): give the player
    // the character back, with fpvhost's reason, rather than a camera nothing moves.
    if b.idle() && b.state() == bridge::STATE_READY {
        let why = b.message();
        let _ = end_flight(game, "fpvhost has no drone");
        zrox::log!("leonidafpv: no drone: {why}");
        let _ = game.notify(&alloc::format!("LeonidaFPV: {why} (see fpvhost.log)"));
        return None;
    }
    // Take a single snapshot for entity placement, overlay and reaction gating.
    // All live bridge fields remain live, including during a seek or view change.
    let was_watching = f.recorded.track.watching();
    if let Some(track) = b.track() { f.recorded.track = track; }
    let track = f.recorded.track;
    if track.watching() && f.outside { toggle_view(game, f); }
    if was_watching != track.watching() {
        f.seen = None;
        f.last_fpv = None;
        f.next_focus = now;
        listener::set_player(None);
        if was_watching {
            let _ = game.set_streaming_focus(None, 0);
            b.set_game_running(false);
            if f.settle == Settle::Flying { f.settle = Settle::start(now); }
        }
    }
    f.recorded.update(game, b.drone_model() != 0 && b.idle(), paused);
    if track.watching() {
        if let Some(m) = &mut f.model { m.suspend(game); }
        // Only the viewing camera streams this part of the map. No world
        // publication, ground recovery, contact calibration or live steering.
        if now >= f.next_focus {
            if let Some(p) = track.focus() {
                let _ = game.set_streaming_focus(Some(p), 2500);
            }
            f.next_focus = now + FOCUS_EVERY_MS;
        }
        return (track.mode == bridge::Track::GOGGLES).then_some(track.altitude);
    }
    // Until fpvhost has handled the spawn, its position is still the last flight's (or zero).
    let idle = b.idle();
    let drone = if idle { b.position() } else { f.start };
    if !drone.is_finite() {
        return None;
    }
    // F4 returns to libfpv's original launch point. Hold before any model work or probes.
    let at = [drone.x, drone.y, drone.z];
    let mut jumped = false;
    if idle {
        if let Some((was, when)) = f.seen.replace((drone, now)) {
            let distance = was.distance(drone);
            jumped = takeoff::returned_home(distance, now.saturating_sub(when), at, [f.home.x, f.home.y, f.home.z]);
            if let Some(r) = f.race.as_mut() {
                // libfpv's own reset (F4): the race's start needs its pad under the drone.
                let far = distance > 5.0 + 150.0 * now.saturating_sub(when) as f32 / 1000.0;
                if far && !r.just_moved(now) { r.restart(); }
                jumped = false;
            }
            if jumped {
                b.set_game_running(false);
                f.settle = Settle::respawn(now);
                f.launch_floor = None;
                f.next_focus = now;
                zrox::log!("leonidafpv: respawn after a jump of {distance:.0} m; waiting for launch floor");
            }
        }
    }
    if let Some(r) = f.race.as_mut().filter(|_| idle && !paused && b.state() == bridge::STATE_FLYING) {
        if b.rth_state() != 0 {
            // The radio's Return home switch: a race goes back along its line instead.
            if b.host_idle() {
                b.toggle_rth();
                r.back();
            }
        } else if r.step(game, b, drone, now) {
            // Not where the race's drone was: this tick's pose is still the old one.
            f.seen = None;
            f.last_fpv = None;
            return None;
        }
    }
    // Defer selection until the host publishes this flight's geometry.
    let geometry = b.props();
    if b.idle() && b.state()==bridge::STATE_FLYING && !paused {
        if let Some(p)=geometry {
            let candidate = Airframe::candidate(&p);
            if candidate != f.candidate || now >= f.next_selection {
                f.candidate = candidate;
                f.next_selection = now + 500;
                let matches_preset = candidate.preset_key()
                    .is_none_or(|key| preset::selected().as_deref() == Some(key));
                let confirmed = if matches_preset { candidate } else { Airframe::Stock };
                if confirmed != f.kind {
                    f.retry_native_at = 0;
                    f.model_attempts = 0;
                }
                f.kind = confirmed;
                *probe_kind = confirmed;
                // A refusal to create a prop must never revoke LOS eligibility.
                // Retry the native model independently of preset revalidation.
                // Reserve the wing even while its pack streams. A stock drone
                // would be the wrong silhouette for a single-pusher aircraft.
                let render = if confirmed.wing() || (b.drone_model() != 0
                    && confirmed != Airframe::Stock
                    && now >= f.retry_native_at
                    && (confirmed == f.render_kind || native_quad::spin_ready(confirmed, false)))
                { confirmed } else { Airframe::Stock };
                if render != f.render_kind {
                    f.render_kind = render;
                    f.model_attempts = 0;
                    f.next_model_check = now;
                }
            }
            if f.los.is_some_and(|v| v.view != los::View::Chase) && !f.kind.supports_los(&p) {
                zrox::log!("leonidafpv: leaving LOS after preset/geometry change, kind={:?}", f.kind);
                toggle_view(game,f);
                overlay::unsupported_los(game);
            }
            // Keep a usable stock fallback until its replacement exists.
            // A different private frame, however, belongs to the old preset.
            if f.model.as_ref().is_some_and(|m| b.drone_model() == 0
                || ((m.kind != Airframe::Stock || f.kind.wing())
                    && m.kind != f.render_kind)) {
                if let Some(old) = f.model.take() { old.remove(); }
                f.next_model_check = now;
                f.model_attempts = 0;
            }
        }
    }
    let rotation = b.rotation();
    let chase = f.los.is_some_and(|cam| cam.view == los::View::Chase);
    let tracking_direction = if !paused && !chase {
        follow_view(game, f, drone, rotation, now, &[])
    } else { None };
    // Only the render prop may move behind the lens. All probes still use the actual position.
    let fpv_view = !f.outside && game.cameras_rendering() && f.camera.is_rendering();
    // The prop's archetype may be missing at takeoff. Probe only on the game
    // thread, without creating a second entity while a drawable streams in.
    if f.race.is_none() && f.model.as_ref().is_none_or(|m| m.kind != f.render_kind)
        && geometry.is_some() && !paused && b.drone_model() != 0 && b.idle()
        && b.state() == bridge::STATE_FLYING && now >= f.next_model_check
        && rotation.iter().all(|v| v.is_finite())
    {
        f.model_attempts += 1;
        if f.model_attempts<=3 || f.model_attempts%10==0 {native_quad::report_types();}
        f.next_model_check = now + if f.model_attempts <= 6 || f.outside { 500 } else { 1500 };
        if let Some(next) = model::Model::spawn(drone, model::rows(rotation), f.render_kind) {
            if let Some(old) = f.model.replace(next) { old.remove(); }
            zrox::log!("leonidafpv: drone model recovered after {} checks", f.model_attempts);
            f.model_attempts = 0;
        } else if f.model.is_none() && f.render_kind != Airframe::Stock && !f.render_kind.wing()
            && f.model_attempts % 10 == 3 {
            // Prefer the correct quad on every retry. Only back off if the
            // fallback actually exists, never when both creations failed.
            if let Some(stock) = model::Model::spawn(drone, model::rows(rotation), Airframe::Stock) {
                f.model = Some(stock);
                f.render_kind = Airframe::Stock;
                f.retry_native_at = now + 10000;
                f.model_attempts = 0;
            }
        }
    }
    if let Some(m) = f.model.as_mut() {
        // Until fpvhost has handled the spawn the prop stays where it was created; a non-finite
        // rotation would write NaN rows into the live prop: skip this tick.
        if b.idle() && rotation.iter().all(|v| v.is_finite()) && !m.place_flight(game, drone, model::rows(rotation), fpv_view.then_some(f.camera), b, f.outside || water::showing(), paused) {
            f.model = None;
            f.next_model_check = now;
            zrox::log!("leonidafpv: drone model: the game removed it; flying on without it");
        }
    }
    if idle && !paused && rotation.iter().all(|v| v.is_finite()) {
        let rows = model::rows(rotation);
        if let Some(r) = f.race.as_mut() { r.place(game, drone, rows, fpv_view); }
        lights::draw(game, b, drone, rows);
    }
    let own = f.race.as_ref().map(|r| r.address()).or(f.model.as_ref().map(|m| m.address())).unwrap_or(0);
    let player = game.player().ok();
    let ignore = player.as_ref().map(|p| p.entity());
    if idle && matches!(f.settle, Settle::Respawn { .. }) {
        // Only the map at the launch elevation can release F4. Cast from above so a
        // centre that dipped slightly into the ground still gets a front-face hit.
        let origin = Vec3::new(drone.x, drone.y, f.home.z);
        let reach = Vec3::UP * 0.20;
        f.launch_floor = game.raycast(origin + reach, origin - reach, Hits::MAP, ignore.as_ref())
            .ok().flatten().filter(|hit| hit.entity.is_none())
            .map(|hit| {
                let (p, n) = (hit.position, hit.normal);
                takeoff::map_floor([p.x, p.y, p.z], [n.x, n.y, n.z])
            })
            .filter(|floor| takeoff::confirms_floor(at, f.home.z - takeoff::SPAWN_LIFT, floor));
    }
    let sweep = world::sweep(geometry.as_ref(), *probe_kind, rotation);
    let (mut planes, water) = world::surroundings(game, drone, b.velocity(), ignore.as_ref(), own, sweep);
    // Chase needs the current surfaces, after we have moved the visible
    // assembly. A separate ray before placement could see last frame's wing.
    if chase && !paused && !water::showing() {
        follow_view(game, f, drone, rotation, now, &planes);
    }
    if takeoff::support(&mut f.launch_floor, at, &mut planes) && f.probes == 0 {
        zrox::log!("leonidafpv: retaining measured take-off surface during streaming");
    }
    // The camera visible to the script is from the preceding draw. Traffic advances
    // from that draw to the next by the frame duration available on THIS tick.
    // A fresh flight, pause, view switch or large gap gets a clean first frame.
    let step = if fpv_view && f.los.is_none() && !paused && !jumped && idle
        && f.settle == Settle::Flying && b.state() == bridge::STATE_FLYING
        && b.armed() && !b.overlay_open() && b.water_state() == 0
    {
        let seconds = zrox::commands::frame_time(game);
        f.last_fpv.replace((now, b.velocity())).and_then(|(then, v)| {
            let gap = now.saturating_sub(then) as f32 * 0.001;
            if !(0.005..0.080).contains(&seconds) || gap < seconds * 0.4 || gap > seconds * 1.7 {
                return None;
            }
            let last = game.rendered_camera();
            let p = last.position;
            let axis = look_direction(last.rotation);
            Some(bridge::CameraStep {
                last_lens: [p.x, p.y, p.z],
                velocity: [v.x, v.y, v.z],
                forward: [axis.x, axis.y, axis.z],
                fov: last.fov,
                seconds,
            })
        })
    } else {
        f.last_fpv = None;
        None
    };
    b.publish_world(&planes, water, step);
    {
        let v = b.velocity();
        let mut around = tricks::Surroundings::from_hits(planes.iter().map(|p| (p.point, p.normal)), at, [v.x, v.y, v.z]);
        around.car = world::touches().iter().filter(|c| c.kind == world::Touched::Vehicle)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .map(|c| tricks::Car {
                id: (c.address >> 4) as u32,
                faster: (v - c.velocity).length(),
                own: c.velocity.length(),
                near: c.distance,
            });
        trick_tracker().set_surroundings(around);
        f.footing = footing(game, b, drone, v, &planes, &f.footing, ignore.as_ref(), own);
    }
    if let Some(m) = f.model.as_mut() {
        m.calibrate(drone, model::rows(rotation)[2], b.idle() && !b.armed() && b.velocity().length() < 0.04, &planes);
    }
    f.probes += 1;
    // Publish the measured floor before allowing the next physics step.
    // A race's drone waits on its pad, often with nothing else around it.
    if f.settle != Settle::Flying && ((f.race.is_some() && idle) || f.settle.ready(now, idle, &planes, f.launch_floor.as_ref())) {
        if matches!(f.settle, Settle::Respawn { .. }) {
            zrox::log!("leonidafpv: respawn floor confirmed at launch elevation");
        }
        zrox::log!("leonidafpv: {} surfaces around the drone; flying", planes.len());
        f.settle = Settle::Flying;
        b.set_game_running(!paused);
    }
    // The drone is heard from the character's feet when the player chose so.
    // In a race the player is on board: a clean picture all the way round.
    b.set_pilot(if f.race.is_some() { Some(drone) } else { player.as_ref().and_then(|p| p.position().ok()) });
    // When libfpv hears the drone from the pilot ("Hear the drone from": the pilot, nowhere, or
    // Auto on the outside view), the game's own sound is heard from the character's head too,
    // facing the character's way. A failed read keeps the last head for this tick.
    if b.flags() & bridge::FLAG_HEARD_FROM_PILOT == 0 {
        listener::set_player(None);
    } else if let Some(head) = player.as_ref().and_then(|p| {
        let facing = look_direction(Rotation { yaw: p.heading().ok()?, ..Rotation::default() });
        Some((p.position().ok()? + Vec3::UP * 0.7, tracking_direction.unwrap_or(facing)))
    }) {
        listener::set_player(Some(head));
    }
    // Let the world (and its collision) stream around the drone once it is away from the player.
    if now >= f.next_focus {
        f.next_focus = now + FOCUS_EVERY_MS;
        // Sideways only: a drone that dived far below the map must not pull the world away
        // from the player. Lower than the player is not enough for that: a drone landed at 22 m
        // with him on a hill lost its ground this way, and fell through the world.
        let far = player.as_ref().and_then(|p| p.position().ok()).is_some_and(|p| {
            let (dx, dy) = (p.x - drone.x, p.y - drone.y);
            dx * dx + dy * dy > FOCUS_FROM_M * FOCUS_FROM_M && drone.z > (p.z - 30.0).min(-30.0)
        });
        if far {
            let _ = game.set_streaming_focus(Some(drone), 2500);
        } else if jumped {
            // Back beside the player: the focus held for the place the drone left goes at once.
            let _ = game.set_streaming_focus(None, 0);
        }
    }
    if now >= f.next_report {
        let secs = (now + 5000 - f.next_report) as f32 / 1000.0;
        f.next_report = now + 5000;
        zrox::log!("leonidafpv: drone flags {:#x}", b.flags());
        zrox::log!(
            "leonidafpv: {}s: drone at ({:.1}, {:.1}, {:.1}) {:.0} km/h armed {} camera writes {}; {} surfaces, water {:?}, {:.0} probe rounds/s; character {:.0} m away",
            (now - f.started) / 1000, drone.x, drone.y, drone.z, b.speed_kmh(), b.armed(), b.writes(),
            planes.len(), water, f.probes as f32 / secs.max(1.0),
            player.as_ref().and_then(|p| p.position().ok()).map_or(-1.0, |p| p.distance(drone))
        );
        if let Some(cam) = f.los.as_mut().filter(|c| c.view == los::View::Chase) {
            zrox::log!("leonidafpv: chase minimum camera distance {:.3} m", cam.chase.take_min_range());
        }
        f.probes = 0;
    }
    if f.outside || water::showing() {
        return None; // no OSD over a view from outside
    }
    // Betaflight's altitude is the height above where it armed: here, above the take-off point.
    Some(drone.z - f.home.z)
}

/// What the drone slides or stands on, for the tricks.
#[derive(Clone, Copy, Default)]
struct Footing {
    /// Metres to what is straight below or above, when it is close.
    surface: Option<f32>,
    edge: bool,
    perch: bool,
    /// Where `perch` was looked for.
    at: Option<Vec3>,
}

/// Costs a few probes, only while the drone slides without thrust or has just come to rest.
#[allow(clippy::too_many_arguments)]
fn footing(
    game: &Game<'_>, b: &bridge::Bridge, at: Vec3, v: Vec3, planes: &[bridge::Plane], last: &Footing,
    ignore: Option<&zrox::Entity<'_>>, own: usize,
) -> Footing {
    let flags = b.flags();
    let on_ground = flags & bridge::FLAG_ON_GROUND != 0;
    let mut out = Footing::default();
    if flags & bridge::FLAG_CRASHED != 0 {
        return out;
    }
    let speed = v.length();
    // The hits straight under and over it.
    let straight = |sign: f32| {
        planes.iter().filter_map(|p| {
            let d = Vec3::new(p.point[0], p.point[1], p.point[2]) - at;
            let dist = d.length();
            (d.z * sign > dist * 0.94 && dist <= tricks::SLIDE_NEAR_M).then_some((dist, Vec3::new(p.normal[0], p.normal[1], p.normal[2])))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let below = straight(-1.0);
    let (under, normal) = below.unwrap_or((0.1, Vec3::UP));
    if (!b.armed() || b.throttle_stick() < tricks::SLIDE_THROTTLE) && speed >= tricks::SLIDE_END_MS {
        out.surface = match (below, straight(1.0)) {
            (Some(a), Some(b)) => Some(a.0.min(b.0)),
            (a, b) => a.or(b).map(|h| h.0),
        };
        let flat = Vec3::new(v.x, v.y, 0.0).length();
        if flat >= 1.0 && normal.z > 0.5 && (below.is_some() || on_ground) {
            let side = Vec3::new(v.y / flat, -v.x / flat, 0.0);
            out.edge = world::ends_beside(game, at, normal, under, &[side, side * -1.0], 0.3, ignore, own);
        }
    }
    if on_ground && speed < 2.0 {
        // Asked again only after it moved.
        if last.at.is_some_and(|p| (p - at).length() < 0.05) {
            out.perch = last.perch;
            out.at = last.at;
        } else {
            const R: f32 = core::f32::consts::FRAC_1_SQRT_2;
            const ROUND: [(f32, f32); 8] = [(1.0, 0.0), (R, R), (0.0, 1.0), (-R, R), (-1.0, 0.0), (-R, -R), (0.0, -1.0), (R, -R)];
            out.perch = world::ends_beside(game, at, Vec3::UP, under, &ROUND.map(|(x, y)| Vec3::new(x, y, 0.0)), 1.0, ignore, own);
            out.at = Some(at);
        }
    }
    out
}

/// A parked drone hovers, or falls and comes to rest: the surfaces around it stay current while it moves.
fn keep_parked(game: &Game<'_>, probe_kind: Airframe) {
    let Ok(b) = bridge::get() else { return };
    let (drone, velocity) = (b.position(), b.velocity());
    if b.state() != bridge::STATE_PARKED || !b.idle() || !drone.is_finite() {
        return;
    }
    // The prop left at the parked drone follows it while it falls and comes to rest.
    let rotation = b.rotation();
    // Hovering, its props turn.
    static HOVERED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
    let hovers = b.armed();
    let landed = HOVERED.swap(hovers, core::sync::atomic::Ordering::Relaxed) && !hovers;
    let gone = parked_model().as_mut().is_some_and(|m| {
        if landed {
            m.park(game);
        }
        let rows = model::rows(rotation);
        rotation.iter().all(|v| v.is_finite())
            && !if hovers { m.place_flight(game, drone, rows, None, b, true, false) } else { m.place(game, drone, rows, false) }
    });
    if gone {
        *parked_model() = None;
        zrox::log!("leonidafpv: drone model: the game removed the parked drone's prop");
    }
    if velocity.length() < 0.1 {
        return;
    }
    let own = parked_model().as_ref().map_or(0, |m| m.address());
    let player = game.player().ok();
    let ignore = player.as_ref().map(|p| p.entity());
    let geometry = b.props();
    let sweep = world::sweep(geometry.as_ref(), probe_kind, rotation);
    let (planes, water) = world::surroundings(game, drone, velocity, ignore.as_ref(), own, sweep);
    // None found: the world there may not be loaded (parked far away); keep the last set.
    if !planes.is_empty() {
        b.publish_world(&planes, water, None);
    }
}

/// F1: hands the screen to the game's own camera, or takes it back for the FPV camera. Only the
/// view changes: the drone flies on and the controls stay kept from the character.
fn toggle_view(game: &Game<'_>, f: &mut Flight) {
    let previous_los=f.los.take();
    f.outside = !f.outside;
    if let Ok(b) = bridge::get() {
        b.set_view(f.outside);
    }
    if f.outside {
        camera_guard::release();
        if f.model.is_none() {
            f.next_model_check = game.now_ms();
        }
        let _ = game.stop_rendering_cameras(0);
    } else {
        camera_guard::renew(game.now_ms() + HOLD_MS);
        // A failure here is retried by keep_flying's take-back.
        let _ = game.render_cameras(&f.camera, 0);
    }
    los::destroy(previous_los);
    zrox::log!("leonidafpv: view: {}, drone model: {}", if f.outside { "outside (the game's camera)" } else { "FPV" },
        f.model.as_ref().map_or("absent", |m| m.status()));
}

/// The flying drone's position and velocity, while people should react to it.
fn reacting_drone() -> Option<(Vec3, Vec3)> {
    let f = flight().as_ref()?;
    let b = bridge::get().ok()?;
    (!f.recorded.track.watching() && f.settle == Settle::Flying && b.idle() && b.state() == bridge::STATE_FLYING).then(|| (b.position(), b.velocity()))
}

/// Puts the menu, the OSD and the props on screen as the options and the flight want them.
fn show_overlay(game: &Game<'_>, focused: bool, paused: bool, altitude: Option<f32>, confirmed: Airframe) {
    // SAFETY: home thread only, like FLIGHT.
    let menu = unsafe { &mut *MENU.0.get() };
    let b = bridge::get().ok();
    let view = menu.tick(game, b, focused, paused);
    hero_tex::tick(game, view.is_some());
    let hk_names = menu.hotkey_names();
    let values = menu.values();
    let value = |i: usize| values.get(i).copied().unwrap_or(0);
    let mut cells = [0u8; bridge::OSD_CELLS];
    let mut frame = overlay::Frame { simple: None, grid: None, digital: value(bridge::OPT_VIDEO) == 1, wide: value(bridge::OPT_ASPECT) == 1, props: None, video: None, signal: None, sticks: None, crosshair: false, guides: 0, nav: None, trick: None, osd_warn: None, menu: view };
    let mut signal = alloc::vec::Vec::new();
    // What analog.dll draws instead of the movie while a video without the OSD records.
    let mut own_osd = alloc::string::String::new();
    if paused {
        // Hide the FPV OSD, props, and analog video over GTA VI's pause/map menu.
        if let Some(b) = b {
            b.set_pilot_osd("");
        }
        overlay::update(game, frame);
        return;
    }
    if flight().as_ref().is_some_and(|f| f.settle.show_help(game.now_ms())) {
        // The game's own hints are hidden in flight. Show recovery even with OSD off.
        cells.fill(b' ');
        let fresh_hint = alloc::format!("HOLD {} FOR A FRESH DRONE", hk_names[0].to_ascii_uppercase());
        for (row, text) in [(7, "WAITING FOR GROUND"), (9, fresh_hint.as_str())] {
            let start = row * bridge::OSD_COLS + (bridge::OSD_COLS - text.len().min(bridge::OSD_COLS)) / 2;
            let len = text.len().min(bridge::OSD_COLS);
            cells[start..start + len].copy_from_slice(&text.as_bytes()[..len]);
        }
        // Normal grid updates always use even sequence numbers.
        frame.grid = Some((-1, &cells, 16));
    } else if flight().as_ref().is_some_and(|f| f.los.is_some() && f.model.is_none()
        && f.model_attempts >= 3) && b.is_some_and(|b| b.drone_model() != 0) {
        // Tracking is latched while the game is declining new props. Give the
        // pilot a reason for the empty view and a way back to the flight.
        cells.fill(b' ');
        let fpv_hint = alloc::format!("TAP {} FOR FPV", hk_names[2].to_ascii_uppercase());
        for (row, text) in [(12, "WAITING FOR DRONE MODEL"), (13, fpv_hint.as_str())] {
            let start = row * bridge::OSD_COLS + (bridge::OSD_COLS - text.len().min(bridge::OSD_COLS)) / 2;
            let len = text.len().min(bridge::OSD_COLS);
            cells[start..start + len].copy_from_slice(&text.as_bytes()[..len]);
        }
        frame.grid = Some((-3, &cells, 16));
    } else if let (Some(b), Some(alt)) = (b, altitude) {
        let replay = flight().as_ref().map(|f| f.recorded.track).filter(|t| t.watching());
        let osd_off = replay.map_or_else(|| b.flags(), |r| r.flags) & bridge::FLAG_OSD_DISABLED != 0;
        let home_pt = flight().as_ref().map(|f| [f.home.x, f.home.y]);
        let pilot_pos_v3 = game.player().ok().and_then(|p| p.position().ok());
        let session_secs = flight().as_ref().map_or(0, |f| ((game.now_ms().saturating_sub(f.started)) / 1000) as u32);
        let (rc_src, rc_needs_setup, _, _, _) = b.rc_live();
        let rr = b.raw_radio();
        let radio_only = rr.radio_only;
        let rc_connected = if radio_only {
            rc_src == 1 || (rc_src == 4 && rr.axis_count > 0)
        } else {
            rc_src == 1 || rc_src == 2 || (rc_src == 4 && rr.axis_count > 0)
        };
        let arm_bound = rr.aux_kind[0] != 0 && rr.aux_index[0] >= 0;
        let now_ms = game.now_ms();
        let armed_now = (b.flags() & bridge::FLAG_ARMED) != 0;
        // A new flight mode shows for 2 s. It has to last a moment first: Betaflight starts up in
        // Acro, and coming home and turtle mode are not the pilot's choice.
        // While a drone swapped in the air is held, how to take over shows instead.
        let swap_hold = if armed_now { rr.swap_hold } else { 0 };
        let mode_toast = flight().as_mut().filter(|f| replay.is_none() && f.race.is_none()).and_then(|f| {
            let mode = if b.camera_mode().is_some() { 2 } else { ((b.flags() & bridge::FLAG_MODE_ANGLE) == 0) as usize };
            if b.rth_state() != 0 || b.wing_mode().is_some() || b.flags() & bridge::FLAG_TURTLE != 0 || swap_hold != 0 || mode != f.mode_next {
                f.mode_next = mode;
                f.mode_since = now_ms;
            } else if f.mode_told != Some(mode) && now_ms.saturating_sub(f.mode_since) >= if armed_now { 80 } else { 600 } {
                if f.mode_told.is_some() {
                    f.mode_toast_until = now_ms.saturating_add(2000);
                }
                f.mode_told = Some(mode);
            }
            if swap_hold != 0 {
                return dji::SWAP_HOLDS.get(swap_hold - 1).copied();
            }
            if now_ms < f.zoom_hint_until && mode != 2 {
                return Some(dji::ZOOM_HINT);
            }
            (now_ms < f.mode_toast_until).then(|| dji::MODE_NAMES[f.mode_told.unwrap_or(mode)])
        });
        let (arm_toast, gimbal_toast) = if replay.is_none() {
            let cur_gimbal = (b.dji_telemetry().camera_tilt_deg.clamp(-90.0, 75.0) + if b.dji_telemetry().camera_tilt_deg >= 0.0 { 0.5 } else { -0.5 }) as i32;
            if let Some(f) = flight().as_mut() {
                if armed_now != f.was_armed {
                    f.was_armed = armed_now;
                    f.arm_toast_armed = armed_now;
                    f.arm_toast_until = now_ms.saturating_add(2000);
                }
                if let Some(prev) = f.last_gimbal_deg {
                    if (cur_gimbal - prev).abs() >= 1 {
                        f.last_gimbal_deg = Some(cur_gimbal);
                        f.gimbal_toast_deg = cur_gimbal;
                        f.gimbal_toast_until = now_ms.saturating_add(1500);
                    }
                } else {
                    f.last_gimbal_deg = Some(cur_gimbal);
                }
                let at = if now_ms < f.arm_toast_until { Some(f.arm_toast_armed) } else { None };
                let gt = if now_ms < f.gimbal_toast_until { Some(f.gimbal_toast_deg) } else { None };
                (at, gt)
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };
        // A wing has its own OSD (airspeed, way home, INAV's mode) in place of the quad layouts.
        let osd_mode = match value(bridge::OPT_OSD) {
            0..=3 if b.wing_mode().is_some() => 3,
            mode => mode,
        };
        // A replay has no zoom of its own.
        let zoom = b.camera_zoom().filter(|_| replay.is_none());
        // An empty screen looks broken: say that the OSD is switched off, and what brings it back.
        let osd_toast = flight().as_mut().filter(|_| replay.is_none()).is_some_and(|f| {
            let off = b.flags() & bridge::FLAG_OSD_DISABLED != 0;
            if off != f.osd_was_off {
                f.osd_was_off = off;
                f.osd_toast_until = if off { now_ms.saturating_add(4000) } else { 0 };
            }
            now_ms < f.osd_toast_until
        });
        match osd_mode {
            mode @ (0 | 1) if !osd_off => {
                let mut telem = b.dji_telemetry();
                telem.zoom = zoom;
                let variant = if mode == 1 { dji::DjiVariant::O4 } else { dji::DjiVariant::Avata2 };
                let hk_refs = [
                    hk_names[0].as_str(),
                    hk_names[1].as_str(),
                    hk_names[2].as_str(),
                    hk_names[3].as_str(),
                    hk_names[4].as_str(),
                ];
                frame.simple = Some(dji::dji_text_with_hotkeys(dji::DjiOsdInput {
                    variant,
                    telemetry: &telem,
                    altitude: alt,
                    ground_clearance: world::ground_clearance(),
                    gnss_sats: world::gnss_satellites(),
                    home: home_pt,
                    wide: frame.wide,
                    digital: frame.digital,
                    session_secs,
                    gimbal_ladder: menu.gimbal_ladder(),
                    player_marker: menu.player_marker(),
                    pilot_pos: pilot_pos_v3.map(|p| [p.x, p.y, p.z]),
                    rc_connected: if replay.is_some() { true } else { rc_connected },
                    rc_needs_setup: if replay.is_some() { false } else { rc_needs_setup },
                    radio_only,
                    arm_bound,
                    gamepad: rc_src == 2,
                    pad_holds: rr.pad_holds && replay.is_none(),
                    arm_toast,
                    mode_toast,
                    gimbal_toast,
                }, hk_refs));
            }
            2 if !osd_off => {
                let mut telem = b.dji_telemetry();
                telem.zoom = zoom;
                let hk_refs = [
                    hk_names[0].as_str(),
                    hk_names[1].as_str(),
                    hk_names[2].as_str(),
                    hk_names[3].as_str(),
                    hk_names[4].as_str(),
                ];
                frame.simple = Some(antigravity::a1_text_with_hotkeys(antigravity::A1OsdInput {
                    telemetry: &telem,
                    altitude: alt,
                    ground_clearance: world::ground_clearance(),
                    gnss_sats: world::gnss_satellites(),
                    home: home_pt,
                    wide: frame.wide,
                    digital: frame.digital,
                    session_secs,
                    player_marker: menu.player_marker(),
                    pilot_pos: pilot_pos_v3.map(|p| [p.x, p.y, p.z]),
                    rc_connected: if replay.is_some() { true } else { rc_connected },
                    rc_needs_setup: if replay.is_some() { false } else { rc_needs_setup },
                    radio_only,
                    arm_bound,
                    gamepad: rc_src == 2,
                    pad_holds: rr.pad_holds && replay.is_none(),
                    arm_toast,
                    mode_toast,
                    gimbal_toast,
                    rth_state: b.rth_state(),
                }, hk_refs));
            }
            3 if !osd_off => {
                if let Some((seq, rows)) = b.osd(&mut cells) {
                    // Strip Betaflight's baked center `-+-` glyphs (0x72, 0x73, 0x74)
                    // so `OSD -> Crosshair` controls the single reticle cleanly across presets.
                    let strip_rows = (rows as usize).min(bridge::OSD_CELLS / bridge::OSD_COLS);
                    for r in 6..strip_rows.min(9) {
                        let base = r * bridge::OSD_COLS;
                        for c in 12..=14 {
                            if cells[base + c] == 0x72 && cells[base + c + 1] == 0x73 && cells[base + c + 2] == 0x74 {
                                cells[base + c] = b' ';
                                cells[base + c + 1] = b' ';
                                cells[base + c + 2] = b' ';
                            }
                        }
                    }
                    // Betaflight flies Camera mode in Angle; the pilot chose Camera.
                    if b.camera_mode().is_some() {
                        if let Some(at) = cells.windows(4).position(|c| c == b"ANGL") {
                            cells[at..at + 4].copy_from_slice(b"CAM ");
                            // The zoom goes beside it, on whichever side is empty.
                            let text = dji::zoom_text(zoom).to_uppercase();
                            let (n, row) = (text.len(), at / bridge::OSD_COLS);
                            let spot = [Some(at + 4), at.checked_sub(n + 1)].into_iter().flatten().find(|&s| {
                                n > 0 && s / bridge::OSD_COLS == row && (s + n - 1) / bridge::OSD_COLS == row
                                    && cells[s..s + n].iter().all(|&c| c == 0 || c == b' ')
                            });
                            if let Some(s) = spot {
                                cells[s..s + n].copy_from_slice(text.as_bytes());
                            }
                        }
                    }
                    frame.grid = Some((seq, &cells[..], rows));
                }
            }
            4 if !osd_off => {
                let (volts, speed) = replay.map_or_else(|| (b.cell_voltage(), b.speed_kmh()), |r| (r.volts, r.speed));
                let (volts, speed, mut alt) = overlay::simple_text(volts, speed, alt);
                if zoom.is_some() {
                    alt = alloc::format!("{}   {alt}", dji::zoom_text(zoom));
                }
                frame.simple = Some((volts, speed, alt));
            }
            _ => {}
        }
        if replay.is_none() && !matches!(osd_mode, 0 | 1 | 2 if !osd_off) {
            let telem = b.dji_telemetry();
            let upside_down = dji::is_upside_down(&telem);
            if !rc_connected {
                frame.osd_warn = Some(alloc::string::String::from(if radio_only {
                    "No controller detected. Connect radio or turn off Radio-only"
                } else {
                    "No controller detected. Connect a radio or gamepad"
                }));
            } else if rc_connected && rc_needs_setup {
                frame.osd_warn = Some(alloc::format!("Controller not calibrated. Open {} > RADIO > CALIBRATE", hk_names[4]));
            } else if ((b.flags() & bridge::FLAG_CRASHED) != 0 || upside_down) && (b.flags() & bridge::FLAG_TURTLE == 0) && arm_toast != Some(true) {
                frame.osd_warn = Some(alloc::format!("Upside down - Press {} to flip upright (or use Turtle mode)", hk_names[1]));
            } else if osd_toast {
                frame.osd_warn = Some(menu::osd_off_note(&rr));
            } else if let Some(is_armed) = arm_toast {
                frame.osd_warn = Some(alloc::string::String::from(if is_armed { "ARMED" } else { "DISARMED" }));
            } else if let Some(mode) = mode_toast {
                frame.osd_warn = Some(alloc::string::String::from(mode));
            } else if let Some(g_deg) = gimbal_toast {
                frame.osd_warn = Some(alloc::format!("{g_deg}°"));
            } else if rr.pad_holds && replay.is_none() {
                frame.osd_warn = Some(alloc::string::String::from(dji::PAD_HOLDS));
            } else if !armed_now && telem.arming_disable.split_whitespace().any(|t| t == "THROTTLE") {
                frame.osd_warn = Some(if !arm_bound && rc_src != 2 {
                    dji::sticks_low(&hk_names[4])
                } else {
                    alloc::format!("Lower throttle & press Arm to take off ({} > RADIO > CONTROL)", hk_names[4])
                });
            } else if !armed_now && rc_connected && !rc_needs_setup && telem.arming_disable.split_whitespace().all(|t| matches!(t, "CMS" | "OSD_MENU" | "CLI" | "MSP")) {
                frame.osd_warn = Some(dji::arm_hint(arm_bound, rc_src == 2, &hk_names[4]));
            }
        }
        frame.video = Some(b.video_noise());
        if let Some((seq, n, pic, roll)) = b.signal(&mut signal) {
            frame.signal = Some(overlay::Signal { seq, lines: &signal[..], count: n, picture: pic, roll });
        }
        // Camera mode hangs the lens below the drone's nose on a gimbal: no props in the picture.
        if value(bridge::OPT_PROPS) == 0 && (replay.is_some() || b.camera_mode().is_none()) {
            frame.props = if let Some(track) = replay {
                track.props()
                    .filter(|p| !p.wing() && !Airframe::candidate(p).hides_props())
                    .map(|p| (p, track.kind()))
            } else if !confirmed.hides_props() {
                b.props()
                    .filter(|p| !p.wing() && !Airframe::candidate(p).hides_props())
                    .map(|p| (p, confirmed))
            } else {
                None
            };
        }
        if !osd_off && menu.stick_overlay() {
            frame.sticks = Some(b.rc_live().2);
        }
        frame.crosshair = !osd_off && menu.crosshair();
        if !osd_off {
            let telem = b.dji_telemetry();
            frame.nav = nav::format_payload(&nav::NavInput {
                drone_pos: b.position(),
                cam_fwd: telem.cam_forward,
                cam_right: telem.cam_right,
                fov_y_deg: telem.camera_fov_y,
                wide: frame.wide,
                pilot_pos: pilot_pos_v3,
                waypoint: nav::waypoint(),
                rth_state: b.rth_state(),
                radar_on: menu.radar_compass(),
                minimap_on: menu.radar_minimap(),
                marker_on: menu.player_marker(),
            });
            // The combo art's texture URL rides along (empty until uploaded: Osd.hx draws shapes then).
            frame.trick = trick_tracker()
                .format_payload(menu.tricks_counter())
                .map(|p| alloc::format!("{p}|{}", hero_tex::url_for_combo(game)));
        }
    }
    if let Ok(b) = bridge::get() {
        // Below the OSD. While recording, analog.dll draws it instead, where the video misses it.
        let own_view = flight().as_ref().is_some_and(|f| !f.outside && !f.recorded.track.watching());
        if own_view && frame.menu.is_none() && b.state() == bridge::STATE_FLYING && b.rec_state() != bridge::REC_ON {
            frame.guides = b.camera_grid();
        }
        let notice = record_notice(b, game.now_ms());
        if notice.is_some() {
            frame.osd_warn = notice;
        } else if frame.osd_warn.is_none() {
            frame.osd_warn = flight().as_ref().and_then(|f| f.race.as_ref()).and_then(|r| r.line(game, b));
        }
        // The movie would be in the video. analog.dll draws the OSD instead, after the recorder has its copy.
        if b.recording_clean() {
            own_osd = pilot_osd(&mut frame);
        }
    }
    if let Some(b) = b {
        b.set_pilot_osd(&own_osd);
    }
    overlay::update(game, frame);
}

/// Takes the OSD out of the movie's frame, as fpvhost/pilot_styles.h reads it: whether the picture is
/// 16:9 and digital, the style, its text, its alerts, sticks, crosshair, compass, tricks and the warning.
fn pilot_osd(frame: &mut overlay::Frame<'_>) -> alloc::string::String {
    use core::fmt::Write;
    let (style, fields, alerts) = match (frame.grid.take(), frame.simple.take()) {
        (Some((_, cells, rows)), _) => {
            let mut hex = alloc::format!("{rows}\t");
            for c in cells {
                let _ = write!(hex, "{c:02x}");
            }
            ("grid", hex, Default::default())
        }
        (None, Some((kind, fields, alerts))) if kind == "dji" => ("dji", fields, alerts),
        (None, Some((kind, fields, alerts))) if kind == "a1" => ("a1", fields, alerts),
        (None, Some((volts, speed, height))) => ("simple", alloc::format!("{volts}\t{speed}\t{height}"), Default::default()),
        (None, None) => ("", Default::default(), Default::default()),
    };
    let sticks = frame.sticks.take().map_or_else(Default::default, |[a, b, c, d]| alloc::format!("{a:.2},{b:.2},{c:.2},{d:.2}"));
    let crosshair = core::mem::take(&mut frame.crosshair) as u8;
    let nav = frame.nav.take().unwrap_or_default();
    let trick = frame.trick.take().unwrap_or_default();
    let warn = frame.osd_warn.take().unwrap_or_default();
    alloc::format!(
        "{}{}\x1e{style}\x1e{fields}\x1e{alerts}\x1e{sticks}\x1e{crosshair}\x1e{nav}\x1e{trick}\x1e{warn}",
        frame.wide as u8, frame.digital as u8,
    )
}

/// A short word when a recording starts, is saved or fails, whatever OSD is on.
fn record_notice(b: &bridge::Bridge, now: u64) -> Option<alloc::string::String> {
    use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    static WAS: AtomicU32 = AtomicU32::new(0);
    static UNTIL: AtomicU64 = AtomicU64::new(0);
    let state = b.rec_state();
    let was = WAS.swap(state, Ordering::Relaxed);
    // Off after a failure is only the host clearing it.
    if was != state && state != bridge::REC_SAVING && (state != 0 || was != bridge::REC_FAILED) {
        UNTIL.store(now + if state == bridge::REC_ON { 1200 } else { 4000 }, Ordering::Relaxed);
    }
    if now >= UNTIL.load(Ordering::Relaxed) || state == bridge::REC_SAVING {
        return None;
    }
    Some(match state {
        bridge::REC_ON => "Recording".into(),
        bridge::REC_FAILED => b.rec_message(),
        _ => alloc::format!("Saved {}", b.rec_message()),
    })
}

/// War mode: the drone hit a vehicle or a person. The explosion goes off, the cinematic camera
/// takes the screen from the FPV camera, and the drone is gone (F2 takes off a new one).
fn detonate(game: &Game<'_>, blast: Vec3, incoming: Vec3) {
    let Some(f) = flight().take() else { return };
    nav::clear_blip(game);
    trick_tracker().break_streak();
    water::drop_camera();
    war::detonate(game, blast, incoming);
    if let Some(m) = f.model {
        m.remove();
    }
    if let Some(m) = parked_model().take() {
        m.remove();
    }
    *home() = None;
    let mut released = true;
    if let Ok(b) = bridge::get() {
        released = b.detach_camera();
        b.set_pilot(None);
        b.set_view(false);
        b.despawn();
    }
    listener::set_player(None);
    if !war::cinematic() {
        camera_guard::release();
        lights::stop();
        let _ = game.stop_rendering_cameras(0);
    }
    los::destroy(f.los);
    if !released {
        zrox::log!("leonidafpv: fpvhost was still writing the camera; leaving it alive rather than destroying it under a write");
    } else if f.camera.exists() {
        f.camera.destroy();
    }
    zrox::log!("leonidafpv: war mode: the drone exploded after {}s of flight", (game.now_ms() - f.started) / 1000);
}

/// Parks the drone (fpvhost disarms it, and it comes to rest) and gives the normal camera back.
fn park(game: &Game<'_>, reason: &str) {
    if let Some(settle) = end_flight(game, reason) {
        park_drone(settle);
    }
}

fn park_drone(settle: Settle) {
    let Ok(b) = bridge::get() else { return };
    if matches!(settle, Settle::Respawn { .. }) {
        // Parking resumes gravity. Cancel an unsupported respawn instead of
        // leaving a falling drone for the next F2 to resume below the map.
        if let Some(m) = parked_model().take() {
            m.remove();
        }
        b.despawn();
        zrox::log!("leonidafpv: cancelled respawn while waiting for ground");
    } else {
        b.park();
    }
}

/// Return the camera to the player and tell the caller how the flight ended.
fn end_flight(game: &Game<'_>, reason: &str) -> Option<Settle> {
    let mut f = flight().take()?;
    water::drop_camera();
    let race = f.race.take();
    nav::clear_blip(game);
    trick_tracker().break_streak();
    if f.recorded.track.watching() { let _ = game.set_streaming_focus(None, 0); }
    // The prop stays where the drone rests, shown now that the FPV camera is gone.
    if let Some(mut m) = f.model {
        m.park(game);
        *parked_model() = Some(m);
    }
    let mut released = true;
    if let Ok(b) = bridge::get() {
        released = b.detach_camera();
        b.set_pilot(None);
        b.set_view(false);
    }
    listener::set_player(None);
    let blocked = camera_guard::release();
    lights::stop();
    let _ = game.stop_rendering_cameras(0);
    los::destroy(f.los);
    if !released {
        zrox::log!("leonidafpv: fpvhost was still writing the camera; leaving it alive rather than destroying it under a write");
    } else if f.camera.exists() {
        f.camera.destroy();
    }
    zrox::log!(
        "leonidafpv: camera back to the player ({reason}) after {}s; game stop calls held back {blocked}, screen re-taken {}",
        (game.now_ms() - f.started) / 1000,
        f.recoveries
    );
    if let Some(r) = race {
        // The game flies its own drone again: nothing of ours to park.
        r.release(game);
        race::decline(r.address());
        if let Ok(b) = bridge::get() {
            b.set_race_in(false, false);
            b.despawn();
        }
        return None;
    }
    Some(f.settle)
}
