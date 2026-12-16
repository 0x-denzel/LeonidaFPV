//! Native Scaleform starter menu (F12 or M). Keep F4 free for libfpv's full ImGui setup/calibration window.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use zrox::audio::{self, SoundName};
use zrox::controls::{self, Control};
use zrox::Game;

use crate::bridge::{self, Bridge};
use crate::poll_vk;

// Keyboard virtual-key codes.
const VK_BACK: i32 = 0x08;
const VK_TAB: i32 = 0x09;
const VK_RETURN: i32 = 0x0D;
const VK_SHIFT: i32 = 0x10;
const VK_SPACE: i32 = 0x20;
const VK_PRIOR: i32 = 0x21; // Page Up
const VK_NEXT: i32 = 0x22; // Page Down
const VK_LEFT: i32 = 0x25;
const VK_UP: i32 = 0x26;
const VK_RIGHT: i32 = 0x27;
const VK_DOWN: i32 = 0x28;
const VK_DELETE: i32 = 0x2E;
const VK_1: i32 = 0x31;
const VK_A: i32 = 0x41;
const VK_D: i32 = 0x44;
const VK_E: i32 = 0x45;
const VK_Q: i32 = 0x51;
const VK_S: i32 = 0x53;
const VK_W: i32 = 0x57;
const VK_F12: i32 = 0x7B;
const VK_OEM_4: i32 = 0xDB; // '[' previous Radio submenu
const VK_OEM_6: i32 = 0xDD; // ']' next Radio submenu

// Controller navigation inputs (enabled while FLY_BLOCKED + menu::BLOCKED suppress character & weapons).
const FRONTEND_UP: Control = Control::named("INPUT_FRONTEND_UP");
const FRONTEND_DOWN: Control = Control::named("INPUT_FRONTEND_DOWN");
const FRONTEND_LEFT: Control = Control::named("INPUT_FRONTEND_LEFT");
const FRONTEND_RIGHT: Control = Control::named("INPUT_FRONTEND_RIGHT");
const FRONTEND_ACCEPT: Control = Control::named("INPUT_FRONTEND_ACCEPT");
const FRONTEND_CANCEL: Control = Control::named("INPUT_FRONTEND_CANCEL");
const FRONTEND_LB: Control = Control::named("INPUT_FRONTEND_LB");
const FRONTEND_RB: Control = Control::named("INPUT_FRONTEND_RB");
const SCRIPT_LB: Control = Control::named("INPUT_SCRIPT_LB");
const SCRIPT_RB: Control = Control::named("INPUT_SCRIPT_RB");

/// Controls suppressed while the menu is open (or right after Esc/B closes it) so 1-6, Q/E,
/// Space, F, Backspace, mouse look and D-Pad/bumpers don't move the player or spin the camera.
pub const BLOCKED: [Control; 36] = [
    controls::PHONE,
    controls::LOOK_LR,
    controls::LOOK_UD,
    Control::named("INPUT_LOOK_LEFT_ONLY"),
    Control::named("INPUT_LOOK_RIGHT_ONLY"),
    Control::named("INPUT_LOOK_UP_ONLY"),
    Control::named("INPUT_LOOK_DOWN_ONLY"),
    Control::named("INPUT_LOOK_BEHIND"),
    Control::named("INPUT_MOVE_UP_ONLY"),
    Control::named("INPUT_MOVE_DOWN_ONLY"),
    Control::named("INPUT_MOVE_LEFT_ONLY"),
    Control::named("INPUT_MOVE_RIGHT_ONLY"),
    controls::ATTACK,
    controls::AIM,
    controls::JUMP,
    controls::SPRINT,
    controls::COVER,
    controls::RELOAD,
    controls::ENTER,
    controls::CONTEXT,
    controls::DUCK,
    Control::named("INPUT_SELECT_WEAPON"),
    Control::named("INPUT_OPEN_WHEEL_MENU"),
    Control::named("INPUT_CHARACTER_WHEEL"),
    Control::named("INPUT_WEAPON_WHEEL_NEXT"),
    Control::named("INPUT_WEAPON_WHEEL_PREV"),
    Control::named("INPUT_SELECT_NEXT_WEAPON"),
    Control::named("INPUT_SELECT_PREV_WEAPON"),
    Control::named("INPUT_SELECT_WEAPON_UNARMED"),
    Control::named("INPUT_SELECT_WEAPON_MELEE"),
    Control::named("INPUT_SELECT_WEAPON_HANDGUN"),
    Control::named("INPUT_SELECT_WEAPON_SHOTGUN"),
    Control::named("INPUT_SELECT_WEAPON_SMG"),
    Control::named("INPUT_SELECT_WEAPON_AUTO_RIFLE"),
    Control::named("INPUT_SELECT_WEAPON_SNIPER"),
    controls::FRONTEND_PAUSE,
];

const HOLD_DELAY_MS: u64 = 320;
const HOLD_REPEAT_MS: u64 = 90;

const RATE_CENTER: [i32; 5] = [70, 100, 70, 200, 250];
const RATE_MAX: [i32; 5] = [670, 450, 670, 750, 850];
const RATE_EXPO: [i32; 5] = [0, 30, 0, 50, 40];

#[derive(Clone, Copy)]
struct DroneMeta {
    name: &'static str,
    hero: &'static str,
    weight: &'static str,
    battery: &'static str,
    motor: &'static str,
    props: &'static str,
    cam: &'static str,
    video: &'static str,
}

const DRONES: [DroneMeta; 11] = [
    DroneMeta {
        name: "DJI Avata 2",
        hero: "avata2",
        weight: "377 g",
        battery: "4S 2150mAh",
        motor: "1404 3800kV",
        props: "3-blade ducted",
        cam: "DJI O3 / Goggles 3",
        video: "Digital",
    },
    DroneMeta {
        name: "Freestyler (5\" 6S)",
        hero: "five",
        weight: "648 g",
        battery: "6S 1300mAh",
        motor: "2207 1950kV",
        props: "5.1x4.3x3",
        cam: "HDZero Nano 90",
        video: "Digital / Analog",
    },
    DroneMeta {
        name: "PropEater(5\" Racer)",
        hero: "five",
        weight: "495 g",
        battery: "6S 1100mAh",
        motor: "2306 2050kV",
        props: "5.1x4.6x3",
        cam: "Foxeer Predator",
        video: "Analog",
    },
    DroneMeta {
        name: "270 Supra(5\" Racer)",
        hero: "five",
        weight: "510 g",
        battery: "6S 1100mAh",
        motor: "2207 2050kV",
        props: "5.1x4.5x3",
        cam: "Foxeer Predator",
        video: "Analog",
    },
    DroneMeta {
        name: "SkyDart350(3.5\")",
        hero: "five",
        weight: "265 g",
        battery: "4S 850mAh",
        motor: "1404 3800kV",
        props: "3.5x2.5x3",
        cam: "Caddx Ratel",
        video: "Analog",
    },
    DroneMeta {
        name: "vtx-slayer-one(4\")",
        hero: "five",
        weight: "310 g",
        battery: "4S 850mAh",
        motor: "1804 3450kV",
        props: "4.0x2.5x3",
        cam: "Caddx Ratel",
        video: "Analog",
    },
    DroneMeta {
        name: "vtx-slayer-one(3\")",
        hero: "whoop75",
        weight: "225 g",
        battery: "4S 650mAh",
        motor: "1404 4500kV",
        props: "3.0x2.0x3",
        cam: "RunCam Nano",
        video: "Analog",
    },
    DroneMeta {
        name: "Meteor 75 Pro (Chonky AF Edition)",
        hero: "whoop75",
        weight: "42 g",
        battery: "1S 550mAh",
        motor: "1102 22000kV",
        props: "45mm 3-blade",
        cam: "C03 Analog",
        video: "Analog",
    },
    DroneMeta {
        name: "Fluid75 II",
        hero: "whoop75",
        weight: "38 g",
        battery: "1S 450mAh",
        motor: "0802 19500kV",
        props: "40mm 3-blade",
        cam: "RunCam Nano",
        video: "Analog",
    },
    DroneMeta {
        name: "BetaFPV Air65 II Freestyle",
        hero: "whoop65",
        weight: "24 g",
        battery: "1S 300mAh",
        motor: "0702 23000kV",
        props: "31mm 2-blade",
        cam: "C03 Analog",
        video: "Analog",
    },
    DroneMeta {
        name: "Nomade (7\" long range)",
        hero: "seven",
        weight: "940 g",
        battery: "6S 4000mAh",
        motor: "2806.5 1300kV",
        props: "7x3.5x3",
        cam: "Caddx Polar",
        video: "Digital / Analog",
    },
];

pub struct View {
    pub rows: String,
    pub selected: i32,
    pub footer: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    StartFlight,
    OpenF4,
    OpenGimbalSetup,
}

#[inline]
fn vk_edge(vk: i32) -> (bool, bool) {
    poll_vk(vk)
}

#[derive(Clone, Copy)]
struct RepeatKey {
    down: bool,
    since: u64,
    next: u64,
}

impl RepeatKey {
    const fn new() -> Self {
        Self { down: false, since: 0, next: 0 }
    }

    fn poll(&mut self, held: bool, now: u64) -> bool {
        if !held {
            self.down = false;
            return false;
        }
        if !self.down {
            self.down = true;
            self.since = now;
            self.next = now + HOLD_DELAY_MS;
            return true;
        }
        if now >= self.next {
            self.next = now + HOLD_REPEAT_MS;
            return true;
        }
        false
    }

    fn reset(&mut self) {
        self.down = false;
    }
}

#[derive(Clone, Copy)]
enum RowKind {
    Action,
    Toggle,
    Check,
    Slider,
    Segment,
    Value,
}

#[derive(Clone, Copy)]
enum RowTarget {
    StartFlight,
    HostCmd(u32),
    Option(usize),
    OptionInv(usize),
    PresetStep,
    PresetPick(usize),
    FlightMode,
    GimbalLadder,
    StickOverlay,
    Crosshair,
    DirectionRadar,
    PlayerMarker,
    TricksCounter,
    OpenF4,
    OpenGimbalSetup,
    // Tab 4 (Radio) targets
    CalStart,
    CalBack,
    CalUseCenter,
    CalIncDeadzone,
    CalSkipStep,
    CalCancel,
    CalModePick(u8),
    CalModeConfirm,
    CalDialConfirm,
    CalDialSkip,
    CalDialKeep,
    CalDialToggleMode,
    CalSave(bool), // false = Stay in Calibrate, true = Fine-tune (Rates)
    CalRestart,
    RatePreset,
    RateType,
    RateAxis,
    RateParam(u8), // 1=rc_rate, 2=srate, 3=expo, 4=thr_mid, 5=thr_expo
    AuxBind(usize),
    RthBind,
    StickModeSelect,
    DeadzoneStep,
    RadioStatusInfo,
    // About view targets
    LangStep,
    AboutNoop,
    AboutBack,
}

struct RowDef {
    kind: RowKind,
    label: &'static str,
    val: String,
    caption: &'static str,
    target: RowTarget,
}

#[derive(Clone, Copy)]
enum UiSound {
    Open,
    Close,
    Nav,
    Step,
    Tab,
    Select,
}

#[derive(Clone, Copy)]
struct SoundPair {
    set: u32,
    sound: u32,
}

impl SoundPair {
    const NONE: Self = Self { set: 0, sound: 0 };
}

struct SoundBank {
    probed: bool,
    open: SoundPair,
    close: SoundPair,
    nav: SoundPair,
    step: SoundPair,
    tab: SoundPair,
    select: SoundPair,
}

impl SoundBank {
    const fn new() -> Self {
        Self {
            probed: false,
            open: SoundPair::NONE,
            close: SoundPair::NONE,
            nav: SoundPair::NONE,
            step: SoundPair::NONE,
            tab: SoundPair::NONE,
            select: SoundPair::NONE,
        }
    }

    fn probe(&mut self, game: &Game<'_>) {
        if self.probed {
            return;
        }
        self.probed = true;
        // Try standard RAGE frontend soundsets + zrox's verified GTA VI HUD sound hash.
        const SETS: [&str; 4] = [
            "HUD_FRONTEND_DEFAULT_SOUNDSET",
            "HUD_FREEMODE_SOUNDSET",
            "HUD_AWARDS",
            "HUD_Toast_Soundset",
        ];
        let find = |names: &[&str]| -> SoundPair {
            for &s in &SETS {
                for &n in names {
                    let sh = SoundName::from(s);
                    let nh = SoundName::from(n);
                    if audio::sound_exists(game, sh, nh) {
                        return SoundPair { set: sh.0, sound: nh.0 };
                    }
                }
            }
            if audio::sound_exists(game, 0xC39B_8368u32, 0x2290_93E8u32) {
                return SoundPair { set: 0xC39B_8368u32, sound: 0x2290_93E8u32 };
            }
            SoundPair::NONE
        };
        self.nav = find(&["NAV_UP_DOWN", "HIGHLIGHT_NAV_UP_DOWN", "NAV", "Highlight_Move"]);
        self.step = find(&["NAV_LEFT_RIGHT", "NAV_UP_DOWN", "TOGGLE_ON", "SELECT"]);
        self.tab = find(&["NAV_LEFT_RIGHT", "PAUSE_MENU_TAB", "SELECT", "NAV_UP_DOWN"]);
        self.select = find(&["SELECT", "CONFIRM", "TOGGLE_ON", "OK"]);
        self.open = find(&["PAUSE_MENU_OPEN", "SELECT", "TOGGLE_ON"]);
        self.close = find(&["BACK", "CANCEL", "PAUSE_MENU_CLOSE", "SELECT"]);
        zrox::log!(
            "leonidafpv: menu sounds probed (nav={:#x}/{:#x}, select={:#x}/{:#x}, close={:#x}/{:#x})",
            self.nav.set,
            self.nav.sound,
            self.select.set,
            self.select.sound,
            self.close.set,
            self.close.sound
        );
    }

    fn play(&mut self, game: &Game<'_>, kind: UiSound) {
        self.probe(game);
        let p = match kind {
            UiSound::Open => self.open,
            UiSound::Close => self.close,
            UiSound::Nav => self.nav,
            UiSound::Step => self.step,
            UiSound::Tab => self.tab,
            UiSound::Select => self.select,
        };
        if p.set != 0 && p.sound != 0 {
            let _ = audio::play_frontend(game, p.set, p.sound);
        }
    }
}

struct AuxListen {
    aux_idx: usize,
    base_axes: [f32; 8],
    base_btns: u32,
    started_ms: u64,
}

#[derive(Clone)]
struct LiftoffCal {
    stage: u8, // 0=Idle, 1=RotateAll, 2=Center0, 3=LeftUp, 4=Center1, 5=LeftRight, 6=Center2, 7=RightUp, 8=Center3, 9=RightRight, 10=Center4, 11=StickMode, 12=GimbalDial, 13=Finished
    stage_ms: u64,
    hold_ms: u64,
    hold_axis: i32,
    min: [f32; 8],
    max: [f32; 8],
    center: [f32; 8],
    base: [f32; 8],
    saw_move: [bool; 8],
    claimed: [bool; 8],
    phys_axis: [i32; 4], // [L_Y, L_X, R_Y, R_X]
    phys_inv: [bool; 4],
    deadzone: f32,
    center_alert: bool,
    mode_preview: u8,
    gimbal_only: bool,
    set_gimbal: bool,
    gimbal_axis: i32,
    gimbal_inv: bool,
    gimbal_analog: bool,
    gimbal_center: f32,
    gimbal_min: f32,
    gimbal_max: f32,
    gimbal_peak_abs: f32,
    gimbal_auto_ms: u64,
    pending_commit: bool,
    status_hint: String,
}

const CAL_SETTLE_MS: u64 = 650;

fn ceil_secs(remaining_ms: u64) -> i32 {
    (((remaining_ms + 999) / 1000).max(1)) as i32
}

impl LiftoffCal {
    const fn new() -> Self {
        Self {
            stage: 0,
            stage_ms: 0,
            hold_ms: 0,
            hold_axis: -1,
            min: [-1.0; 8],
            max: [1.0; 8],
            center: [0.0; 8],
            base: [0.0; 8],
            saw_move: [false; 8],
            claimed: [false; 8],
            phys_axis: [-1; 4],
            phys_inv: [false; 4],
            deadzone: 0.04,
            center_alert: false,
            mode_preview: 2,
            gimbal_only: false,
            set_gimbal: true,
            gimbal_axis: -1,
            gimbal_inv: false,
            gimbal_analog: false,
            gimbal_center: 0.0,
            gimbal_min: -1.0,
            gimbal_max: 1.0,
            gimbal_peak_abs: 0.0,
            gimbal_auto_ms: 0,
            pending_commit: false,
            status_hint: String::new(),
        }
    }

    fn active(&self) -> bool {
        self.stage != 0
    }

    fn reset(&mut self) {
        self.stage = 0;
        self.stage_ms = 0;
        self.hold_ms = 0;
        self.hold_axis = -1;
        self.center_alert = false;
        self.gimbal_only = false;
        self.gimbal_auto_ms = 0;
        self.pending_commit = false;
        self.status_hint.clear();
    }

    /// Stage 12: every stick axis is masked and the resting values re-snapshotted, so only the
    /// dial (or another spare axis) can be captured.
    fn enter_gimbal_stage(&mut self, rr: &bridge::RawRadio, now: u64) {
        self.stage = 12;
        self.stage_ms = now;
        self.hold_ms = 0;
        self.hold_axis = -1;
        self.gimbal_auto_ms = 0;
        self.center_alert = false;
        self.base = rr.raw_axes;
        self.claimed = [false; 8];
        for &a in self.phys_axis.iter().chain(rr.stick_axes.iter()) {
            if (0..8).contains(&a) {
                self.claimed[a as usize] = true;
            }
        }
        self.status_hint = Self::default_hint(12).into();
    }

    fn unclaim(&mut self, slot: usize) {
        let ax = self.phys_axis[slot];
        if (0..8).contains(&ax) {
            self.claimed[ax as usize] = false;
        }
        self.phys_axis[slot] = -1;
        self.phys_inv[slot] = false;
    }

    /// One step back through the guided flow. Leaves the wizard (stage 0) from the first step.
    fn go_back(&mut self, rr: &bridge::RawRadio, now: u64) {
        if self.gimbal_only || self.stage <= 1 {
            self.reset();
            return;
        }
        match self.stage {
            13 => {
                self.enter_gimbal_stage(rr, now);
                return;
            }
            12 => self.stage = 11,
            11 => {
                self.unclaim(3);
                self.stage = 9;
            }
            2 => self.stage = 1,
            4 | 6 | 8 | 10 => {
                let slot = ((self.stage - 4) / 2) as usize;
                self.unclaim(slot);
                self.stage -= 1;
            }
            3 | 5 | 7 | 9 => {
                if self.stage > 3 {
                    let prev = ((self.stage - 5) / 2) as usize;
                    self.unclaim(prev);
                }
                self.stage = if self.stage > 3 { self.stage - 2 } else { 1 };
            }
            _ => {}
        }
        if self.stage == 1 {
            self.min = rr.raw_axes;
            self.max = rr.raw_axes;
            self.base = rr.raw_axes;
            self.saw_move = [false; 8];
        }
        self.stage_ms = now;
        self.hold_ms = 0;
        self.hold_axis = -1;
        self.center_alert = false;
        self.status_hint = Self::default_hint(self.stage).into();
    }

    /// (progress %, countdown seconds, status line, done) for the live capture card.
    fn live_status(&self, now: u64) -> (i32, i32, &'static str, bool) {
        match self.stage {
            1 => {
                let since = now.saturating_sub(self.stage_ms);
                let el = since.saturating_sub(CAL_SETTLE_MS);
                let pct = (el / 50).min(100) as i32;
                let left = if since < CAL_SETTLE_MS { "Positioning view..." } else { "Rotate both sticks to record limits..." };
                (pct, ceil_secs(5000u64.saturating_sub(el)), left, false)
            }
            2 | 4 | 6 | 8 | 10 => {
                if self.hold_ms > 0 {
                    let el = now.saturating_sub(self.hold_ms);
                    ((el / 30).min(100) as i32, ceil_secs(3000u64.saturating_sub(el)), "Centered, holding steady...", false)
                } else {
                    (0, 3, "Center the sticks...", false)
                }
            }
            3 | 5 | 7 | 9 => {
                if self.hold_axis >= 0 && self.hold_ms > 0 {
                    let el = now.saturating_sub(self.hold_ms);
                    ((el / 50).min(100) as i32, ceil_secs(5000u64.saturating_sub(el)), "Capturing, keep holding...", false)
                } else if now.saturating_sub(self.stage_ms) < CAL_SETTLE_MS {
                    (0, 5, "Positioning view...", false)
                } else {
                    (0, 5, "Push and hold the stick to capture...", false)
                }
            }
            12 => {
                if self.gimbal_auto_ms != 0 {
                    let el = now.saturating_sub(self.gimbal_auto_ms);
                    ((el / 20).min(100) as i32, ceil_secs(2000u64.saturating_sub(el)), "Dial captured, saving...", true)
                } else {
                    (0, 2, "Turn your dial to bind it automatically...", false)
                }
            }
            _ => (100, 0, "Ready", true),
        }
    }

    /// Liftoff-style universal bars (LH, LV, RH, RV), whether the pilot has taken over from the
    /// demo animation, and the controller stick positions (positive = right / up).
    fn ui_state(&self, rr: &bridge::RawRadio) -> ([(f32, f32, f32, bool); 4], bool) {
        const SLOTS: [usize; 4] = [1, 0, 3, 2];
        const FALLBACK: [i32; 4] = [3, 2, 0, 1];
        let cnt = rr.axis_count.clamp(0, 8) as usize;
        let s1 = self.stage == 1;
        let active_bar: i32 = match self.stage {
            3 => 1,
            5 => 0,
            7 => 3,
            9 => 2,
            _ => -1,
        };
        let norm = |ax: i32, inv: bool| -> f32 {
            if ax < 0 || ax as usize >= cnt {
                return 0.0;
            }
            let a = ax as usize;
            let c = if s1 { 0.0 } else { self.center[a] };
            let span = if s1 { 1.0 } else { (self.max[a] - c).max(c - self.min[a]).max(0.25) };
            let v = ((rr.raw_axes[a] - c) / span).clamp(-1.0, 1.0);
            if inv { -v } else { v }
        };
        let mut best_ax = -1i32;
        let mut best_abs = 0.0f32;
        for i in 0..cnt {
            if !s1 && self.claimed[i] {
                continue;
            }
            let r = if s1 { self.base[i] } else { self.center[i] };
            let d = (rr.raw_axes[i] - r).abs();
            if d > best_abs {
                best_abs = d;
                best_ax = i as i32;
            }
        }
        let pilot_live = match self.stage {
            1 => best_abs > 0.14,
            3 | 5 | 7 | 9 => best_ax >= 0 && best_abs > 0.14,
            _ => true,
        };
        let mut bars = [(0.0f32, -1.0f32, 1.0f32, false); 4];
        for (i, b) in bars.iter_mut().enumerate() {
            let slot = SLOTS[i];
            let act = i as i32 == active_bar;
            let claimed = self.phys_axis[slot];
            if (0..8).contains(&claimed) {
                *b = (norm(claimed, self.phys_inv[slot]), -1.0, 1.0, act);
            } else if act && pilot_live && best_ax >= 0 {
                *b = (norm(best_ax, false), -1.0, 1.0, true);
            } else {
                let fb = FALLBACK[i];
                let (mn, mx) = if s1 { (self.min[fb as usize], self.max[fb as usize]) } else { (-1.0, 1.0) };
                *b = (norm(fb, false), mn, mx, act);
            }
        }
        (bars, pilot_live)
    }

    fn start_full(&mut self, rr: &bridge::RawRadio, now: u64, mode: u8) {
        self.stage = 1;
        self.stage_ms = now;
        self.hold_ms = 0;
        self.hold_axis = -1;
        self.min = rr.raw_axes;
        self.max = rr.raw_axes;
        self.center = [0.0; 8];
        self.base = rr.raw_axes;
        self.saw_move = [false; 8];
        self.claimed = [false; 8];
        self.phys_axis = [-1; 4];
        self.phys_inv = [false; 4];
        self.deadzone = rr.deadzone.clamp(0.0, 0.15);
        self.center_alert = false;
        self.mode_preview = mode.clamp(1, 4);
        self.gimbal_only = false;
        self.set_gimbal = true;
        self.gimbal_axis = -1;
        self.gimbal_inv = false;
        self.gimbal_analog = false;
        self.gimbal_center = 0.0;
        self.gimbal_min = -1.0;
        self.gimbal_max = 1.0;
        self.gimbal_peak_abs = 0.0;
        self.gimbal_auto_ms = 0;
        self.pending_commit = false;
        self.status_hint = Self::default_hint(1).into();
    }

    fn start_gimbal_only(&mut self, rr: &bridge::RawRadio, now: u64, existing_axis: i32, existing_inv: bool, existing_ana: bool) {
        self.phys_axis = [-1; 4];
        self.min = rr.raw_axes;
        self.max = rr.raw_axes;
        self.center = rr.raw_axes;
        self.pending_commit = false;
        self.enter_gimbal_stage(rr, now);
        self.deadzone = rr.deadzone.clamp(0.0, 0.15);
        self.center_alert = false;
        self.gimbal_only = true;
        self.set_gimbal = true;
        self.gimbal_axis = existing_axis;
        self.gimbal_inv = existing_inv;
        self.gimbal_analog = existing_ana;
        self.gimbal_center = if (0..8).contains(&existing_axis) { rr.raw_axes[existing_axis as usize] } else { 0.0 };
        self.gimbal_min = -1.0;
        self.gimbal_max = 1.0;
        self.gimbal_peak_abs = 0.0;
    }

    fn step(&mut self, rr: &bridge::RawRadio, now: u64) -> bool {
        let cnt = rr.axis_count.clamp(0, 8) as usize;
        if cnt == 0 {
            return false;
        }
        let mut changed = false;
        match self.stage {
            1 => {
                for i in 0..cnt {
                    let v = rr.raw_axes[i];
                    if v < self.min[i] {
                        self.min[i] = v;
                    }
                    if v > self.max[i] {
                        self.max[i] = v;
                    }
                    if (v - self.base[i]).abs() > 0.25 {
                        self.saw_move[i] = true;
                    }
                }
                if now.saturating_sub(self.stage_ms) >= 5000 + CAL_SETTLE_MS {
                    for i in 0..8 {
                        self.center[i] = 0.5 * (self.min[i] + self.max[i]);
                    }
                    self.stage = 2;
                    self.stage_ms = now;
                    self.hold_ms = 0;
                    self.center_alert = false;
                    self.status_hint = Self::default_hint(2).into();
                    changed = true;
                }
            }
            2 | 4 | 6 | 8 | 10 => {
                let thresh = (self.deadzone + 0.08).clamp(0.10, 0.25);
                let mut all_ok = true;
                if self.stage == 2 {
                    let mut any_moved = false;
                    for i in 0..cnt {
                        if self.saw_move[i] {
                            any_moved = true;
                            if (rr.raw_axes[i] - self.center[i]).abs() > thresh {
                                all_ok = false;
                            }
                        }
                    }
                    if !any_moved {
                        for i in 0..cnt.min(4) {
                            if (rr.raw_axes[i] - self.center[i]).abs() > thresh {
                                all_ok = false;
                            }
                        }
                    }
                } else {
                    let slot = match self.stage {
                        4 => 0,
                        6 => 1,
                        8 => 2,
                        _ => 3,
                    };
                    let ax = self.phys_axis[slot];
                    if (0..8).contains(&ax) && (rr.raw_axes[ax as usize] - self.center[ax as usize]).abs() > thresh {
                        all_ok = false;
                    }
                }

                if all_ok {
                    if self.hold_ms == 0 {
                        self.hold_ms = now;
                    } else if now.saturating_sub(self.hold_ms) >= 3000 {
                        if self.stage == 2 {
                            for i in 0..cnt {
                                self.center[i] = rr.raw_axes[i];
                            }
                        } else {
                            let slot = match self.stage {
                                4 => 0,
                                6 => 1,
                                8 => 2,
                                _ => 3,
                            };
                            let ax = self.phys_axis[slot];
                            if (0..8).contains(&ax) {
                                self.center[ax as usize] = rr.raw_axes[ax as usize];
                            }
                        }
                        self.stage += 1;
                        self.stage_ms = now;
                        self.hold_ms = 0;
                        self.hold_axis = -1;
                        self.center_alert = false;
                        self.status_hint = Self::default_hint(self.stage).into();
                        changed = true;
                    }
                } else {
                    self.hold_ms = 0;
                    if now.saturating_sub(self.stage_ms) >= 3600 && !self.center_alert {
                        self.center_alert = true;
                        self.status_hint = "Sticks off center? Use current center or add deadzone".into();
                        changed = true;
                    }
                }
            }
            3 | 5 | 7 | 9 => {
                let slot = match self.stage {
                    3 => 0,
                    5 => 1,
                    7 => 2,
                    _ => 3,
                };
                let mut best_ax: i32 = -1;
                let mut best_abs: f32 = 0.0;
                for i in 0..cnt {
                    if self.claimed[i] {
                        continue;
                    }
                    let d = (rr.raw_axes[i] - self.center[i]).abs();
                    if d > best_abs {
                        best_abs = d;
                        best_ax = i as i32;
                    }
                }
                if best_ax >= 0 && best_abs > 0.42 {
                    let ui = best_ax as usize;
                    if rr.raw_axes[ui] < self.min[ui] {
                        self.min[ui] = rr.raw_axes[ui];
                    }
                    if rr.raw_axes[ui] > self.max[ui] {
                        self.max[ui] = rr.raw_axes[ui];
                    }
                    if self.hold_axis != best_ax {
                        self.hold_axis = best_ax;
                        self.hold_ms = now;
                    } else if now.saturating_sub(self.hold_ms) >= 5000 {
                        self.phys_axis[slot] = best_ax;
                        self.phys_inv[slot] = rr.raw_axes[ui] < self.center[ui];
                        if rr.raw_axes[ui] < self.min[ui] {
                            self.min[ui] = rr.raw_axes[ui];
                        }
                        if rr.raw_axes[ui] > self.max[ui] {
                            self.max[ui] = rr.raw_axes[ui];
                        }
                        self.claimed[ui] = true;
                        self.stage += 1;
                        self.stage_ms = now;
                        self.hold_ms = 0;
                        self.hold_axis = -1;
                        self.center_alert = false;
                        self.status_hint = Self::default_hint(self.stage).into();
                        changed = true;
                    }
                } else {
                    self.hold_axis = -1;
                    self.hold_ms = 0;
                }
            }
            12 => {
                // Watch any unclaimed axis for RC3 dial or slider deflection.
                let mut best_ax: i32 = -1;
                let mut best_d: f32 = 0.0;
                for i in 0..cnt {
                    if self.claimed[i] {
                        continue;
                    }
                    let d = (rr.raw_axes[i] - self.base[i]).abs();
                    if d > best_d {
                        best_d = d;
                        best_ax = i as i32;
                    }
                }
                if best_ax >= 0 && best_d > 0.30 {
                    let ui = best_ax as usize;
                    let v = rr.raw_axes[ui];
                    if self.gimbal_axis != best_ax || self.gimbal_auto_ms == 0 {
                        if self.gimbal_axis != best_ax {
                            self.gimbal_center = self.base[ui];
                            self.gimbal_min = v.min(-1.0);
                            self.gimbal_max = v.max(1.0);
                        }
                        self.gimbal_axis = best_ax;
                        self.gimbal_peak_abs = best_d;
                        self.set_gimbal = true;
                        if self.gimbal_auto_ms == 0 {
                            self.gimbal_auto_ms = now.max(1);
                        }
                        self.status_hint = format!("Captured axis {} ({})", best_ax + 1, if self.gimbal_analog { "Slider" } else { "Scroll wheel" });
                        changed = true;
                    } else {
                        if v < self.gimbal_min {
                            self.gimbal_min = v;
                        }
                        if v > self.gimbal_max {
                            self.gimbal_max = v;
                        }
                    }
                }
                // Liftoff-style auto-capture: two seconds after the dial moves, bind it.
                if self.gimbal_auto_ms != 0 && now.saturating_sub(self.gimbal_auto_ms) >= 2000 {
                    self.gimbal_auto_ms = 0;
                    if self.gimbal_only {
                        self.pending_commit = true;
                    } else {
                        self.stage = 13;
                        self.stage_ms = now;
                        self.status_hint = Self::default_hint(13).into();
                    }
                    changed = true;
                }
            }
            _ => {}
        }
        changed
    }

    fn force_use_center(&mut self, rr: &bridge::RawRadio, now: u64) {
        let cnt = rr.axis_count.clamp(0, 8) as usize;
        if self.stage == 2 {
            for i in 0..cnt {
                self.center[i] = rr.raw_axes[i];
            }
        } else if matches!(self.stage, 4 | 6 | 8 | 10) {
            let slot = match self.stage {
                4 => 0,
                6 => 1,
                8 => 2,
                _ => 3,
            };
            let ax = self.phys_axis[slot];
            if (0..8).contains(&ax) {
                self.center[ax as usize] = rr.raw_axes[ax as usize];
            }
        }
        if matches!(self.stage, 2 | 4 | 6 | 8 | 10) {
            self.stage += 1;
            self.stage_ms = now;
            self.hold_ms = 0;
            self.hold_axis = -1;
            self.center_alert = false;
            self.status_hint = Self::default_hint(self.stage).into();
        }
    }

    fn skip_step(&mut self, rr: &bridge::RawRadio, now: u64) {
        match self.stage {
            1 => {
                for i in 0..8 {
                    self.center[i] = rr.raw_axes[i];
                }
                self.stage = 2;
            }
            2 | 4 | 6 | 8 | 10 => {
                self.force_use_center(rr, now);
                return;
            }
            3 | 5 | 7 | 9 => {
                let slot = match self.stage {
                    3 => 0,
                    5 => 1,
                    7 => 2,
                    _ => 3,
                };
                if (0..8).contains(&rr.stick_axes[slot]) && !self.claimed[rr.stick_axes[slot] as usize] {
                    self.phys_axis[slot] = rr.stick_axes[slot];
                } else {
                    self.phys_axis[slot] = [2, 3, 1, 0][slot];
                }
                self.claimed[self.phys_axis[slot] as usize] = true;
                self.stage += 1;
            }
            11 => {
                self.enter_gimbal_stage(rr, now);
                return;
            }
            12 => self.stage = 13,
            _ => {}
        }
        self.stage_ms = now;
        self.hold_ms = 0;
        self.hold_axis = -1;
        self.center_alert = false;
        self.status_hint = Self::default_hint(self.stage).into();
    }

    fn mapped_sticks(&self, fallback: [i32; 4]) -> ([i32; 4], [bool; 4]) {
        // phys_axis: [0=L_Y, 1=L_X, 2=R_Y, 3=R_X] -> return [Roll, Pitch, Throttle, Yaw]
        let (r, p, t, y) = match self.mode_preview {
            1 => (3, 0, 2, 1),
            3 => (1, 2, 0, 3),
            4 => (1, 0, 2, 3),
            _ => (3, 2, 0, 1),
        };
        let pick = |src: usize, def: i32| -> (i32, bool) {
            let ax = self.phys_axis[src];
            if (0..8).contains(&ax) {
                (ax, self.phys_inv[src])
            } else {
                (def, false)
            }
        };
        let (ar, ir) = pick(r, fallback[0]);
        let (ap, ip) = pick(p, fallback[1]);
        let (at, it) = pick(t, fallback[2]);
        let (ay, iy) = pick(y, fallback[3]);
        ([ar, ap, at, ay], [ir, ip, it, iy])
    }

    fn default_hint(stage: u8) -> &'static str {
        match stage {
            1 => "Move both sticks in full circles for 5 seconds",
            2 => "Center all sticks and hold for 3 seconds",
            3 => "Push your left stick all the way UP and hold for 5s",
            4 | 6 | 8 | 10 => "Release the stick back to center and hold for 3s",
            5 => "Push your left stick all the way RIGHT and hold for 5s",
            7 => "Push your right stick all the way UP and hold for 5s",
            9 => "Push your right stick all the way RIGHT and hold for 5s",
            11 => "Pick the stick mode that matches your radio",
            12 => "Turn your gimbal dial to bind it, or skip if you have none",
            13 => "Review the mapping, then save",
            _ => "Start calibration to set up your radio step by step",
        }
    }

    fn title_and_step(&self, raw_cnt: i32) -> (&'static str, u8, u8, u8) {
        // (title, step_dot 0..9, cam_angle 0..5, glow_mask 1=L,2=R,4=Dial)
        match self.stage {
            1 => ("ROTATE ALL STICKS", 1, 5, 3),
            2 => ("CENTER ALL STICKS", 2, 1, 3),
            3 => ("MOVE LEFT STICK UP", 3, 2, 1),
            4 => ("CENTER LEFT STICK", 4, 2, 1),
            5 => ("MOVE LEFT STICK RIGHT", 5, 2, 1),
            6 => ("CENTER LEFT STICK", 6, 2, 1),
            7 => ("MOVE RIGHT STICK UP", 7, 3, 2),
            8 => ("CENTER RIGHT STICK", 8, 3, 2),
            9 => ("MOVE RIGHT STICK RIGHT", 9, 3, 2),
            10 => ("CENTER ALL STICKS", 9, 1, 3),
            11 => ("SELECT STICK MODE", 9, 0, 3),
            12 => ("BIND GIMBAL DIAL", 9, 4, 4),
            13 => ("CALIBRATION FINISHED", 9, 0, 0),
            _ => (
                if raw_cnt > 0 { "CLICK START TO START CALIBRATION" } else { "NO CONTROLLER DETECTED" },
                0,
                0,
                0,
            ),
        }
    }

    fn progress_pct(&self, now: u64) -> i32 {
        match self.stage {
            0 => 0,
            11 => 85,
            _ => self.live_status(now).0,
        }
    }
}

pub struct Menu {
    open: bool,
    about_open: bool,
    lang: usize,
    tab: usize,
    sel: [usize; 6],
    radio_sub: usize,
    radio_sel: [usize; 4],
    scroll_top: usize,
    input_dev: &'static str, // "kb" | "xbox" | "ps"
    auto_cal_prompted: bool,
    toggle_was: bool,
    cancel_was: bool,
    accept_was: bool,
    del_was: bool,
    tab_prev_was: bool,
    tab_next_was: bool,
    sub_prev_was: bool,
    sub_next_was: bool,
    num_was: [bool; 5],
    up: RepeatKey,
    down: RepeatKey,
    left: RepeatKey,
    right: RepeatKey,
    close_guard: u8,
    kb_suppress_pad_until: u64,
    gimbal_ladder: bool,
    stick_overlay: bool,
    crosshair: bool,
    radar_mode: u8,
    player_marker: bool,
    tricks_counter: bool,
    rate_axis: usize,
    stick_mode: u8,
    cal: LiftoffCal,
    aux_wait: Option<AuxListen>,
    sounds: SoundBank,
    pending_action: Option<MenuAction>,
    target_preset: Option<&'static str>,
    target_steps: u8,
    values: Vec<i32>,
    texts: Vec<String>,
}

impl Menu {
    pub const fn new() -> Self {
        Self {
            open: false,
            about_open: false,
            lang: 0,
            tab: 0,
            sel: [0; 6],
            radio_sub: 0,
            radio_sel: [0; 4],
            scroll_top: 0,
            input_dev: "kb",
            auto_cal_prompted: false,
            toggle_was: false,
            cancel_was: false,
            accept_was: false,
            del_was: false,
            tab_prev_was: false,
            tab_next_was: false,
            sub_prev_was: false,
            sub_next_was: false,
            num_was: [false; 5],
            up: RepeatKey::new(),
            down: RepeatKey::new(),
            left: RepeatKey::new(),
            right: RepeatKey::new(),
            close_guard: 0,
            kb_suppress_pad_until: 0,
            gimbal_ladder: true,
            stick_overlay: true,
            crosshair: true,
            radar_mode: 0,
            player_marker: true,
            tricks_counter: true,
            rate_axis: 0,
            stick_mode: 2,
            cal: LiftoffCal::new(),
            aux_wait: None,
            sounds: SoundBank::new(),
            pending_action: None,
            target_preset: None,
            target_steps: 0,
            values: Vec::new(),
            texts: Vec::new(),
        }
    }

    #[inline]
    fn st(&self) -> usize {
        if self.about_open { 5 } else { self.tab.min(4) }
    }

    fn stop_wizard(&mut self, bridge: Option<&Bridge>) {
        if self.cal.active() {
            self.cal.reset();
            if let Some(b) = bridge {
                b.send_host_cmd_args(10, 0, 0, 0, 0, [0.0; 4]);
            }
        }
        self.aux_wait = None;
    }

    fn set_tab(&mut self, new_tab: usize, bridge: Option<&Bridge>) {
        self.about_open = false;
        let nt = new_tab.min(4);
        if self.tab != nt {
            if self.tab == 4 {
                self.stop_wizard(bridge);
            }
            self.tab = nt;
            self.scroll_top = 0;
        }
    }

    fn set_radio_sub(&mut self, new_sub: usize, bridge: Option<&Bridge>) {
        let s = new_sub.min(3);
        if self.radio_sub != s {
            self.radio_sel[self.radio_sub] = self.sel[4];
            if self.radio_sub == 0 {
                self.stop_wizard(bridge);
            } else {
                self.aux_wait = None;
            }
            self.radio_sub = s;
            self.sel[4] = self.radio_sel[s];
            self.scroll_top = 0;
        }
    }

    pub fn values(&self) -> &[i32] {
        &self.values
    }

    #[allow(dead_code)]
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn gimbal_ladder(&self) -> bool {
        self.gimbal_ladder
    }

    pub fn stick_overlay(&self) -> bool {
        self.stick_overlay
    }

    pub fn crosshair(&self) -> bool {
        self.crosshair
    }

    pub fn radar_mode(&self) -> u8 {
        self.radar_mode
    }

    pub fn radar_compass(&self) -> bool {
        matches!(self.radar_mode, 0 | 2)
    }

    pub fn radar_minimap(&self) -> bool {
        matches!(self.radar_mode, 1 | 2)
    }

    pub fn player_marker(&self) -> bool {
        self.player_marker
    }

    pub fn tricks_counter(&self) -> bool {
        self.tricks_counter
    }

    pub fn blocks_controls(&self) -> bool {
        self.open || self.close_guard > 0
    }

    pub fn take_action(&mut self) -> Option<MenuAction> {
        self.pending_action.take()
    }

    pub fn tick(&mut self, game: &Game<'_>, bridge: Option<&Bridge>, focused: bool) -> Option<View> {
        let view = self.tick_inner(game, bridge, focused);
        crate::menu_mouse::set_open(self.open, bridge);
        view
    }

    fn tick_inner(&mut self, game: &Game<'_>, bridge: Option<&Bridge>, focused: bool) -> Option<View> {
        if let Some(b) = bridge {
            if let Some(rows) = b.menu_rows() {
                self.values = rows.values;
                self.texts = rows.texts;
            }
            // Step O_PRESET cleanly when jumping to a named drone preset.
            if let Some(want) = self.target_preset {
                let cur = self.texts.first().map(String::as_str).unwrap_or("");
                if cur == want || self.target_steps >= 24 {
                    self.target_preset = None;
                    self.target_steps = 0;
                } else if b.options_idle() {
                    b.change_option(bridge::OPT_PRESET, 1);
                    self.target_steps += 1;
                }
            }
        }

        if self.close_guard > 0 {
            self.close_guard -= 1;
        }

        if !focused {
            self.reset_edges();
            if self.open {
                self.open = false;
                self.stop_wizard(bridge);
            }
            return None;
        }

        let (f12_h, f12_t) = vk_edge(VK_F12);
        // F12 and '2' (top-row or Numpad) both open and close the Mod Menu.
        let (k2_h, k2_t) = {
            let (a_h, a_t) = vk_edge(VK_1 + 1);
            let (n_h, n_t) = vk_edge(0x62);
            (a_h || n_h, a_t || n_t)
        };
        let toggle_down = f12_h || k2_h;
        let toggled = (toggle_down && !self.toggle_was) || (!toggle_down && !self.toggle_was && (f12_t || k2_t));
        self.toggle_was = toggle_down;

        if toggled {
            self.open = !self.open;
            if self.open {
                self.sounds.play(game, UiSound::Open);
                if !self.auto_cal_prompted {
                    if let Some(b) = bridge {
                        let (rc_src, rc_needs_setup, _, _, _) = b.rc_live();
                        let rc_conn = rc_src != 0;
                        let rr = b.raw_radio();
                        if rc_conn && rc_needs_setup && rr.axis_count > 0 {
                            self.auto_cal_prompted = true;
                            self.about_open = false;
                            self.tab = 4;
                            self.radio_sub = 0;
                            self.sel[4] = 0;
                            b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                            self.cal.start_full(&rr, game.now_ms(), self.stick_mode);
                        }
                    }
                }
            } else {
                self.sounds.play(game, UiSound::Close);
                self.close_guard = 4;
                self.stop_wizard(bridge);
            }
            self.reset_nav_edges();
        }

        if !self.open {
            self.reset_nav_edges();
            return None;
        }

        let now = game.now_ms();
        if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.active() {
            if let Some(b) = bridge {
                let rr = b.raw_radio();
                if self.cal.step(&rr, now) {
                    self.sounds.play(game, UiSound::Step);
                }
                if self.cal.pending_commit {
                    self.cal.pending_commit = false;
                    self.commit_calibration(b, false);
                    self.sounds.play(game, UiSound::Select);
                }
            }
        }
        if let Some(wait) = self.aux_wait.as_ref() {
            if now.saturating_sub(wait.started_ms) >= 6000 || self.about_open || self.tab != 4 || self.radio_sub != 2 {
                self.aux_wait = None;
            } else if let Some(b) = bridge {
                let rr = b.raw_radio();
                let pressed_bits = rr.raw_buttons & !wait.base_btns;
                let mut bound_kind = 0i32;
                let mut bound_idx = -1i32;
                let mut bound_f = [0.0f32; 4];
                let mut bound_flags = 0u32;
                let max_b = rr.button_count.clamp(0, 32) as usize;
                for i in 0..max_b {
                    if ((pressed_bits >> i) & 1) != 0 {
                        bound_kind = 2;
                        bound_idx = i as i32;
                        // Arm / Disarm button defaults to Hold (~0.8 s, like DJI RC3 Start/Stop);
                        // other push buttons default to tap Toggle.
                        bound_flags = if wait.aux_idx == 0 { 4 } else { 2 };
                        bound_f = [1.0, -1.0, 0.0, 0.0];
                        break;
                    }
                }
                if bound_kind == 0 {
                    let max_a = rr.axis_count.clamp(0, 8) as usize;
                    let mut best_d = 0.0f32;
                    for i in 0..max_a {
                        let d = (rr.raw_axes[i] - wait.base_axes[i]).abs();
                        if d > 0.45 && d > best_d {
                            best_d = d;
                            bound_kind = 1;
                            bound_idx = i as i32;
                            bound_flags = 0; // switch hold by default
                            bound_f = [rr.raw_axes[i], wait.base_axes[i], 0.0, 0.0];
                        }
                    }
                }
                if bound_kind != 0 {
                    let aux_idx = wait.aux_idx;
                    self.aux_wait = None;
                    if aux_idx == 6 {
                        b.bind_rth(bound_kind, bound_idx, bound_flags);
                    } else {
                        b.send_host_cmd_args(12, aux_idx as i32, bound_kind, bound_idx, bound_flags, bound_f);
                    }
                    self.sounds.play(game, UiSound::Select);
                }
            }
        }
        let pad_allowed = now >= self.kb_suppress_pad_until;
        let pad_btns = if pad_allowed { crate::pad_block::buttons() } else { 0 };

        let (bk_h, bk_t) = vk_edge(VK_BACK);
        let kb_cancel = bk_h;
        if kb_cancel || bk_t {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_cancel = !kb_cancel
            && pad_allowed
            && ((pad_btns & crate::pad_block::BTN_B) != 0 || controls::pressed(game, FRONTEND_CANCEL));
        let cancel_down = kb_cancel || pad_cancel;
        let canceled = (cancel_down && !self.cancel_was) || (!cancel_down && !self.cancel_was && bk_t);
        self.cancel_was = cancel_down;
        if pad_cancel {
            self.input_dev = crate::pad_block::pad_family();
        } else if kb_cancel || bk_t {
            self.input_dev = "kb";
        }
        if canceled {
            if self.about_open {
                self.about_open = false;
                self.sounds.play(game, UiSound::Tab);
            } else {
                self.sounds.play(game, UiSound::Close);
                self.open = false;
                self.close_guard = 4;
                self.stop_wizard(bridge);
                return None;
            }
        }

        // Direct 1, 3, 4, 5 tab selection ('2' is reserved as Mod Menu toggle).
        for i in 0..5 {
            if i == 1 {
                continue;
            }
            let (down, tap) = vk_edge(VK_1 + i as i32);
            if (down && !self.num_was[i]) || (!down && !self.num_was[i] && tap) {
                self.kb_suppress_pad_until = now + 250;
                if self.about_open || self.tab != i {
                    self.sounds.play(game, UiSound::Tab);
                }
                self.set_tab(i, bridge);
                self.input_dev = "kb";
            }
            self.num_was[i] = down;
        }

        // Q/E, PageUp/PageDown, Tab/Shift+Tab, LB/RB tab stepping.
        let (shift_h, _) = vk_edge(VK_SHIFT);
        let (tab_h, tab_t) = vk_edge(VK_TAB);
        let (q_h, q_t) = vk_edge(VK_Q);
        let (pu_h, pu_t) = vk_edge(VK_PRIOR);
        let kb_prev = q_h || pu_h || (shift_h && tab_h);
        let prev_tap = q_t || pu_t || (shift_h && tab_t);
        if kb_prev || prev_tap {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_prev = !kb_prev
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_LB) != 0
                || controls::pressed(game, FRONTEND_LB)
                || controls::pressed(game, SCRIPT_LB));
        let prev_down = kb_prev || pad_prev;
        if (prev_down && !self.tab_prev_was) || (!prev_down && !self.tab_prev_was && prev_tap) {
            let next_t = if self.about_open { self.tab } else { (self.tab + 4) % 5 };
            self.set_tab(next_t, bridge);
            self.input_dev = if pad_prev { crate::pad_block::pad_family() } else { "kb" };
            self.sounds.play(game, UiSound::Tab);
        }
        self.tab_prev_was = prev_down;

        let (e_h, e_t) = vk_edge(VK_E);
        let (pd_h, pd_t) = vk_edge(VK_NEXT);
        let kb_next = e_h || pd_h || (!shift_h && tab_h);
        let next_tap = e_t || pd_t || (!shift_h && tab_t);
        if kb_next || next_tap {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_next = !kb_next
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_RB) != 0
                || controls::pressed(game, FRONTEND_RB)
                || controls::pressed(game, SCRIPT_RB));
        let next_down = kb_next || pad_next;
        if (next_down && !self.tab_next_was) || (!next_down && !self.tab_next_was && next_tap) {
            let next_t = if self.about_open { self.tab } else { (self.tab + 1) % 5 };
            self.set_tab(next_t, bridge);
            self.input_dev = if pad_next { crate::pad_block::pad_family() } else { "kb" };
            self.sounds.play(game, UiSound::Tab);
        }
        self.tab_next_was = next_down;

        // '[' and ']' switch Radio submenus on Tab 4 (hidden in dedicated Calibration Mode).
        let rad_sub_locked = self.about_open || self.cal.active();
        let (sp_h, sp_t) = vk_edge(VK_OEM_4);
        let sp_down = sp_h;
        if !rad_sub_locked && self.tab == 4 && ((sp_down && !self.sub_prev_was) || (!sp_down && !self.sub_prev_was && sp_t)) {
            self.kb_suppress_pad_until = now + 250;
            self.set_radio_sub((self.radio_sub + 3) % 4, bridge);
            self.input_dev = "kb";
            self.sounds.play(game, UiSound::Tab);
        }
        self.sub_prev_was = sp_down;

        let (sn_h, sn_t) = vk_edge(VK_OEM_6);
        let sn_down = sn_h;
        if !rad_sub_locked && self.tab == 4 && ((sn_down && !self.sub_next_was) || (!sn_down && !self.sub_next_was && sn_t)) {
            self.kb_suppress_pad_until = now + 250;
            self.set_radio_sub((self.radio_sub + 1) % 4, bridge);
            self.input_dev = "kb";
            self.sounds.play(game, UiSound::Tab);
        }
        self.sub_next_was = sn_down;

        // Build current tab rows before applying navigation deltas so bounds are exact.
        let rows = self.build_rows(bridge);
        if !rows.is_empty() && self.sel[self.st()] >= rows.len() {
            self.sel[self.st()] = rows.len() - 1;
        }

        let (up_h, up_t) = vk_edge(VK_UP);
        let (w_h, w_t) = vk_edge(VK_W);
        let kb_up = up_h || w_h || up_t || w_t;
        if kb_up {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_up = !kb_up
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_UP) != 0
                || controls::pressed(game, FRONTEND_UP));
        if self.up.poll(kb_up || pad_up, now) {
            if pad_up {
                self.input_dev = crate::pad_block::pad_family();
            } else {
                self.input_dev = "kb";
            }
            if !rows.is_empty() {
                self.sel[self.st()] = if self.sel[self.st()] == 0 {
                    rows.len() - 1
                } else {
                    self.sel[self.st()] - 1
                };
                self.sounds.play(game, UiSound::Nav);
            }
        }

        let (dn_h, dn_t) = vk_edge(VK_DOWN);
        let (s_h, s_t) = vk_edge(VK_S);
        let kb_down = dn_h || s_h || dn_t || s_t;
        if kb_down {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_down = !kb_down
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_DOWN) != 0
                || controls::pressed(game, FRONTEND_DOWN));
        if self.down.poll(kb_down || pad_down, now) {
            if pad_down {
                self.input_dev = crate::pad_block::pad_family();
            } else {
                self.input_dev = "kb";
            }
            if !rows.is_empty() {
                self.sel[self.st()] = (self.sel[self.st()] + 1) % rows.len();
                self.sounds.play(game, UiSound::Nav);
            }
        }

        let (lt_h, lt_t) = vk_edge(VK_LEFT);
        let (a_h, a_t) = vk_edge(VK_A);
        let kb_left = lt_h || a_h || lt_t || a_t;
        if kb_left {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_left = !kb_left
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_LEFT) != 0
                || controls::pressed(game, FRONTEND_LEFT));
        if self.left.poll(kb_left || pad_left, now) {
            self.input_dev = if pad_left { crate::pad_block::pad_family() } else { "kb" };
            if let Some(r) = rows.get(self.sel[self.st()]) {
                self.apply_delta(bridge, r.target, -1);
                self.sounds.play(game, UiSound::Step);
            }
        }

        let (rt_h, rt_t) = vk_edge(VK_RIGHT);
        let (d_h, d_t) = vk_edge(VK_D);
        let kb_right = rt_h || d_h || rt_t || d_t;
        if kb_right {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_right = !kb_right
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_RIGHT) != 0
                || controls::pressed(game, FRONTEND_RIGHT));
        if self.right.poll(kb_right || pad_right, now) {
            self.input_dev = if pad_right { crate::pad_block::pad_family() } else { "kb" };
            if let Some(r) = rows.get(self.sel[self.st()]) {
                self.apply_delta(bridge, r.target, 1);
                self.sounds.play(game, UiSound::Step);
            }
        }

        let (ret_h, ret_t) = vk_edge(VK_RETURN);
        let (spc_h, spc_t) = vk_edge(VK_SPACE);
        let kb_accept = ret_h || spc_h;
        if kb_accept || ret_t || spc_t {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_accept = !kb_accept
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_A) != 0 || controls::pressed(game, FRONTEND_ACCEPT));
        let accept_down = kb_accept || pad_accept;
        let accepted = (accept_down && !self.accept_was) || (!accept_down && !self.accept_was && (ret_t || spc_t));
        self.accept_was = accept_down;
        if accepted {
            self.input_dev = if pad_accept { crate::pad_block::pad_family() } else { "kb" };
            if let Some(r) = rows.get(self.sel[self.st()]) {
                self.activate(bridge, r.target, now);
                self.sounds.play(game, UiSound::Select);
            }
            if !self.open {
                return None;
            }
        }

        let (del_h, del_t) = vk_edge(VK_DELETE);
        let del_fire = (del_h && !self.del_was) || (!del_h && !self.del_was && del_t);
        self.del_was = del_h;
        if del_fire && !self.about_open && self.tab == 4 && self.radio_sub == 2 {
            if let Some(r) = rows.get(self.sel[self.st()]) {
                match r.target {
                    RowTarget::AuxBind(idx) => {
                        self.aux_wait = None;
                        if let Some(b) = bridge {
                            b.send_host_cmd_args(12, idx as i32, 0, -1, 0, [0.0; 4]);
                            self.sounds.play(game, UiSound::Step);
                        }
                    }
                    RowTarget::RthBind => {
                        self.aux_wait = None;
                        if let Some(b) = bridge {
                            b.bind_rth(0, -1, 0);
                            self.sounds.play(game, UiSound::Step);
                        }
                    }
                    _ => {}
                }
            }
        }

        // Real OS cursor hover & click support matching MenuPanel.hx's exact layout in 1920x1080 space.
        if let Some(m) = crate::menu_mouse::poll(self.open, bridge) {
            if m.clicked && (1552.0..=1680.0).contains(&m.sx) && (148.0..=192.0).contains(&m.sy) {
                self.about_open = !self.about_open;
                if self.about_open {
                    self.stop_wizard(bridge);
                }
                self.sounds.play(game, UiSound::Tab);
                self.input_dev = "kb";
            }
            const TAB_WIDTHS: [f32; 5] = [124.0, 154.0, 124.0, 174.0, 154.0];
            if m.clicked && (226.0..=302.0).contains(&m.sy) {
                let mut tx = 252.0f32;
                for (i, &tw) in TAB_WIDTHS.iter().enumerate() {
                    if m.sx >= tx && m.sx <= tx + tw {
                        if self.about_open || self.tab != i {
                            self.set_tab(i, bridge);
                            self.sounds.play(game, UiSound::Tab);
                        }
                        self.input_dev = "kb";
                        break;
                    }
                    tx += tw;
                }
            }
            if !self.about_open && self.tab == 4 && !self.cal.active() && m.clicked && (336.0..=374.0).contains(&m.sy) {
                for i in 0..4 {
                    let px = 292.0 + (i as f32) * 147.0;
                    if m.sx >= px && m.sx <= px + 139.0 {
                        if self.radio_sub != i {
                            self.set_radio_sub(i, bridge);
                            self.sounds.play(game, UiSound::Tab);
                        }
                        self.input_dev = "kb";
                        break;
                    }
                }
            }
            let cal_card_mode = !self.about_open
                && self.tab == 4
                && self.radio_sub == 0
                && (matches!(self.cal.stage, 1..=10 | 12));
            let cal_mode_pick = !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11;
            let cal_summary = !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 13;
            let is_rad_idle = !self.about_open && self.tab == 4 && !self.cal.active();

            if cal_card_mode && m.clicked && (292.0..=872.0).contains(&m.sx) {
                // Horizontal calibration footer utility buttons at py + 462..506 (764..808)
                let util_start = if self.cal.stage == 12 && self.cal.center_alert == false { 0usize } else { 0usize };
                let _ = util_start;
                if (764.0..=808.0).contains(&m.sy) {
                    let action_idxs: Vec<usize> = rows
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| matches!(r.target, RowTarget::CalBack | RowTarget::CalSkipStep | RowTarget::CalCancel | RowTarget::CalDialSkip | RowTarget::CalDialConfirm))
                        .map(|(idx, _)| idx)
                        .collect();
                    let n = action_idxs.len();
                    if n > 0 {
                        let gap = 10.0f32;
                        let bw = if self.cal.stage == 12 { 138.0 } else { 114.0 };
                        for (k, &row_idx) in action_idxs.iter().enumerate() {
                            let bx = 292.0 + (k as f32) * (bw + gap);
                            if m.sx >= bx && m.sx <= bx + bw {
                                self.sel[self.st()] = row_idx;
                                self.activate(bridge, rows[row_idx].target, now);
                                self.sounds.play(game, UiSound::Select);
                                break;
                            }
                        }
                    }
                } else if self.cal.stage == 12 && (548.0..=590.0).contains(&m.sy) {
                    // Stage 12 Dial hardware Scroll/Slider toggle inside the snug card
                    self.apply_delta(bridge, RowTarget::CalDialToggleMode, 1);
                    self.sounds.play(game, UiSound::Step);
                } else if matches!(self.cal.stage, 2 | 4 | 6 | 8 | 10) && self.cal.center_alert && (660.0..=702.0).contains(&m.sy) {
                    // Alert buttons inside card
                    let target = if m.sx < 582.0 { RowTarget::CalUseCenter } else { RowTarget::CalIncDeadzone };
                    self.activate(bridge, target, now);
                    self.sounds.play(game, UiSound::Select);
                }
            } else {
                let (top, rh, gap, max_vis) = if cal_summary {
                    (552.0f32, 50.0f32, 8.0f32, 4usize)
                } else if cal_mode_pick {
                    (378.0f32, 54.0f32, 8.0f32, 6usize)
                } else if is_rad_idle {
                    (388.0f32, 50.0f32, 6.0f32, 8usize)
                } else if rows.len() > 7 {
                    (346.0f32, 52.0f32, 6.0f32, 8usize)
                } else {
                    (346.0f32, 60.0f32, 8.0f32, 7usize)
                };
                let cur_sel = self.sel[self.st()].min(rows.len().saturating_sub(1));
                if cur_sel < self.scroll_top {
                    self.scroll_top = cur_sel;
                }
                if cur_sel >= self.scroll_top + max_vis {
                    self.scroll_top = cur_sel - max_vis + 1;
                }
                if rows.len() <= max_vis {
                    self.scroll_top = 0;
                } else if self.scroll_top + max_vis > rows.len() {
                    self.scroll_top = rows.len() - max_vis;
                }
                if (292.0..=872.0).contains(&m.sx) && !rows.is_empty() {
                    let end = rows.len().min(self.scroll_top + max_vis);
                    for idx in self.scroll_top..end {
                        let slot = idx - self.scroll_top;
                        let ry = top + (slot as f32) * (rh + gap);
                        if m.sy >= ry && m.sy <= ry + rh {
                            if (m.moved || m.clicked) && self.sel[self.st()] != idx {
                                self.sel[self.st()] = idx;
                                self.sounds.play(game, UiSound::Nav);
                            }
                            if m.clicked {
                                self.input_dev = "kb";
                                let r = &rows[idx];
                                match r.kind {
                                    RowKind::Action | RowKind::Toggle | RowKind::Check => {
                                        self.activate(bridge, r.target, now);
                                        self.sounds.play(game, UiSound::Select);
                                        if !self.open {
                                            return None;
                                        }
                                    }
                                    RowKind::Segment => {
                                        let delta = if m.sx < 720.0 { -1 } else { 1 };
                                        self.apply_delta(bridge, r.target, delta);
                                        self.sounds.play(game, UiSound::Step);
                                    }
                                    RowKind::Slider | RowKind::Value => {
                                        let delta = if m.sx < 690.0 { -1 } else { 1 };
                                        self.apply_delta(bridge, r.target, delta);
                                        self.sounds.play(game, UiSound::Step);
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }

        // Refresh rows & telemetry header after any option/action update.
        let rows = self.build_rows(bridge);
        if !rows.is_empty() && self.sel[self.st()] >= rows.len() {
            self.sel[self.st()] = rows.len() - 1;
        }
        let cur_sel = if rows.is_empty() {
            -1
        } else {
            self.sel[self.st()].min(rows.len() - 1) as i32
        };
        let caption = if cur_sel >= 0 {
            rows[cur_sel as usize].caption
        } else {
            ""
        };
        let payload = self.encode_payload(game, bridge, &rows);
        Some(View {
            rows: payload,
            selected: cur_sel,
            footer: caption.to_string(),
        })
    }

    fn reset_edges(&mut self) {
        self.toggle_was = false;
        self.reset_nav_edges();
    }

    fn reset_nav_edges(&mut self) {
        self.cancel_was = false;
        self.accept_was = false;
        self.del_was = false;
        self.tab_prev_was = false;
        self.tab_next_was = false;
        self.sub_prev_was = false;
        self.sub_next_was = false;
        self.num_was = [false; 5];
        self.up.reset();
        self.down.reset();
        self.left.reset();
        self.right.reset();
    }

    fn val(&self, idx: usize) -> i32 {
        self.values.get(idx).copied().unwrap_or(0)
    }

    fn txt(&self, idx: usize, fallback: &str) -> String {
        self.texts
            .get(idx)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    fn commit_calibration(&mut self, b: &Bridge, go_rates: bool) {
        let rr = b.raw_radio();
        let (g_ax0, g_inv0, g_ana0, _, _) = b.gimbal_info();
        if self.cal.gimbal_only {
            let mut axes = rr.stick_axes;
            for a in axes.iter_mut() {
                if !(0..8).contains(a) {
                    *a = -1;
                }
            }
            let min = [-1.0; 4];
            let center = [0.0; 4];
            let max = [1.0; 4];
            let mut mask = 0u32;
            if self.cal.gimbal_inv {
                mask |= 1u32 << 4;
            }
            if self.cal.gimbal_analog {
                mask |= 1u32 << 5;
            }
            if self.cal.set_gimbal {
                mask |= 1u32 << 6;
            }
            b.send_calibration(
                axes,
                mask,
                min,
                center,
                max,
                rr.deadzone,
                self.cal.gimbal_axis,
                self.cal.gimbal_center,
                self.cal.gimbal_min,
                self.cal.gimbal_max,
            );
        } else {
            self.stick_mode = self.cal.mode_preview.clamp(1, 4);
            let (axes, inv) = self.cal.mapped_sticks(rr.stick_axes);
            let mut cal_min = [-1.0f32; 4];
            let mut cal_center = [0.0f32; 4];
            let mut cal_max = [1.0f32; 4];
            let mut mask = 0u32;
            for k in 0..4 {
                if inv[k] {
                    mask |= 1u32 << k;
                }
                if (0..8).contains(&axes[k]) {
                    let ui = axes[k] as usize;
                    cal_min[k] = self.cal.min[ui];
                    cal_center[k] = self.cal.center[ui];
                    cal_max[k] = self.cal.max[ui];
                }
            }
            if self.cal.gimbal_inv {
                mask |= 1u32 << 4;
            }
            if self.cal.gimbal_analog {
                mask |= 1u32 << 5;
            }
            if self.cal.set_gimbal {
                mask |= 1u32 << 6;
            }
            let g_ax = if self.cal.set_gimbal { self.cal.gimbal_axis } else { g_ax0 };
            if !self.cal.set_gimbal {
                if g_inv0 {
                    mask |= 1u32 << 4;
                }
                if g_ana0 {
                    mask |= 1u32 << 5;
                }
            }
            b.send_calibration(
                axes,
                mask,
                cal_min,
                cal_center,
                cal_max,
                self.cal.deadzone,
                g_ax,
                self.cal.gimbal_center,
                self.cal.gimbal_min,
                self.cal.gimbal_max,
            );
        }
        self.cal.reset();
        b.send_host_cmd_args(10, 0, 0, 0, 0, [0.0; 4]);
        if go_rates {
            self.set_radio_sub(1, Some(b));
        }
    }

    fn apply_delta(&mut self, bridge: Option<&Bridge>, target: RowTarget, delta: i32) {
        let Some(b) = bridge else { return };
        match target {
            RowTarget::LangStep => {
                self.lang = (self.lang as i32 + delta).rem_euclid(7) as usize;
            }
            RowTarget::FlightMode => {
                self.set_tab(4, bridge);
                self.set_radio_sub(2, bridge);
            }
            RowTarget::HostCmd(cmd) => {
                b.send_host_cmd(cmd);
            }
            RowTarget::Option(idx) | RowTarget::OptionInv(idx) => {
                b.change_option(idx, delta);
            }
            RowTarget::PresetStep | RowTarget::PresetPick(_) => {
                self.target_preset = None;
                b.change_option(bridge::OPT_PRESET, delta);
            }
            RowTarget::GimbalLadder => {
                self.gimbal_ladder = !self.gimbal_ladder;
            }
            RowTarget::StickOverlay => {
                self.stick_overlay = !self.stick_overlay;
            }
            RowTarget::Crosshair => {
                self.crosshair = !self.crosshair;
            }
            RowTarget::DirectionRadar => {
                self.radar_mode = ((self.radar_mode as i32 + delta).rem_euclid(4)) as u8;
            }
            RowTarget::PlayerMarker => {
                self.player_marker = !self.player_marker;
            }
            RowTarget::TricksCounter => {
                self.tricks_counter = !self.tricks_counter;
            }
            RowTarget::StickModeSelect => {
                let m = ((self.stick_mode as i32 - 1 + delta).rem_euclid(4) + 1) as u8;
                self.stick_mode = m;
                if self.cal.stage == 11 {
                    self.cal.mode_preview = m;
                }
            }
            RowTarget::CalDialToggleMode => {
                self.cal.gimbal_analog = !self.cal.gimbal_analog;
            }
            RowTarget::DeadzoneStep => {
                let dz = (b.raw_radio().deadzone + (delta as f32) * 0.01).clamp(0.0, 0.15);
                b.send_host_cmd_args(13, 0, 0, 0, 0, [dz, 0.0, 0.0, 0.0]);
            }
            RowTarget::RatePreset => {
                let cur = self.val(bridge::OPT_RATES).clamp(1, 5);
                let next = ((cur - 1 + delta).rem_euclid(5)) + 1;
                b.send_host_cmd_args(17, next, 0, 0, 0, [0.0; 4]);
            }
            RowTarget::RateType => {
                let cur = b.live_rates().rates_type.clamp(0, 4);
                let next = (cur + delta).rem_euclid(5);
                b.send_host_cmd_args(11, 0, 0, next, 0, [0.0; 4]);
            }
            RowTarget::RateAxis => {
                self.rate_axis = (self.rate_axis as i32 + delta).rem_euclid(3) as usize;
            }
            RowTarget::RateParam(pid) => {
                let lr = b.live_rates();
                if lr.valid {
                    let ax = self.rate_axis.min(2);
                    let cur = match pid {
                        1 => lr.rc_rate[ax],
                        2 => lr.srate[ax],
                        3 => lr.expo[ax],
                        4 => lr.thr_mid,
                        _ => lr.thr_expo,
                    };
                    let step = match pid {
                        1 if lr.rates_type == 3 || lr.rates_type == 1 => 1,
                        1 => 5,
                        2 if lr.rates_type == 3 => 2,
                        2 | 3 | 4 | 5 => 5,
                        _ => 1,
                    };
                    let max_v = match pid {
                        1 | 2 => 255,
                        _ => 100,
                    };
                    let min_v = if pid == 1 { 1 } else { 0 };
                    let next = (cur + delta * step).clamp(min_v, max_v);
                    b.send_host_cmd_args(11, pid as i32, ax as i32, next, 0, [0.0; 4]);
                }
            }
            RowTarget::AuxBind(idx) => {
                let rr = b.raw_radio();
                if idx < 6 && rr.aux_kind[idx] != 0 {
                    // Cycle trigger mode: Switch (0) -> Toggle (2) -> Hold 0.8s (4) -> Switch (0)
                    let cur_mode = if (rr.aux_flags[idx] & 4) != 0 {
                        2i32
                    } else if (rr.aux_flags[idx] & 2) != 0 {
                        1i32
                    } else {
                        0i32
                    };
                    let next_mode = (cur_mode + delta).rem_euclid(3);
                    let mode_bits = match next_mode {
                        1 => 2u32,
                        2 => 4u32,
                        _ => 0u32,
                    };
                    let next_flags = (rr.aux_flags[idx] & 1u32) | mode_bits;
                    b.send_host_cmd_args(
                        12,
                        idx as i32,
                        rr.aux_kind[idx],
                        rr.aux_index[idx],
                        next_flags,
                        [1.0, -1.0, 0.0, 0.0],
                    );
                }
            }
            _ => {}
        }
    }

    fn activate(&mut self, bridge: Option<&Bridge>, target: RowTarget, now: u64) {
        match target {
            RowTarget::LangStep => {
                self.apply_delta(bridge, RowTarget::LangStep, 1);
            }
            RowTarget::AboutNoop => {}
            RowTarget::AboutBack => {
                self.about_open = false;
            }
            RowTarget::GimbalLadder => {
                self.gimbal_ladder = !self.gimbal_ladder;
            }
            RowTarget::StickOverlay => {
                self.stick_overlay = !self.stick_overlay;
            }
            RowTarget::Crosshair => {
                self.crosshair = !self.crosshair;
            }
            RowTarget::DirectionRadar => {
                self.radar_mode = (self.radar_mode + 1) % 4;
            }
            RowTarget::PlayerMarker => {
                self.player_marker = !self.player_marker;
            }
            RowTarget::TricksCounter => {
                self.tricks_counter = !self.tricks_counter;
            }
            RowTarget::StartFlight => {
                self.open = false;
                self.close_guard = 4;
                self.stop_wizard(bridge);
                self.pending_action = Some(MenuAction::StartFlight);
            }
            RowTarget::OpenF4 => {
                self.open = false;
                self.close_guard = 4;
                self.stop_wizard(bridge);
                self.pending_action = Some(MenuAction::OpenF4);
            }
            RowTarget::OpenGimbalSetup => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    if rr.axis_count <= 0 {
                        self.cal.status_hint = "Plug in a USB controller or RC3 first".into();
                        return;
                    }
                    let (g_ax, g_inv, g_ana, _, _) = b.gimbal_info();
                    self.stop_wizard(bridge);
                    self.set_tab(4, bridge);
                    self.set_radio_sub(0, bridge);
                    b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                    self.cal.start_gimbal_only(&rr, now, g_ax, g_inv, g_ana);
                    self.sel[4] = 0;
                }
            }
            RowTarget::HostCmd(cmd) => {
                if let Some(b) = bridge {
                    b.send_host_cmd(cmd);
                }
            }
            RowTarget::Option(idx) | RowTarget::OptionInv(idx) => {
                if let Some(b) = bridge {
                    b.change_option(idx, 1);
                }
            }
            RowTarget::PresetStep => {
                self.target_preset = None;
                if let Some(b) = bridge {
                    b.change_option(bridge::OPT_PRESET, 1);
                }
            }
            RowTarget::PresetPick(didx) => {
                self.target_preset = Some(DRONES[didx].name);
                self.target_steps = 0;
            }
            RowTarget::FlightMode => {
                self.set_tab(4, bridge);
                self.set_radio_sub(2, bridge);
            }
            RowTarget::CalStart => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    if rr.axis_count <= 0 {
                        self.cal.status_hint = "Plug in a USB controller or RC3 first".into();
                        return;
                    }
                    b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                    self.cal.start_full(&rr, now, self.stick_mode);
                    self.sel[4] = 0;
                }
            }
            RowTarget::CalBack => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    self.cal.go_back(&rr, now);
                    if !self.cal.active() {
                        b.send_host_cmd_args(10, 0, 0, 0, 0, [0.0; 4]);
                    }
                    self.sel[4] = 0;
                }
            }
            RowTarget::CalUseCenter => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    self.cal.force_use_center(&rr, now);
                }
            }
            RowTarget::CalIncDeadzone => {
                self.cal.deadzone = (self.cal.deadzone + 0.02).min(0.15);
                self.cal.center_alert = false;
                self.cal.stage_ms = now;
                self.cal.hold_ms = 0;
                self.cal.status_hint = format!("Deadzone increased to {}%", (self.cal.deadzone * 100.0 + 0.5) as i32);
            }
            RowTarget::CalSkipStep => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    self.cal.skip_step(&rr, now);
                }
            }
            RowTarget::CalCancel => {
                self.stop_wizard(bridge);
                self.sel[4] = 0;
            }
            RowTarget::CalModePick(m) => {
                self.stick_mode = m.clamp(1, 4);
                self.cal.mode_preview = self.stick_mode;
                let rr = bridge.map(|b| b.raw_radio()).unwrap_or_default();
                self.cal.enter_gimbal_stage(&rr, now);
                self.sel[4] = 0;
            }
            RowTarget::CalModeConfirm => {
                self.stick_mode = self.cal.mode_preview.clamp(1, 4);
                let rr = bridge.map(|b| b.raw_radio()).unwrap_or_default();
                self.cal.enter_gimbal_stage(&rr, now);
                self.sel[4] = 0;
            }
            RowTarget::CalDialConfirm => {
                self.cal.set_gimbal = true;
                self.cal.stage = 13;
                self.cal.stage_ms = now;
                self.cal.status_hint = LiftoffCal::default_hint(13).into();
                self.sel[4] = 0;
            }
            RowTarget::CalDialSkip => {
                self.cal.set_gimbal = true;
                self.cal.gimbal_axis = -1;
                if self.cal.gimbal_only {
                    if let Some(b) = bridge {
                        self.commit_calibration(b, false);
                    }
                } else {
                    self.cal.stage = 13;
                    self.cal.stage_ms = now;
                    self.cal.status_hint = LiftoffCal::default_hint(13).into();
                }
                self.sel[4] = 0;
            }
            RowTarget::CalDialKeep => {
                self.cal.set_gimbal = false;
                if self.cal.gimbal_only {
                    self.stop_wizard(bridge);
                } else {
                    self.cal.stage = 13;
                    self.cal.stage_ms = now;
                    self.cal.status_hint = LiftoffCal::default_hint(13).into();
                }
                self.sel[4] = 0;
            }
            RowTarget::CalDialToggleMode => {
                self.cal.gimbal_analog = !self.cal.gimbal_analog;
            }
            RowTarget::CalSave(go_rates) => {
                if let Some(b) = bridge {
                    self.commit_calibration(b, go_rates);
                }
                self.sel[4] = 0;
            }
            RowTarget::CalRestart => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                    self.cal.start_full(&rr, now, self.stick_mode);
                }
                self.sel[4] = 0;
            }
            RowTarget::RatePreset | RowTarget::RateType | RowTarget::RateAxis | RowTarget::RateParam(_) | RowTarget::StickModeSelect | RowTarget::DeadzoneStep => {
                self.apply_delta(bridge, target, 1);
            }
            RowTarget::AuxBind(idx) => {
                if let Some(b) = bridge {
                    if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == idx) {
                        self.aux_wait = None;
                        b.send_host_cmd_args(12, idx as i32, 0, -1, 0, [0.0; 4]);
                    } else {
                        let rr = b.raw_radio();
                        self.aux_wait = Some(AuxListen {
                            aux_idx: idx,
                            base_axes: rr.raw_axes,
                            base_btns: rr.raw_buttons,
                            started_ms: now,
                        });
                    }
                }
            }
            RowTarget::RthBind => {
                if let Some(b) = bridge {
                    if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 6) {
                        self.aux_wait = None;
                        b.bind_rth(0, -1, 0);
                    } else {
                        let rr = b.raw_radio();
                        self.aux_wait = Some(AuxListen {
                            aux_idx: 6,
                            base_axes: rr.raw_axes,
                            base_btns: rr.raw_buttons,
                            started_ms: now,
                        });
                    }
                }
            }
            RowTarget::RadioStatusInfo => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    if rr.axis_count <= 0 {
                        self.cal.status_hint = "Plug in a USB controller or RC3 first".into();
                        return;
                    }
                    b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                    self.cal.start_full(&rr, now, self.stick_mode);
                    self.sel[4] = 0;
                }
            }
        }
    }

    fn build_rows(&self, bridge: Option<&Bridge>) -> Vec<RowDef> {
        let state = bridge.map_or(bridge::STATE_READY, |b| b.state());
        let flying_or_parked = state == bridge::STATE_FLYING || state == bridge::STATE_PARKED;
        let wind_on = bridge.is_some_and(|b| b.wind_enabled());
        let drain_on = bridge.is_some_and(|b| b.battery_drain());
        let flags = bridge.map_or(0, |b| b.flags());
        let rc_conn = bridge.is_some_and(|b| b.rc_live().0 != 0);
        let rc_needs_setup = bridge.is_some_and(|b| b.rc_live().1);
        let (g_ax, g_inv, g_ana, g_step, g_live) = bridge.map_or((-1, false, false, 5.0, 25.0), |b| b.gimbal_info());

        if self.about_open {
            const LANG_NAMES: [&str; 7] = ["English", "Espanol", "Portugues (BR)", "Francais", "Deutsch", "Chinese (ZH)", "Japanese (JA)"];
            return alloc::vec![
                RowDef {
                    kind: RowKind::Value,
                    label: "Language",
                    val: LANG_NAMES[self.lang.min(6)].into(),
                    caption: "Switch menu language across 7 supported locales",
                    target: RowTarget::LangStep,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Version",
                    val: "v0.1".into(),
                    caption: "Current LeonidaFPV mod build version for GTA VI on Vodka",
                    target: RowTarget::AboutNoop,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Creator",
                    val: "DeraFPV".into(),
                    caption: "Created by DeraFPV — physics, Scaleform HUD & RC3 tools",
                    target: RowTarget::AboutNoop,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Support on Ko-fi",
                    val: "ko-fi.com/derafpv".into(),
                    caption: "Support ongoing mod updates and new airframe models",
                    target: RowTarget::AboutNoop,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Support on Patreon",
                    val: "patreon.com/derafpv".into(),
                    caption: "Back development and early test builds on Patreon",
                    target: RowTarget::AboutNoop,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Back to settings",
                    val: "Return".into(),
                    caption: "Return to your active settings tab",
                    target: RowTarget::AboutBack,
                },
            ];
        }

        match self.tab {
            0 => {
                let is_angle = (flags & bridge::FLAG_MODE_ANGLE) != 0;
                alloc::vec![
                    RowDef {
                        kind: RowKind::Action,
                        label: if state == bridge::STATE_FLYING {
                            "Resume flight"
                        } else if state == bridge::STATE_PARKED {
                            "Fly from where it rests"
                        } else {
                            "Start flying"
                        },
                        val: if flying_or_parked { "Resume" } else { "Launch" }.into(),
                        caption: if state == bridge::STATE_FLYING {
                            "Close this menu and keep flying"
                        } else {
                            "Spawn the drone on the ground in front of you (or press F2)"
                        },
                        target: RowTarget::StartFlight,
                    },
                    RowDef {
                        kind: RowKind::Segment,
                        label: "Flight mode",
                        val: format!("{}|Angle,Acro", if is_angle { 0 } else { 1 }),
                        caption: if is_angle {
                            "Angle mode: self-levelling horizon stabilized — click to bind mode switch in Radio"
                        } else {
                            "Acro mode: full manual freestyle & racing control — click to bind mode switch"
                        },
                        target: RowTarget::FlightMode,
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "Wind",
                        val: if wind_on { "1" } else { "0" }.into(),
                        caption: "Atmospheric wind gusts and coastal air currents pushing the quad",
                        target: RowTarget::HostCmd(1),
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "People react",
                        val: if self.val(bridge::OPT_NPC_REACTIONS) == 1 { "1" } else { "0" }.into(),
                        caption: "Nearby pedestrians watch, duck, and scatter when you fly low overhead",
                        target: RowTarget::Option(bridge::OPT_NPC_REACTIONS),
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "Pilot goggles",
                        val: if self.val(bridge::OPT_PILOT_GEAR) == 1 { "1" } else { "0" }.into(),
                        caption: "Equip FPV goggles and Boxer radio props on your character in flight",
                        target: RowTarget::Option(bridge::OPT_PILOT_GEAR),
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "Battery drains",
                        val: if drain_on { "1" } else { "0" }.into(),
                        caption: "Realistic LiPo voltage sag under throttle — running flat drops power",
                        target: RowTarget::HostCmd(2),
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "War mode",
                        val: if self.val(bridge::OPT_WAR_MODE) == 1 { "1" } else { "0" }.into(),
                        caption: "Drone detonates on high-speed impact, blasting nearby vehicles and peds",
                        target: RowTarget::Option(bridge::OPT_WAR_MODE),
                    },
                ]
            }
            1 => {
                let active = self.txt(bridge::OPT_PRESET, "Freestyler (5\" 6S)");
                let mut v = Vec::with_capacity(DRONES.len() + 1);
                v.push(RowDef {
                    kind: RowKind::Value,
                    label: "Cycle preset",
                    val: active.clone(),
                    caption: "Press Left or Right to step through every installed airframe preset",
                    target: RowTarget::PresetStep,
                });
                for (i, d) in DRONES.iter().enumerate() {
                    let on = active == d.name;
                    v.push(RowDef {
                        kind: RowKind::Check,
                        label: d.name,
                        val: if on { "1" } else { "0" }.into(),
                        caption: "Select this airframe preset (Avata 2, 5\" freestyle, racers, whoops, 7\")",
                        target: RowTarget::PresetPick(i),
                    });
                }
                v
            }
            2 => alloc::vec![
                RowDef {
                    kind: RowKind::Value,
                    label: "OSD style",
                    val: self.txt(bridge::OPT_OSD, "DJI Avata 2"),
                    caption: "Switch live HUD layout: DJI Avata 2, DJI O4, Betaflight, Simple, or Off",
                    target: RowTarget::Option(bridge::OPT_OSD),
                },
                RowDef {
                    kind: RowKind::Segment,
                    label: "Video",
                    val: format!("{}|Analog,Digital", self.val(bridge::OPT_VIDEO)),
                    caption: "Switch between Analog RF snow/scanlines and clean Digital HD link",
                    target: RowTarget::Option(bridge::OPT_VIDEO),
                },
                RowDef {
                    kind: RowKind::Segment,
                    label: "Aspect ratio",
                    val: format!("{}|4:3,16:9", self.val(bridge::OPT_ASPECT)),
                    caption: "Classic 4:3 analog sensor ratio vs full 16:9 widescreen goggles view",
                    target: RowTarget::Option(bridge::OPT_ASPECT),
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Analog signal loss",
                    val: if self.val(bridge::OPT_SIGNAL_LOSS) == 0 { "1" } else { "0" }.into(),
                    caption: "Range breakup, rolling sync bars, and multipath noise in Analog mode",
                    target: RowTarget::OptionInv(bridge::OPT_SIGNAL_LOSS),
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Camera tilt ladder",
                    val: if self.gimbal_ladder { "1" } else { "0" }.into(),
                    caption: "Show vertical camera uptilt degree ladder in DJI Avata 2 and DJI O4 OSD",
                    target: RowTarget::GimbalLadder,
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Stick overlay",
                    val: if self.stick_overlay { "1" } else { "0" }.into(),
                    caption: "Show live dual-stick input boxes along the bottom of your FPV view",
                    target: RowTarget::StickOverlay,
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Crosshair",
                    val: if self.crosshair { "1" } else { "0" }.into(),
                    caption: "Show center aiming crosshair across the FPV view",
                    target: RowTarget::Crosshair,
                },
                RowDef {
                    kind: RowKind::Value,
                    label: "Direction radar",
                    val: match self.radar_mode {
                        0 => "Compass",
                        1 => "Minimap",
                        2 => "Both",
                        _ => "Off",
                    }.into(),
                    caption: "Compass strip, native GTA minimap with GPS route, both, or off",
                    target: RowTarget::DirectionRadar,
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Player marker",
                    val: if self.player_marker { "1" } else { "0" }.into(),
                    caption: "Show Pilot world marker in FPV and friendly Pilot blip on Pause Map",
                    target: RowTarget::PlayerMarker,
                },
                RowDef {
                    kind: RowKind::Toggle,
                    label: "Tricks counter",
                    val: if self.tricks_counter { "1" } else { "0" }.into(),
                    caption: "Detect freestyle flips, Split-S, Power Loops and display live combo streaks",
                    target: RowTarget::TricksCounter,
                },
            ],
            3 => {
                let fov_v = self.val(bridge::OPT_FOV).clamp(0, 9);
                let fov_frac = fov_v * 111;
                let fov_lbl = self.txt(bridge::OPT_FOV, "Preset");
                let mot = self.val(bridge::OPT_MOTOR_VOL).clamp(0, 10);
                let beep = self.val(bridge::OPT_BEEP_VOL).clamp(0, 10);
                let wind = self.val(bridge::OPT_WIND_VOL).clamp(0, 10);
                alloc::vec![
                    RowDef {
                        kind: RowKind::Value,
                        label: "Camera uptilt",
                        val: if g_live.is_finite() {
                            format!("{:.0}°", g_live)
                        } else {
                            self.txt(bridge::OPT_TILT, "Preset")
                        },
                        caption: "Base FPV lens tilt (-85 to +75 deg; also adjusted live by gimbal dial)",
                        target: RowTarget::Option(bridge::OPT_TILT),
                    },
                    RowDef {
                        kind: RowKind::Slider,
                        label: "Field of view",
                        val: format!("{fov_frac}|{fov_lbl}"),
                        caption: "Wide-angle lens FOV (Preset or 70 to 150 deg)",
                        target: RowTarget::Option(bridge::OPT_FOV),
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "Props in view",
                        val: if self.val(bridge::OPT_PROPS) == 0 { "1" } else { "0" }.into(),
                        caption: "Render spinning front propeller tips/ducts along lens edges",
                        target: RowTarget::OptionInv(bridge::OPT_PROPS),
                    },
                    RowDef {
                        kind: RowKind::Segment,
                        label: "Hear from",
                        val: format!("{}|Drone,Pilot", self.val(bridge::OPT_HEAR)),
                        caption: "Audio listener perspective: onboard drone mic or pilot on the ground",
                        target: RowTarget::Option(bridge::OPT_HEAR),
                    },
                    RowDef {
                        kind: RowKind::Segment,
                        label: "Sound tone",
                        val: format!("{}|Soft,Natural", self.val(bridge::OPT_TONE)),
                        caption: "Smooth synth motor whine vs raw acoustic propeller tone",
                        target: RowTarget::Option(bridge::OPT_TONE),
                    },
                    RowDef {
                        kind: RowKind::Slider,
                        label: "Motor volume",
                        val: format!("{}|{}%", mot * 100, mot * 10),
                        caption: "Brushless motor and propeller audio volume",
                        target: RowTarget::Option(bridge::OPT_MOTOR_VOL),
                    },
                    RowDef {
                        kind: RowKind::Slider,
                        label: "Beep volume",
                        val: format!("{}|{}%", beep * 100, beep * 10),
                        caption: "ESC startup chime and lost-model beeper loudness",
                        target: RowTarget::Option(bridge::OPT_BEEP_VOL),
                    },
                    RowDef {
                        kind: RowKind::Slider,
                        label: "Wind noise",
                        val: format!("{}|{}%", wind * 100, wind * 10),
                        caption: "Onboard microphone wind rush scaled by airspeed",
                        target: RowTarget::Option(bridge::OPT_WIND_VOL),
                    },
                ]
            }
            _ => {
                let rr = bridge.map(|b| b.raw_radio()).unwrap_or_default();
                let lr = bridge.map(|b| b.live_rates()).unwrap_or_default();
                match self.radio_sub {
                    0 => match self.cal.stage {
                        0 => alloc::vec![
                            RowDef {
                                kind: RowKind::Action,
                                label: "Start calibration",
                                val: if rr.axis_count > 0 { "Guided" } else { "Connect Radio" }.into(),
                                caption: if rr.axis_count > 0 {
                                    "Liftoff guided wizard: maps stick axes, endpoints, deadband, mode & dial"
                                } else {
                                    "Plug in a DJI RC3 or USB controller first to start calibration"
                                },
                                target: RowTarget::CalStart,
                            },
                            RowDef {
                                kind: RowKind::Value,
                                label: "Stick mode",
                                val: format!("Mode {}", self.stick_mode),
                                caption: "Mode 1 (Thr R), Mode 2 (Std FPV Thr L), Mode 3 (Pitch R), Mode 4 (Yaw R)",
                                target: RowTarget::StickModeSelect,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Gimbal dial",
                                val: if rr.axis_count <= 0 {
                                    "Connect Radio".into()
                                } else if g_ax >= 0 {
                                    format!("Axis {}", g_ax + 1)
                                } else {
                                    "Bind / Skip".into()
                                },
                                caption: "Bind or unbind the camera tilt wheel / slider cleanly with sticks masked",
                                target: RowTarget::OpenGimbalSetup,
                            },
                            RowDef {
                                kind: RowKind::Value,
                                label: "Stick deadzone",
                                val: format!("{}%", (rr.deadzone * 100.0 + 0.5) as i32),
                                caption: "Center resting deadband on Roll, Pitch and Yaw (0-15%)",
                                target: RowTarget::DeadzoneStep,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Controller status",
                                val: if !rc_conn { "Disconnected" } else if rc_needs_setup { "Needs calib" } else { "Connected" }.into(),
                                caption: "Press Enter to start calibration or use [ / ] to switch sections",
                                target: RowTarget::RadioStatusInfo,
                            },
                        ],
                        2 | 4 | 6 | 8 | 10 if self.cal.center_alert => alloc::vec![
                            RowDef {
                                kind: RowKind::Action,
                                label: "Use current center",
                                val: "Capture".into(),
                                caption: "Accept current resting stick positions (great for throttle)",
                                target: RowTarget::CalUseCenter,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Increase dead zone",
                                val: format!("{}%", (self.cal.deadzone * 100.0 + 0.5) as i32),
                                caption: "Widen centering tolerance by +2% and retry center check",
                                target: RowTarget::CalIncDeadzone,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Back",
                                val: "Prev".into(),
                                caption: "Go back to the previous calibration step",
                                target: RowTarget::CalBack,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Skip step",
                                val: "Next".into(),
                                caption: "Skip this step using fallback axis",
                                target: RowTarget::CalSkipStep,
                            },
                            RowDef {
                                kind: RowKind::Action,
                                label: "Cancel calibration",
                                val: "Abort".into(),
                                caption: "Abort calibration without modifying saved radio mapping",
                                target: RowTarget::CalCancel,
                            },
                        ],
                        11 => alloc::vec![
                            RowDef { kind: RowKind::Check, label: "Mode 1 (Thr R)", val: if self.cal.mode_preview == 1 { "1" } else { "0" }.into(), caption: "Right Throttle + Roll, Left Pitch + Yaw", target: RowTarget::CalModePick(1) },
                            RowDef { kind: RowKind::Check, label: "Mode 2 (Thr L)", val: if self.cal.mode_preview == 2 { "1" } else { "0" }.into(), caption: "Standard FPV: Left Throttle + Yaw, Right Pitch + Roll", target: RowTarget::CalModePick(2) },
                            RowDef { kind: RowKind::Check, label: "Mode 3 (Pitch R)", val: if self.cal.mode_preview == 3 { "1" } else { "0" }.into(), caption: "Left Throttle + Roll, Right Pitch + Yaw", target: RowTarget::CalModePick(3) },
                            RowDef { kind: RowKind::Check, label: "Mode 4 (Yaw R)", val: if self.cal.mode_preview == 4 { "1" } else { "0" }.into(), caption: "Right Throttle + Yaw, Left Pitch + Roll", target: RowTarget::CalModePick(4) },
                            RowDef { kind: RowKind::Action, label: "Back", val: "Prev".into(), caption: "Return to stick direction calibration", target: RowTarget::CalBack },
                            RowDef { kind: RowKind::Action, label: "Cancel", val: "Abort".into(), caption: "Discard changes and return to Radio menu", target: RowTarget::CalCancel },
                        ],
                        12 => {
                            let mut v = Vec::with_capacity(5);
                            if !self.cal.gimbal_only {
                                v.push(RowDef { kind: RowKind::Action, label: "Back", val: "Prev".into(), caption: "Return to stick mode selection", target: RowTarget::CalBack });
                            }
                            v.push(RowDef {
                                kind: RowKind::Action,
                                label: "Skip (No Dial)",
                                val: "Unbind".into(),
                                caption: "Leave gimbal dial unbound (use fixed menu camera uptilt)",
                                target: RowTarget::CalDialSkip,
                            });
                            v.push(RowDef {
                                kind: RowKind::Action,
                                label: "Confirm dial",
                                val: if self.cal.gimbal_axis >= 0 { format!("Axis {}", self.cal.gimbal_axis + 1) } else { "Waiting...".into() },
                                caption: "Save detected dial axis for in-flight camera uptilt control",
                                target: RowTarget::CalDialConfirm,
                            });
                            v.push(RowDef {
                                kind: RowKind::Action,
                                label: "Cancel",
                                val: "Abort".into(),
                                caption: "Exit wizard without saving",
                                target: RowTarget::CalCancel,
                            });
                            v
                        }
                        13 => alloc::vec![
                            RowDef { kind: RowKind::Action, label: "Save & Finish", val: "Apply".into(), caption: "Save axis order, inversions, endpoints & dial", target: RowTarget::CalSave(false) },
                            RowDef { kind: RowKind::Action, label: "Fine-Tune Rates", val: "Rates".into(), caption: "Save calibration and jump straight into live Betaflight Rates", target: RowTarget::CalSave(true) },
                            RowDef { kind: RowKind::Action, label: "Restart", val: "Retry".into(), caption: "Re-run the 10-step guided stick calibration from start", target: RowTarget::CalRestart },
                            RowDef { kind: RowKind::Action, label: "Back", val: "Edit".into(), caption: "Go back to dial setup", target: RowTarget::CalBack },
                        ],
                        _ => alloc::vec![
                            RowDef { kind: RowKind::Action, label: "Back", val: "Prev".into(), caption: "Go back to previous calibration step", target: RowTarget::CalBack },
                            RowDef { kind: RowKind::Action, label: "Skip step", val: "Next".into(), caption: "Skip current step using fallback axis", target: RowTarget::CalSkipStep },
                            RowDef { kind: RowKind::Action, label: "Cancel", val: "Abort".into(), caption: "Exit guided calibration wizard", target: RowTarget::CalCancel },
                        ],
                    },
                    1 => {
                        let ax = self.rate_axis.min(2);
                        let rt_name = match lr.rates_type {
                            0 => "BETAFLIGHT",
                            1 => "RACEFLIGHT",
                            2 => "KISS",
                            3 => "ACTUAL",
                            4 => "QUICK",
                            _ => "ACTUAL",
                        };
                        let rc_v = if lr.valid { lr.rc_rate[ax] } else { rc_c_fallback(self.val(bridge::OPT_RATES)) / 10 };
                        let sr_v = if lr.valid { lr.srate[ax] } else { rc_m_fallback(self.val(bridge::OPT_RATES)) / 10 };
                        let ex_v = if lr.valid { lr.expo[ax] } else { rc_e_fallback(self.val(bridge::OPT_RATES)) };
                        alloc::vec![
                            RowDef { kind: RowKind::Value, label: "Rate preset", val: self.txt(bridge::OPT_RATES, "Keep current"), caption: "Apply a complete Betaflight Actual preset or keep current tune", target: RowTarget::RatePreset },
                            RowDef { kind: RowKind::Value, label: "Rates type", val: rt_name.into(), caption: "Live Betaflight rates curve formula (written immediately)", target: RowTarget::RateType },
                            RowDef { kind: RowKind::Segment, label: "Edit axis", val: format!("{}|Roll,Pitch,Yaw", ax), caption: "Choose which axis curve to adjust below", target: RowTarget::RateAxis },
                            RowDef { kind: RowKind::Value, label: "Center / RC rate", val: format!("{} ({:.0} d/s)", rc_v, lr.max_dps[ax]), caption: "Center sensitivity (Left/Right edits live in Betaflight)", target: RowTarget::RateParam(1) },
                            RowDef { kind: RowKind::Value, label: "Max / Super rate", val: format!("{}", sr_v), caption: "Full-stick rotation speed (Left/Right edits live in Betaflight)", target: RowTarget::RateParam(2) },
                            RowDef { kind: RowKind::Value, label: "Expo", val: format!("{}%", ex_v), caption: "Stick curve softening near center (0..100%)", target: RowTarget::RateParam(3) },
                            RowDef { kind: RowKind::Value, label: "Throttle mid", val: format!("{}%", if lr.valid { lr.thr_mid } else { 50 }), caption: "Hover throttle midpoint percentage (0..100%)", target: RowTarget::RateParam(4) },
                            RowDef { kind: RowKind::Value, label: "Throttle expo", val: format!("{}%", if lr.valid { lr.thr_expo } else { 0 }), caption: "Throttle curve flatness around mid-stick (0..100%)", target: RowTarget::RateParam(5) },
                        ]
                    }
                    2 => {
                        const AUX_ORDER: [(usize, &str, &str); 6] = [
                            (0, "Arm / Disarm", "Start/stop motors (Left/Right cycles Switch / Toggle / Hold 0.8s)"),
                            (1, "Angle / Acro mode", "Switch between self-levelling Angle and manual Acro mode"),
                            (3, "Turtle mode", "Flip an upside-down drone back onto its skids"),
                            (2, "Beeper", "Sound lost-model motor beeps on demand"),
                            (5, "Toggle OSD", "Hide or show the goggles OSD during flight"),
                            (4, "Air mode", "Keep full PID authority at zero throttle"),
                        ];
                        let mut v = Vec::with_capacity(8);
                        for (i, label, desc) in AUX_ORDER {
                            let waiting = self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == i);
                            let mode_sfx = if (rr.aux_flags[i] & 4) != 0 {
                                " (Hold)"
                            } else if (rr.aux_flags[i] & 2) != 0 {
                                " (Toggle)"
                            } else {
                                ""
                            };
                            let val = if waiting {
                                "Flip switch / press button...".into()
                            } else if rr.aux_kind[i] == 2 && rr.aux_index[i] >= 0 {
                                format!("Button {}{}", rr.aux_index[i] + 1, mode_sfx)
                            } else if rr.aux_kind[i] == 1 && rr.aux_index[i] >= 0 {
                                let ax_sfx = if (rr.aux_flags[i] & 4) != 0 {
                                    "Hold"
                                } else if (rr.aux_flags[i] & 2) != 0 {
                                    "Toggle"
                                } else {
                                    "Switch"
                                };
                                format!("Axis {} ({})", rr.aux_index[i] + 1, ax_sfx)
                            } else {
                                "None".into()
                            };
                            v.push(RowDef {
                                kind: RowKind::Action,
                                label,
                                val,
                                caption: desc,
                                target: RowTarget::AuxBind(i),
                            });
                        }
                        let (rth_kind, rth_idx, _) = bridge.map_or((0, -1, 0), |b| b.rth_binding());
                        let rth_wait = self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 6);
                        let rth_val = if rth_wait {
                            "Flip switch / press button...".into()
                        } else if rth_kind == 2 && rth_idx >= 0 {
                            format!("Button {}", rth_idx + 1)
                        } else if rth_kind == 1 && rth_idx >= 0 {
                            format!("Axis {}", rth_idx + 1)
                        } else {
                            "None (Key R)".into()
                        };
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Return to home (RTH)",
                            val: rth_val,
                            caption: "Auto-return stabilized toward Pilot (or press R; stick move takes over)",
                            target: RowTarget::RthBind,
                        });
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Gimbal dial",
                            val: if g_ax >= 0 { format!("Axis {}", g_ax + 1) } else { "Bind / Skip".into() },
                            caption: "Jump to Gimbal dial setup to bind or unbind camera tilt control",
                            target: RowTarget::OpenGimbalSetup,
                        });
                        v.push(RowDef {
                            kind: RowKind::Segment,
                            label: "Gimbal dial mode",
                            val: format!("{}|Scroll,Slider", if g_ana { 1 } else { 0 }),
                            caption: "Scroll wheel pulses vs continuous pot or slider",
                            target: RowTarget::HostCmd(6),
                        });
                        v
                    }
                    _ => alloc::vec![
                        RowDef { kind: RowKind::Value, label: "Stick mode", val: format!("Mode {}", self.stick_mode), caption: "Mode 2 (standard), 1, 3 or 4 layout used by Calibrate", target: RowTarget::StickModeSelect },
                        RowDef { kind: RowKind::Value, label: "Stick deadzone", val: format!("{}%", (rr.deadzone * 100.0 + 0.5) as i32), caption: "Deadband applied around center on Roll, Pitch and Yaw (0..15%)", target: RowTarget::DeadzoneStep },
                        RowDef { kind: RowKind::Toggle, label: "Radio-only flying", val: if rr.radio_only { "1" } else { "0" }.into(), caption: "Ignore gamepad in flight whenever your radio is connected", target: RowTarget::HostCmd(14) },
                        RowDef { kind: RowKind::Toggle, label: "Invert gimbal dial", val: if g_inv { "1" } else { "0" }.into(), caption: "Reverse camera tilt up/down direction on the gimbal dial", target: RowTarget::HostCmd(5) },
                        RowDef { kind: RowKind::Value, label: "Gimbal step", val: format!("{} deg", g_step as i32), caption: "Degrees tilted per scroll notch (1 / 2 / 5 / 10 deg)", target: RowTarget::HostCmd(7) },
                        RowDef { kind: RowKind::Action, label: "Paste BF CLI rates", val: if lr.status.is_empty() { "Clipboard".into() } else { lr.status.clone() }, caption: "Import Betaflight CLI rate lines directly from your clipboard", target: RowTarget::HostCmd(15) },
                        RowDef { kind: RowKind::Action, label: "Betaflight Configurator", val: if self.txt(bridge::OPT_CONFIGURATOR, "off") == "off" { "Browser".into() } else { self.txt(bridge::OPT_CONFIGURATOR, "Browser") }, caption: "Open full Betaflight Configurator in your browser", target: RowTarget::Option(bridge::OPT_CONFIGURATOR) },
                        RowDef { kind: RowKind::Action, label: "Reset radio mapping", val: "Forget".into(), caption: "Forget saved calibration for the active radio", target: RowTarget::HostCmd(16) },
                        RowDef { kind: RowKind::Action, label: "Legacy PID / CLI UI", val: "Open".into(), caption: "Open the legacy libfpv window for PIDs, full CLI & custom quads", target: RowTarget::OpenF4 },
                    ],
                }
            }
        }
    }

    fn encode_payload(&self, game: &Game<'_>, bridge: Option<&Bridge>, rows: &[RowDef]) -> String {
        let active_preset = self.txt(bridge::OPT_PRESET, "Freestyler (5\" 6S)");
        // On Tab 1 (DRONE), preview the highlighted drone's hero & specs live as you scroll.
        let hovered_preset = if self.tab == 1 {
            match rows.get(self.sel[1]).map(|r| r.target) {
                Some(RowTarget::PresetPick(i)) => DRONES[i].name,
                _ => active_preset.as_str(),
            }
        } else {
            active_preset.as_str()
        };

        let meta = DRONES
            .iter()
            .find(|d| d.name == hovered_preset)
            .copied()
            .unwrap_or(DroneMeta {
                name: "",
                hero: if active_preset.contains("65") {
                    "whoop65"
                } else if active_preset.contains("75") {
                    "whoop75"
                } else if active_preset.contains("Avata") {
                    "avata2"
                } else if active_preset.contains("7") || active_preset.contains("Nomade") {
                    "seven"
                } else {
                    "five"
                },
                weight: "Custom",
                battery: "Preset JSON",
                motor: "Custom",
                props: "Custom",
                cam: "FPV Lens",
                video: "Selectable",
            });

        let state = bridge.map_or(bridge::STATE_READY, |b| b.state());
        let flight_state = match state {
            bridge::STATE_FLYING => "In flight",
            bridge::STATE_PARKED => "Parked on ground",
            bridge::STATE_READY => "Ready to fly",
            _ => "Starting host",
        };

        let flags = bridge.map_or(0, |b| b.flags());
        let is_angle_live = (flags & bridge::FLAG_MODE_ANGLE) != 0;
        let mode_label = if is_angle_live { "Angle" } else { "Acro" };

        let osd_idx = self.val(bridge::OPT_OSD).clamp(0, 4);
        let osd_label = self.txt(bridge::OPT_OSD, "DJI Avata 2");

        let g_live = bridge.map(|b| b.gimbal_info().4).filter(|v| v.is_finite());
        let tilt_v = self.val(bridge::OPT_TILT);
        let uptilt = if let Some(deg) = g_live {
            deg
        } else if tilt_v == 0 {
            let p = bridge.map_or(25.0, |b| b.presets_uptilt());
            if p > 0.0 { p } else { 25.0 }
        } else {
            (-85 + (tilt_v - 1) * 5) as f32
        };

        let fov_v = self.val(bridge::OPT_FOV);
        let fov = if fov_v == 0 { 100.0 } else { (60 + 10 * fov_v) as f32 };

        let cam_summary = format!("{} deg / FOV {}", uptilt as i32, self.txt(bridge::OPT_FOV, "Preset"));
        let is_wide = self.val(bridge::OPT_ASPECT) == 1;
        let video_summary = format!(
            "{} {}",
            self.txt(bridge::OPT_VIDEO, "Analog"),
            if is_wide { "16:9" } else { "4:3" }
        );

        let (rc_src, _rc_calib, rc_axes, rc_btns, rc_dev) = bridge
            .map(|b| b.rc_live())
            .unwrap_or((0, false, [0.0, 0.0, -1.0, 0.0], 0, String::new()));
        let rc_conn = rc_src != 0;
        let radio_name = if rc_conn && !rc_dev.is_empty() {
            rc_dev.clone()
        } else if rc_conn {
            "USB Radio".into()
        } else {
            "No radio".into()
        };
        let lower_dev = radio_name.to_ascii_lowercase();
        let is_rc3 = lower_dev.contains("dji") || lower_dev.contains("rc3") || lower_dev.contains("fpv");

        let r_idx = self.val(bridge::OPT_RATES) as usize;
        let (rc_c, rc_m, rc_e) = if (1..=4).contains(&r_idx) {
            (RATE_CENTER[r_idx], RATE_MAX[r_idx], RATE_EXPO[r_idx])
        } else {
            (RATE_CENTER[0], RATE_MAX[0], RATE_EXPO[0])
        };

        let thr_v = self.val(bridge::OPT_THR_EXPO).clamp(0, 4);
        let thr_expo = [0, 0, 20, 40, 60][thr_v as usize];

        // Quantise live stick positions to 2% steps and only stream when visible on Tab 4 (RADIO)
        // so resting noise never spams Scaleform redraws on static tabs.
        let qstick = |v: f32| -> f32 {
            let av = if v < 0.0 { -v } else { v };
            if self.about_open || self.tab != 4 {
                0.0
            } else if av < 0.025 {
                0.0
            } else {
                let s = (v * 50.0 + if v >= 0.0 { 0.5 } else { -0.5 }) as i32;
                (s as f32 / 50.0).clamp(-1.0, 1.0)
            }
        };
        let qroll = qstick(rc_axes[0]);
        let qpitch = qstick(rc_axes[1]);
        let qthr = if !self.about_open && self.tab == 4 {
            let s = (rc_axes[2] * 50.0 + if rc_axes[2] >= 0.0 { 0.5 } else { -0.5 }) as i32;
            (s as f32 / 50.0).clamp(-1.0, 1.0)
        } else {
            -1.0
        };
        let qyaw = qstick(rc_axes[3]);
        let btns = if !self.about_open && self.tab == 4 { rc_btns } else { 0 };

        let stats = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            meta.hero, meta.weight, meta.battery, meta.motor, meta.props, meta.cam, meta.video
        );

        let hero_url = if !self.about_open && self.tab == 1 {
            crate::hero_tex::url_for(game, meta.hero)
        } else {
            String::new()
        };
        let radio_url = if !self.about_open && self.tab == 4 {
            crate::hero_tex::url_for_radio(game)
        } else {
            String::new()
        };

        let mut out = format!(
            "HDR\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.tab,
            self.input_dev,
            active_preset,
            flight_state,
            mode_label,
            osd_label,
            cam_summary,
            video_summary,
            radio_name,
            if rc_conn { 1 } else { 0 },
            rc_c,
            rc_m,
            rc_e,
            thr_expo,
            uptilt as i32,
            fov as i32,
            if is_wide { 1 } else { 0 },
            osd_idx,
            qroll,
            qpitch,
            qthr,
            qyaw,
            btns,
            if is_rc3 { 1 } else { 0 },
            stats,
            hero_url,
            if self.about_open { 1 } else { 0 },
            self.lang,
            if self.gimbal_ladder { 1 } else { 0 },
            if self.stick_overlay { 1 } else { 0 },
            radio_url,
            if self.crosshair { 1 } else { 0 },
            self.radar_mode,
            if self.player_marker { 1 } else { 0 },
            if self.tricks_counter { 1 } else { 0 }
        );

        for r in rows {
            let k = match r.kind {
                RowKind::Action => "act",
                RowKind::Toggle => "tog",
                RowKind::Check => "chk",
                RowKind::Slider => "sld",
                RowKind::Segment => "seg",
                RowKind::Value => "val",
            };
            out.push_str(&format!("\nROW\t{k}\t{}\t{}", r.label, r.val));
        }

        if !self.about_open && self.tab == 4 {
            let now_ms = game.now_ms();
            let rr = bridge.map(|b| b.raw_radio()).unwrap_or_default();
            let lr = bridge.map(|b| b.live_rates()).unwrap_or_default();
            let (g_ax, g_inv, g_ana, g_step, g_live) = bridge.map_or((-1, false, false, 5.0, 25.0), |b| b.gimbal_info());
            let (cal_title, step_dot, cal_cam, cal_glow) = self.cal.title_and_step(rr.axis_count);
            let (live_pct, cal_secs, live_status_txt, cal_done) = self.cal.live_status(now_ms);
            let cal_pct = if self.cal.stage == 11 { 85 } else if self.cal.stage == 13 { 100 } else if self.cal.stage == 0 { 0 } else { live_pct };
            let cal_hint = if self.cal.status_hint.is_empty() {
                LiftoffCal::default_hint(self.cal.stage)
            } else {
                self.cal.status_hint.as_str()
            };
            let (ubars, pilot_live) = self.cal.ui_state(&rr);
            let uvals_csv = format!("{:.2},{:.2},{:.2},{:.2}", ubars[0].0, ubars[1].0, ubars[2].0, ubars[3].0);
            let umins_csv = format!("{:.2},{:.2},{:.2},{:.2}", ubars[0].1, ubars[1].1, ubars[2].1, ubars[3].1);
            let umaxs_csv = format!("{:.2},{:.2},{:.2},{:.2}", ubars[0].2, ubars[1].2, ubars[2].2, ubars[3].2);
            let uact_idx: i32 = ubars.iter().position(|b| b.3).map_or(-1, |x| x as i32);
            let raw_csv = join_f32(&rr.raw_axes);
            let min_csv = join_f32(&self.cal.min);
            let max_csv = join_f32(&self.cal.max);
            let center_csv = join_f32(&self.cal.center);
            let st_ax = if self.cal.stage >= 11 && !self.cal.gimbal_only {
                self.cal.mapped_sticks(rr.stick_axes).0
            } else {
                rr.stick_axes
            };
            let stick_axes_csv = format!("{},{},{},{}", st_ax[0], st_ax[1], st_ax[2], st_ax[3]);
            let rc_r = if lr.valid { lr.rc_rate } else { [rc_c / 10; 3] };
            let rc_s = if lr.valid { lr.srate } else { [rc_m / 10; 3] };
            let rc_ex = if lr.valid { lr.expo } else { [rc_e; 3] };
            let mdps = if lr.valid {
                [lr.max_dps[0] as i32, lr.max_dps[1] as i32, lr.max_dps[2] as i32]
            } else {
                [rc_m; 3]
            };
            let aux_live_csv = format!(
                "{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
                rr.aux_live[0], rr.aux_live[1], rr.aux_live[2], rr.aux_live[3], rr.aux_live[4], rr.aux_live[5]
            );
            let mut bind_tokens: Vec<String> = Vec::with_capacity(6);
            for i in 0..6 {
                if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == i) {
                    bind_tokens.push("WAIT".into());
                } else if rr.aux_kind[i] == 2 && rr.aux_index[i] >= 0 {
                    bind_tokens.push(format!("B{}", rr.aux_index[i] + 1));
                } else if rr.aux_kind[i] == 1 && rr.aux_index[i] >= 0 {
                    bind_tokens.push(format!("A{}", rr.aux_index[i] + 1));
                } else {
                    bind_tokens.push("-".into());
                }
            }
            let aux_bind_csv = bind_tokens.join(",");
            let aux_mode = |f: u32| -> u32 {
                if (f & 4) != 0 { 2 } else if (f & 2) != 0 { 1 } else { 0 }
            };
            let aux_tgl_csv = format!(
                "{},{},{},{},{},{}",
                aux_mode(rr.aux_flags[0]),
                aux_mode(rr.aux_flags[1]),
                aux_mode(rr.aux_flags[2]),
                aux_mode(rr.aux_flags[3]),
                aux_mode(rr.aux_flags[4]),
                aux_mode(rr.aux_flags[5])
            );
            let dz_pct = if self.cal.active() {
                (self.cal.deadzone * 100.0 + 0.5) as i32
            } else {
                (rr.deadzone * 100.0 + 0.5) as i32
            };
            let g_info = if self.cal.stage == 12 {
                format!(
                    "{},{},{},{},{}",
                    self.cal.gimbal_axis,
                    if self.cal.gimbal_inv { 1 } else { 0 },
                    if self.cal.gimbal_analog { 1 } else { 0 },
                    g_step as i32,
                    g_live as i32
                )
            } else {
                format!(
                    "{},{},{},{},{}",
                    g_ax,
                    if g_inv { 1 } else { 0 },
                    if g_ana { 1 } else { 0 },
                    g_step as i32,
                    g_live as i32
                )
            };
            let smsg = clean_field(&lr.status);
            let stitle = clean_field(cal_title);
            let shint = clean_field(cal_hint);
            let slive = clean_field(live_status_txt);
            out.push_str(&format!(
                "\nRAD\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{},{},{}\t{},{},{}\t{},{},{}\t{},{},{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.radio_sub,
                self.cal.stage,
                step_dot,
                cal_pct,
                if self.cal.center_alert { 1 } else { 0 },
                stitle,
                shint,
                cal_cam,
                cal_glow,
                self.stick_mode,
                rr.axis_count,
                raw_csv,
                min_csv,
                max_csv,
                center_csv,
                stick_axes_csv,
                if lr.valid { 1 } else { 0 },
                lr.rates_type,
                self.rate_axis,
                rc_r[0], rc_r[1], rc_r[2],
                rc_s[0], rc_s[1], rc_s[2],
                rc_ex[0], rc_ex[1], rc_ex[2],
                mdps[0], mdps[1], mdps[2],
                if lr.valid { lr.thr_mid } else { 50 },
                if lr.valid { lr.thr_expo } else { thr_expo },
                aux_live_csv,
                aux_bind_csv,
                dz_pct,
                g_info,
                smsg,
                aux_tgl_csv,
                rr.button_count,
                cal_secs,
                if pilot_live { 1 } else { 0 },
                if cal_done { 1 } else { 0 },
                slive,
                uvals_csv,
                umins_csv,
                umaxs_csv,
                uact_idx
            ));
        }
        out
    }
}

fn rc_c_fallback(r_idx: i32) -> i32 {
    RATE_CENTER.get(r_idx.clamp(0, 4) as usize).copied().unwrap_or(70)
}

fn rc_m_fallback(r_idx: i32) -> i32 {
    RATE_MAX.get(r_idx.clamp(0, 4) as usize).copied().unwrap_or(670)
}

fn rc_e_fallback(r_idx: i32) -> i32 {
    RATE_EXPO.get(r_idx.clamp(0, 4) as usize).copied().unwrap_or(0)
}

fn join_f32(vals: &[f32; 8]) -> String {
    format!(
        "{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
        vals[0], vals[1], vals[2], vals[3], vals[4], vals[5], vals[6], vals[7]
    )
}

fn clean_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        out.push(match ch {
            '\t' | '\n' | '\r' => ' ',
            c => c,
        });
    }
    out
}
