// GPL-3.0-or-later, with additional terms on credit, names and logos: see NOTICE.md.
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
const VK_CONTROL: i32 = 0x11;
const VK_ESCAPE: i32 = 0x1B;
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
const VK_V: i32 = 0x56;
const VK_W: i32 = 0x57;
const VK_F12: i32 = 0x7B;
const VK_OEM_MINUS: i32 = 0xBD;
const VK_OEM_4: i32 = 0xDB; // '[' previous Radio submenu
const VK_OEM_6: i32 = 0xDD; // ']' next Radio submenu

/// Controls suppressed while the menu is open (or right after Esc/B closes it) so 1-6, Q/E,
/// Space, F, Backspace, mouse look and D-Pad/bumpers don't move the player or spin the camera.
pub const BLOCKED: [Control; 37] = [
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
    Control::named("INPUT_FRONTEND_PAUSE_ALTERNATE"),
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

const MAVIC: &str = "DJI Mavic 3";

const DRONES: [DroneMeta; 16] = [
    DroneMeta {
        name: MAVIC,
        hero: "mavic3",
        weight: "899 g",
        battery: "4S 5000mAh",
        motor: "800kV",
        props: "9.4x5.3x2",
        cam: "Hasselblad 4/3",
        video: "Digital",
    },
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
        name: "itsFPV ERA 5-inch",
        hero: "era",
        weight: "600 g",
        battery: "6S 1100mAh",
        motor: "2306.5 1750kV",
        props: "5.1x3x3",
        cam: "Caddx Ratel 2",
        video: "Analog",
    },
    DroneMeta {
        name: "itsFPV ERA 5-inch with Osmo Nano",
        hero: "era_nano",
        weight: "680 g",
        battery: "6S 1100mAh",
        motor: "2306.5 1750kV",
        props: "5.1x3x3",
        cam: "Ratel 2 + Osmo Nano",
        video: "Analog",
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
        hero: "gta",
        weight: "265 g",
        battery: "4S 850mAh",
        motor: "1404 3800kV",
        props: "3.5x2.5x3",
        cam: "Caddx Ratel",
        video: "Analog",
    },
    DroneMeta {
        name: "vtx-slayer-one(4\")",
        hero: "slayer",
        weight: "310 g",
        battery: "4S 850mAh",
        motor: "1804 3450kV",
        props: "4.0x2.5x3",
        cam: "Caddx Ratel",
        video: "Analog",
    },
    DroneMeta {
        name: "vtx-slayer-one(3\")",
        hero: "slayer",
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
        hero: "fluid75",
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
        hero: "nomade",
        weight: "940 g",
        battery: "6S 4000mAh",
        motor: "2806.5 1300kV",
        props: "7x3.5x3",
        cam: "Caddx Polar",
        video: "Digital / Analog",
    },
    DroneMeta {
        name: "TBS Chupito (INAV)",
        hero: "chupito",
        weight: "650 g",
        battery: "6S",
        motor: "One pusher",
        props: "5x3x3",
        cam: "800 mm span",
        video: "Analog",
    },
    DroneMeta {
        name: "TBS Mojito GT (INAV)",
        hero: "mojito",
        weight: "2.5 kg",
        battery: "6S",
        motor: "One pusher",
        props: "3-blade",
        cam: "1300 mm span",
        video: "Analog",
    },
];

pub struct View {
    pub rows: String,
    pub selected: i32,
    pub footer: String,
}

#[derive(Clone, PartialEq, Eq)]
pub enum MenuAction {
    StartFlight,
    OpenF4,
    OpenGimbalSetup,
    ToggleSpot,
    RemoveSpot(usize),
    RenameSpot(usize),
    RenameSpotTo(usize, String),
    TeleportSpot(usize),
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

    /// Repeats quickly from here on, for a value that should glide while held.
    fn hurry(&mut self, now: u64) {
        if now >= self.since + HOLD_DELAY_MS {
            self.next = now + 30;
        }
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

impl RowKind {
    /// What the movie calls it.
    fn name(self) -> &'static str {
        match self {
            RowKind::Action => "act",
            RowKind::Toggle => "tog",
            RowKind::Check => "chk",
            RowKind::Slider => "sld",
            RowKind::Segment => "seg",
            RowKind::Value => "val",
        }
    }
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
    ToggleSpot,
    OpenF4,
    OpenGimbalSetup,
    PasteRatesFocus,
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
    FlipBind,
    RecordBind,
    HoldBind(usize), // 0 zoom in, 1 zoom out, 2 tilt up, 3 tilt down
    DialBind,
    CameraSpeed,
    CameraGrid,
    CameraTilt,
    LedColor,
    RaceTakeover,
    WaterDamage,
    Record,
    RecOpen,
    RecSetting(bridge::RecSet),
    RecFolder(i32),
    StickModeSelect,
    DeadzoneStep,
    RadioStatusInfo,
    // Hotkeys submenu targets
    OpenHotkeys,
    HotkeyBind(usize),
    // About view targets
    LangStep,
    AboutNoop,
    AboutUpdate,
    AboutOpenUrl(i32),
    AboutBack,
}

/// The recording panel: at most this many rows, each this far below the last from REC_TOP.
const REC_ROWS: usize = 7;
const REC_TOP: f32 = 410.0;
const REC_PITCH: f32 = 56.0;
const REC_HEIGHTS: [u32; 4] = [720, 1080, 1440, 0];
const REC_FPS: [u32; 2] = [30, 60];
/// The host turns these into a quality; they are a bitrate only for an encoder without one.
const REC_MBPS: [u32; 3] = [20, 40, 80];

/// The chip to light for a value; past the last one (none lit) for a value set by hand in the ini.
fn chip(list: &[u32], now: u32) -> usize {
    list.iter().position(|&v| v == now).unwrap_or(list.len())
}

/// The end of a long path, from a folder's name on.
fn short_path(path: &str) -> String {
    const MOST: usize = 28;
    let n = path.chars().count();
    if n <= MOST {
        return path.into();
    }
    let tail: String = path.chars().skip(n - MOST + 3).collect();
    let from = tail.find('\\').unwrap_or(0);
    format!("...{}", &tail[from..])
}

/// The newer release the host found, as "v1.3.0".
fn newer_version(b: Option<&Bridge>) -> Option<String> {
    let v = b?.update_state();
    (v > 3).then(|| format!("v{}.{}.{}", v >> 16, (v >> 8) & 255, v & 255))
}

/// How far from the lit chip of "lit|a,b,c" a click at `x` is. The movie says where it drew the chips of
/// `row`; without that they are guessed from the English text, ending at `right`.
fn clicked_chip(row: &str, val: &str, x: f32, right: f32) -> i32 {
    let Some((lit, opts)) = val.split_once('|') else { return 1 };
    let lit: i32 = lit.parse().unwrap_or(0);
    let opts: Vec<&str> = opts.split(',').collect();
    if let Some(drawn) = crate::overlay::menu_hits(row).filter(|d| d.len() == opts.len()) {
        let at = drawn.iter().position(|&(a, b)| x >= a && x <= b);
        return at.map_or(1, |k| (opts.len() - 1 - k) as i32 - lit);
    }
    let per_letter: f32 = if opts.len() > 4 { 10.5 } else { 11.2 };
    let mut end = right;
    for (j, o) in opts.iter().enumerate().rev() {
        let w = ((o.len() as f32) * per_letter + 28.0).max(44.0);
        if x >= end - w && x <= end {
            return j as i32 - lit;
        }
        end -= w + 6.0;
    }
    1
}

/// What the pilot knows a bound button or axis as. Gamepads have libfpv's (SDL's) order.
fn bound_name(rr: &bridge::RawRadio, kind: i32, index: i32) -> String {
    const PS: [&str; 15] = [
        "Cross", "Circle", "Square", "Triangle", "Create", "PS", "Options", "L3", "R3", "L1", "R1",
        "D-pad up", "D-pad down", "D-pad left", "D-pad right",
    ];
    const XBOX: [&str; 15] = [
        "A", "B", "X", "Y", "View", "Xbox", "Menu", "LS", "RS", "LB", "RB",
        "D-pad up", "D-pad down", "D-pad left", "D-pad right",
    ];
    if rr.pad {
        let ps = crate::pad_block::pad_family() == "ps";
        let name = match (kind, index) {
            (1, 4) => Some(if ps { "L2" } else { "LT" }),
            (1, 5) => Some(if ps { "R2" } else { "RT" }),
            (2, 20) if ps => Some("Touchpad"),
            (2, i) => (if ps { PS } else { XBOX }).get(i as usize).copied(),
            _ => None,
        };
        if let Some(name) = name {
            return name.into();
        }
    }
    format!("{} {}", if kind == 2 { "Button" } else { "Axis" }, index + 1)
}

/// Shown when the OSD goes off in flight, with the control that did it.
pub fn osd_off_note(rr: &bridge::RawRadio) -> String {
    let (kind, index, flags) = (rr.aux_kind[5], rr.aux_index[5], rr.aux_flags[5]);
    if kind == 0 || index < 0 {
        return "OSD off".into();
    }
    let name = bound_name(rr, kind, index);
    if flags & 4 != 0 {
        format!("OSD off. Hold {name} to show it")
    } else if flags & 2 != 0 {
        format!("OSD off. Press {name} to show it")
    } else {
        format!("OSD off, switched by {name}")
    }
}

/// Where a slider's track is on the panel, and the option value a click at `x` asks for.
fn slider_value(target: RowTarget, x: f32) -> Option<(usize, i32)> {
    const TRACK: (f32, f32) = (562.0, 762.0); // MenuPanel.hx draws it there
    if x < TRACK.0 - 14.0 || x > TRACK.1 + 14.0 {
        return None;
    }
    let RowTarget::Option(option) = target else { return None };
    let first = if option == bridge::OPT_FOV { 1 } else { 0 };
    let last = if option == bridge::OPT_FOV { 9 } else { 10 };
    let along = ((x - TRACK.0) / (TRACK.1 - TRACK.0)).clamp(0.0, 1.0);
    Some((option, first + (along * (last - first) as f32 + 0.5) as i32))
}

/// By their number in `aux_wait`.
const BIND_NAMES: [&str; 14] = [
    "Arm / Disarm", "Angle / Acro / Camera", "Beeper", "Turtle mode", "AUX5", "Toggle OSD", "Return to home", "Flip upright", "Record video", "Zoom in", "Zoom out", "Tilt up", "Tilt down", "Gimbal dial",
];
/// The first of the four held controls in `aux_wait`, and the gimbal dial.
const HOLD_SLOT: usize = 9;
const DIAL_SLOT: usize = 13;
/// A held control uses one way of an axis; bit 0 says which.
const ONE_WAY: u32 = 8;

/// Both on the same button or switch, and both on a press or both on a hold. The two ways of one axis
/// can have a held control each.
fn same_press(a: (i32, i32, u32), b: (i32, i32, u32)) -> bool {
    a.0 != 0 && a.1 >= 0 && a.0 == b.0 && a.1 == b.1 && (a.2 & 4) == (b.2 & 4) && !(a.2 & b.2 & ONE_WAY != 0 && (a.2 ^ b.2) & 1 != 0)
}

/// A gamepad's everyday name in place of its full one, which the panel would cut off.
fn short_device(name: &str) -> String {
    const SHORT: [(&str, &str); 7] = [
        ("dualsense edge", "DualSense Edge"),
        ("dualsense", "DualSense"),
        ("ps5 controller", "DualSense"),
        ("dualshock", "DualShock 4"),
        ("ps4 controller", "DualShock 4"),
        ("xbox", "Xbox controller"),
        ("xinput", "Xbox controller"),
    ];
    let lower = name.to_ascii_lowercase();
    SHORT.iter().find(|(part, _)| lower.contains(part)).map_or_else(|| name.into(), |(_, short)| (*short).into())
}

/// 0 Angle, 1 Acro, 2 Camera.
fn flight_mode(b: &Bridge) -> i32 {
    if b.camera_mode().is_some() { 2 } else { ((b.flags() & bridge::FLAG_MODE_ANGLE) == 0) as i32 }
}

/// Menu languages: English, Spanish, Portuguese (BR), French, German, Simplified Chinese, Japanese, Ukrainian.
const LANG_COUNT: usize = 8;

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
    /// A button that another action has is down since then.
    refused_ms: Option<u64>,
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

const HOTKEYS_FILE: &str = "hotkeys.txt";
const FLIP_BIND_FILE: &str = "flip_bind.txt";
// [Fly/Park, Flip/Spot, Outside/LOS, RTH, Mod Menu]
const HOTKEYS_FKEYS: [i32; 5] = [0x71, 0x72, 0x70, 0x52, 0x7B]; // F2, F3, F1, R, F12
const HOTKEYS_NUMBERS: [i32; 5] = [0x31, 0x33, 0x34, 0x35, 0x32]; // 1, 3, 4, 5, 2 (top-row QWERTY)

struct Hotkeys {
    loaded: bool,
    preset: u8, // 0=F-Keys, 1=Numbers, 2=Custom
    keys: [i32; 5],
}

impl Hotkeys {
    const fn new() -> Self {
        Self {
            loaded: false,
            preset: 0,
            keys: HOTKEYS_FKEYS,
        }
    }

    fn sync_preset(&mut self) {
        self.preset = if self.keys == HOTKEYS_FKEYS {
            0
        } else if self.keys == HOTKEYS_NUMBERS {
            1
        } else {
            2
        };
    }

    fn preset_label(&self) -> &'static str {
        preset_label_for(&self.keys)
    }

    fn is_default_fkeys(&self) -> bool {
        self.keys == HOTKEYS_FKEYS
    }

    fn ensure_loaded(&mut self) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let path = zrox_rt::sys::WidePath::join(&[&zrox_rt::sys::exe_dir()], HOTKEYS_FILE);
        let Some(bytes) = zrox_rt::sys::read_file(&path, 2048) else {
            return;
        };
        let Ok(text) = core::str::from_utf8(&bytes) else {
            return;
        };
        let mut parsed = self.keys;
        let mut preset_hint: Option<&str> = None;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                if key.eq_ignore_ascii_case("preset") {
                    preset_hint = Some(val);
                } else if key.eq_ignore_ascii_case("fly") {
                    if let Some(vk) = parse_vk(val) { parsed[0] = vk; }
                } else if key.eq_ignore_ascii_case("flip") {
                    if let Some(vk) = parse_vk(val) { parsed[1] = vk; }
                } else if key.eq_ignore_ascii_case("view") {
                    if let Some(vk) = parse_vk(val) { parsed[2] = vk; }
                } else if key.eq_ignore_ascii_case("rth") {
                    if let Some(vk) = parse_vk(val) { parsed[3] = vk; }
                } else if key.eq_ignore_ascii_case("menu") {
                    if let Some(vk) = parse_vk(val) { parsed[4] = vk; }
                }
            }
        }
        if parsed == self.keys {
            if let Some(p) = preset_hint {
                if p.eq_ignore_ascii_case("numbers") || p.eq_ignore_ascii_case("numpad") {
                    parsed = HOTKEYS_NUMBERS;
                }
            }
        }
        self.keys = parsed;
        self.sync_preset();
    }

    fn save(&self) {
        let path = zrox_rt::sys::WidePath::join(&[&zrox_rt::sys::exe_dir()], HOTKEYS_FILE);
        let body = format!(
            "# LeonidaFPV quick-action hotkeys\npreset={}\nfly={}\nflip={}\nview={}\nrth={}\nmenu={}\n",
            self.preset_label(),
            vk_name(self.keys[0]),
            vk_name(self.keys[1]),
            vk_name(self.keys[2]),
            vk_name(self.keys[3]),
            vk_name(self.keys[4]),
        );
        let _ = zrox_rt::sys::write_file_atomic(&path, body.as_bytes());
    }
}

fn is_locked_nav_vk(vk: i32) -> bool {
    matches!(
        vk,
        0x09 | 0x0D | 0x20 | 0x21 | 0x22 | 0x25..=0x28 | 0x2E | 0x41 | 0x44 | 0x45 | 0x51
            | 0x53 | 0x57 | 0xDB | 0xDD
    )
}

fn is_bindable_vk(vk: i32) -> bool {
    // Lock menu navigation, directional (W/A/S/D/Arrows), tab-switch (Q/E/Tab/PgUp/PgDn/[/]),
    // Space, Enter, Esc, and Delete keys out of quick-action hotkey binding so they never conflict.
    if vk == 0x1B || is_locked_nav_vk(vk) {
        return false;
    }
    matches!(
        vk,
        0x23 | 0x24 | 0x2D | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6B | 0x6D..=0x87
            | 0xBA..=0xC0 | 0xDC | 0xDE
    )
}

pub(crate) fn preset_label_for(keys: &[i32; 5]) -> &'static str {
    if *keys == HOTKEYS_FKEYS {
        "F-Keys"
    } else if *keys == HOTKEYS_NUMBERS {
        "Numbers"
    } else {
        "Custom"
    }
}

fn vk_name(vk: i32) -> String {
    match vk {
        0x09 => "Tab".into(),
        0x20 => "Space".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x2D => "Ins".into(),
        0x2E => "Del".into(),
        0x30..=0x39 => format!("{}", (vk - 0x30) as u8),
        0x41..=0x5A => format!("{}", (vk as u8) as char),
        0x60..=0x69 => format!("Num {}", vk - 0x60),
        0x6A => "Num *".into(),
        0x6B => "Num +".into(),
        0x6D => "Num -".into(),
        0x6E => "Num .".into(),
        0x6F => "Num /".into(),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        _ => format!("0x{:02X}", vk),
    }
}

fn parse_vk(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return i32::from_str_radix(hex, 16).ok().filter(|&v| is_bindable_vk(v));
    }
    let up = t.to_ascii_uppercase();
    match up.as_str() {
        "TAB" => return Some(0x09),
        "SPACE" => return Some(0x20),
        "PGUP" | "PAGEUP" => return Some(0x21),
        "PGDN" | "PAGEDOWN" => return Some(0x22),
        "END" => return Some(0x23),
        "HOME" => return Some(0x24),
        "LEFT" => return Some(0x25),
        "UP" => return Some(0x26),
        "RIGHT" => return Some(0x27),
        "DOWN" => return Some(0x28),
        "INS" | "INSERT" => return Some(0x2D),
        "DEL" | "DELETE" => return Some(0x2E),
        "NUM *" | "NUM*" => return Some(0x6A),
        "NUM +" | "NUM+" => return Some(0x6B),
        "NUM -" | "NUM-" => return Some(0x6D),
        "NUM ." | "NUM." => return Some(0x6E),
        "NUM /" | "NUM/" => return Some(0x6F),
        ";" => return Some(0xBA),
        "=" => return Some(0xBB),
        "," => return Some(0xBC),
        "-" => return Some(0xBD),
        "." => return Some(0xBE),
        "/" => return Some(0xBF),
        "`" => return Some(0xC0),
        "[" => return Some(0xDB),
        "\\" => return Some(0xDC),
        "]" => return Some(0xDD),
        "'" => return Some(0xDE),
        _ => {}
    }
    if let Some(n) = up.strip_prefix('F').and_then(|r| r.parse::<i32>().ok()) {
        if (1..=24).contains(&n) {
            return Some(0x70 + n - 1);
        }
    }
    if let Some(rest) = up.strip_prefix("NUM").map(|r| r.trim()) {
        if let Ok(n) = rest.parse::<i32>() {
            if (0..=9).contains(&n) {
                return Some(0x60 + n);
            }
        }
    }
    let bytes = up.as_bytes();
    if bytes.len() == 1 {
        let b = bytes[0];
        if b.is_ascii_digit() || b.is_ascii_uppercase() {
            return Some(b as i32);
        }
    }
    None
}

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
        for &a in self.phys_axis.iter() {
            if (0..8).contains(&a) {
                self.claimed[a as usize] = true;
            }
        }
        if self.gimbal_only {
            for &a in rr.stick_axes.iter() {
                if (0..8).contains(&a) {
                    self.claimed[a as usize] = true;
                }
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
                if best_ax >= 0 && best_d > 0.18 {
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
                        self.status_hint = format!("Captured {} ({})", bound_name(rr, 1, best_ax), if self.gimbal_analog { "Slider" } else { "Scroll wheel" });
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
            12 => "Turn dial and hold 2s · Scroll = DJI RC3 wheel, Slider = pot/slider",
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
    /// The recording page of the FLY tab.
    rec_open: bool,
    lang: usize,
    tab: usize,
    sel: [usize; 7],
    radio_sub: usize,
    radio_sel: [usize; 4],
    scroll_top: usize,
    list_hovered: bool,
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
    /// Why a button was refused, shown at the foot of the page for a while.
    bind_note: String,
    bind_note_until: u64,
    flip_since: u64,
    sounds: SoundBank,
    pending_action: Option<MenuAction>,
    spot_edit: Option<(usize, String)>,
    spot_key_was: [bool; 42],
    spot_scroll: usize,
    spot_hover: i32,
    spot_click_id: i32,
    spot_click_until: u64,
    flip_bind_loaded: bool,
    /// Kind, index and flags: the radio's, then the gamepad's.
    flip_bind: [(i32, i32, u32); 2],
    flip_btn_was: bool,
    chev_hover_slot: i32,
    chev_hover_dir: i32,
    about_hover: i32,
    rates_clip: String,
    rates_clip_valid: usize,
    rates_board_hover: i32,
    rates_feedback: String,
    rates_feedback_kind: u8, // 0 info/idle, 1 ok (green), 2 err (red)
    rates_apply_until: u64,
    rates_editing: bool,
    rates_key_was: [bool; 45],
    ctrl_v_was: bool,
    edit_back_rep: RepeatKey,
    edit_del_rep: RepeatKey,
    hotkeys: Hotkeys,
    hotkeys_draft: [i32; 5],
    hotkeys_draft_init: bool,
    hotkeys_dirty: bool,
    hotkeys_hover: i32,
    hotkeys_saved_until: u64,
    hotkey_locked_until: u64,
    hotkey_nav_suppress_until: u64,
    hotkey_wait: Option<usize>,
    hotkey_listen_was: [bool; 256],
    last_wheel_seq: i16,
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
            rec_open: false,
            lang: 0,
            tab: 0,
            sel: [0; 7],
            radio_sub: 0,
            radio_sel: [0; 4],
            scroll_top: 0,
            list_hovered: false,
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
            bind_note: String::new(),
            bind_note_until: 0,
            flip_since: 0,
            sounds: SoundBank::new(),
            pending_action: None,
            spot_edit: None,
            spot_key_was: [false; 42],
            spot_scroll: 0,
            spot_hover: 0,
            spot_click_id: 0,
            spot_click_until: 0,
            flip_bind_loaded: false,
            flip_bind: [(0, -1, 0); 2],
            flip_btn_was: false,
            chev_hover_slot: -1,
            chev_hover_dir: 0,
            about_hover: 0,
            rates_clip: String::new(),
            rates_clip_valid: 0,
            rates_board_hover: 0,
            rates_feedback: String::new(),
            rates_feedback_kind: 0,
            rates_apply_until: 0,
            rates_editing: false,
            rates_key_was: [false; 45],
            ctrl_v_was: false,
            edit_back_rep: RepeatKey::new(),
            edit_del_rep: RepeatKey::new(),
            hotkeys: Hotkeys::new(),
            hotkeys_draft: HOTKEYS_FKEYS,
            hotkeys_draft_init: false,
            hotkeys_dirty: false,
            hotkeys_hover: 0,
            hotkeys_saved_until: 0,
            hotkey_locked_until: 0,
            hotkey_nav_suppress_until: 0,
            hotkey_wait: None,
            hotkey_listen_was: [false; 256],
            last_wheel_seq: 0,
            target_preset: None,
            target_steps: 0,
            values: Vec::new(),
            texts: Vec::new(),
        }
    }

    #[inline]
    fn st(&self) -> usize {
        if self.about_open {
            5
        } else {
            self.tab.min(4)
        }
    }

    fn discard_hotkeys_draft(&mut self) {
        self.hotkeys_draft = self.hotkeys.keys;
        self.hotkeys_dirty = false;
        self.hotkey_wait = None;
        self.hotkey_locked_until = 0;
    }

    fn commit_hotkeys(&mut self, keys: [i32; 5], now: u64) {
        // Flush any stale bit-0 GetAsyncKeyState edges before activating the new Mod Menu key,
        // otherwise switching hk_menu could immediately close the menu on the next tick.
        let _ = vk_edge(keys[4]);
        let _ = vk_edge(VK_1 + 1);
        let _ = vk_edge(VK_F12);
        self.toggle_was = true;
        self.hotkeys_draft = keys;
        self.hotkeys.keys = keys;
        self.hotkeys.sync_preset();
        self.hotkeys.save();
        self.hotkeys_dirty = false;
        self.hotkey_wait = None;
        self.hotkey_locked_until = 0;
        self.hotkeys_saved_until = now.saturating_add(2000);
    }

    fn stop_wizard(&mut self, bridge: Option<&Bridge>) {
        if self.cal.active() {
            self.cal.reset();
            if let Some(b) = bridge {
                b.send_host_cmd_args(10, 0, 0, 0, 0, [0.0; 4]);
            }
        }
        self.aux_wait = None;
        self.discard_hotkeys_draft();
    }

    fn set_tab(&mut self, new_tab: usize, bridge: Option<&Bridge>) {
        self.about_open = false;
        self.rec_open = false;
        self.discard_hotkeys_draft();
        let nt = new_tab.min(4);
        if self.tab != nt {
            if self.tab == 4 {
                self.stop_wizard(bridge);
            }
            self.tab = nt;
            self.scroll_top = 0;
        }
    }

    /// The recording panel on the right keeps the focus while its row is there to belong to.
    fn follow_recording(&mut self, rows: &[RowDef]) {
        if !self.rec_open {
            return;
        }
        match rows.iter().position(|r| matches!(r.target, RowTarget::RecOpen)) {
            Some(i) if self.tab == 0 && !self.about_open => self.sel[0] = i,
            _ => self.rec_open = false,
        }
    }

    fn set_radio_sub(&mut self, new_sub: usize, bridge: Option<&Bridge>) {
        let s = new_sub.min(3);
        self.discard_hotkeys_draft();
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
        self.radar_mode == 0
    }

    pub fn radar_minimap(&self) -> bool {
        false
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

    pub fn is_typing(&self) -> bool {
        self.spot_edit.is_some() || self.rates_editing || self.hotkey_wait.is_some()
    }

    pub fn hotkeys(&mut self) -> [i32; 5] {
        self.hotkeys.ensure_loaded();
        self.hotkeys.keys
    }

    fn ensure_flip_loaded(&mut self) {
        if self.flip_bind_loaded {
            return;
        }
        self.flip_bind_loaded = true;
        let path = zrox_rt::sys::WidePath::join(&[&zrox_rt::sys::exe_dir()], FLIP_BIND_FILE);
        let Some(bytes) = zrox_rt::sys::read_file(&path, 256) else {
            return;
        };
        let Ok(text) = core::str::from_utf8(&bytes) else {
            return;
        };
        for (slot, line) in self.flip_bind.iter_mut().zip(text.lines()) {
            let mut parts = line.trim().split(',');
            let mut next = |or: i32| parts.next().and_then(|p| p.trim().parse::<i32>().ok()).unwrap_or(or);
            *slot = (next(0), next(-1), next(0) as u32);
        }
    }

    fn set_flip_bind(&mut self, b: &Bridge, pad: bool, bind: (i32, i32, u32)) {
        self.ensure_flip_loaded();
        self.flip_bind[pad as usize] = bind;
        self.flip_btn_was = true;
        if pad {
            b.set_pad_flip(if bind.0 == 2 { bind.1 } else { -1 });
        }
        let path = zrox_rt::sys::WidePath::join(&[&zrox_rt::sys::exe_dir()], FLIP_BIND_FILE);
        let mut body = String::new();
        for (kind, index, flags) in self.flip_bind {
            body.push_str(&format!("{kind},{index},{flags}\n"));
        }
        let _ = zrox_rt::sys::write_file_atomic(&path, body.as_bytes());
    }

    /// Every binding of the device that flies, by its number in `aux_wait`: the six switches, then
    /// return home, flip upright, record, zoom in and out, tilt up and down, and the gimbal dial.
    fn bindings(&self, b: &Bridge, rr: &bridge::RawRadio) -> [(i32, i32, u32); 14] {
        let (rec_kind, rec_index) = b.rec_binding();
        core::array::from_fn(|i| match i {
            6 => b.rth_binding(),
            7 => self.flip_bind[rr.pad as usize],
            8 => (rec_kind, rec_index, 2),
            9..=12 => {
                let (kind, index, flags) = b.hold_binding(i - HOLD_SLOT);
                (kind, index, if kind == 1 { flags | ONE_WAY } else { 0 })
            }
            DIAL_SLOT => match b.gimbal_info().0 {
                axis if axis >= 0 && !rr.pad => (1, axis, 0),
                _ => (0, -1, 0),
            },
            _ => (rr.aux_kind[i], rr.aux_index[i], rr.aux_flags[i]),
        })
    }

    /// The line at the foot of the page while a button was just refused, or on a row that shares
    /// its button with another one (bound before that was refused).
    fn bind_help(&self, b: &Bridge, target: Option<RowTarget>, now: u64) -> Option<String> {
        if now < self.bind_note_until {
            return Some(self.bind_note.clone());
        }
        let slot = match target? {
            RowTarget::AuxBind(i) => i,
            RowTarget::RthBind => 6,
            RowTarget::FlipBind => 7,
            RowTarget::RecordBind => 8,
            RowTarget::HoldBind(which) => HOLD_SLOT + which,
            RowTarget::DialBind => DIAL_SLOT,
            _ => return None,
        };
        let rr = b.raw_radio();
        let binds = self.bindings(b, &rr);
        let own = *binds.get(slot)?;
        let other = (0..binds.len()).find(|&i| i != slot && same_press(own, binds[i]))?;
        Some(format!("{} is also used for {}. Unbind one of them (Del or Right-click)", bound_name(&rr, own.0, own.1), BIND_NAMES[other]))
    }

    /// The menu or the player has the controls: a button held now does not flip when they come back.
    pub fn hold_flip_radio(&mut self) {
        self.flip_btn_was = true;
    }

    pub fn poll_flip_radio(&mut self, rr: &bridge::RawRadio) -> bool {
        self.ensure_flip_loaded();
        let (kind, index, flags) = self.flip_bind[rr.pad as usize];
        if kind == 0 || index < 0 || rr.axis_count <= 0 {
            self.flip_btn_was = true;
            return false;
        }
        let inv = (flags & 1) != 0;
        let pressed = if kind == 2 && index < rr.button_count {
            let raw = ((rr.raw_buttons >> (index as u32 & 31)) & 1) != 0;
            inv != raw
        } else if kind == 1 && index < rr.axis_count && index < 8 {
            let v = rr.raw_axes[index as usize];
            if inv { v < -0.25 } else { v > 0.25 }
        } else {
            false
        };
        // Bound twice before the menu refused that: the switch has it, and nothing flips.
        if (0..6).any(|i| same_press((kind, index, flags), (rr.aux_kind[i], rr.aux_index[i], rr.aux_flags[i]))) {
            self.flip_btn_was = true;
            return false;
        }
        // Held for something else too: then it counts once it is let go early (see bind_pressed in the host).
        let now = zrox_rt::sys::now_ms();
        let mut fired = pressed && !self.flip_btn_was;
        if (0..6).any(|i| rr.aux_kind[i] == kind && rr.aux_index[i] == index && rr.aux_flags[i] & 4 != 0) {
            if fired {
                self.flip_since = now;
            }
            fired = !pressed && self.flip_btn_was && self.flip_since != 0 && now.saturating_sub(self.flip_since) < 800;
        }
        if !pressed {
            self.flip_since = 0;
        }
        self.flip_btn_was = pressed;
        fired
    }

    pub fn hotkey_is_default_fkeys(&self) -> bool {
        self.hotkeys.preset == 0
    }

    pub fn hotkey_names(&mut self) -> [String; 5] {
        self.hotkeys.ensure_loaded();
        [
            vk_name(self.hotkeys.keys[0]),
            vk_name(self.hotkeys.keys[1]),
            vk_name(self.hotkeys.keys[2]),
            vk_name(self.hotkeys.keys[3]),
            vk_name(self.hotkeys.keys[4]),
        ]
    }

    pub fn take_action(&mut self) -> Option<MenuAction> {
        self.pending_action.take()
    }

    pub fn tick(&mut self, game: &Game<'_>, bridge: Option<&Bridge>, focused: bool, paused: bool) -> Option<View> {
        let view = self.tick_inner(game, bridge, focused, paused);
        crate::menu_mouse::set_open(self.open && focused && !paused, bridge);
        view
    }

    fn tick_inner(&mut self, game: &Game<'_>, bridge: Option<&Bridge>, focused: bool, paused: bool) -> Option<View> {
        self.hotkeys.ensure_loaded();
        self.ensure_flip_loaded();
        if !self.hotkeys_draft_init {
            self.hotkeys_draft = self.hotkeys.keys;
            self.hotkeys_draft_init = true;
            self.hotkeys_dirty = false;
        }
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

        if paused {
            self.reset_edges();
            return None;
        }

        if !focused {
            self.reset_edges();
            if !self.open {
                return None;
            }
            // Keep the Scaleform menu rendered visually even if Windows focus leaves (e.g. Win / Win+Shift+S),
            // without processing input or capturing the mouse cursor.
            let rows = self.build_rows(bridge);
            if !rows.is_empty() && self.sel[self.st()] >= rows.len() {
                self.sel[self.st()] = rows.len() - 1;
            }
            let cur_sel = if rows.is_empty() {
                -1
            } else {
                self.sel[self.st()].min(rows.len() - 1) as i32
            };
            let caption = if cur_sel >= 0 { rows[cur_sel as usize].caption } else { "" };
            let payload = self.encode_payload(game, bridge, &rows);
            return Some(View {
                rows: payload,
                selected: cur_sel,
                footer: caption.to_string(),
            });
        }

        if self.open && self.hotkey_wait.is_some() {
            let slot = self.hotkey_wait.unwrap();
            let now_hk = game.now_ms();
            if self.about_open || self.tab != 4 || self.radio_sub != 3 || slot >= 5 {
                self.hotkey_wait = None;
                self.hotkey_locked_until = 0;
            } else {
                let esc_down = vk_edge(VK_ESCAPE).0;
                if esc_down && !self.cancel_was {
                    self.hotkey_wait = None;
                    self.hotkey_locked_until = 0;
                    self.cancel_was = true;
                    self.hotkey_nav_suppress_until = now_hk.saturating_add(350);
                    self.sounds.play(game, UiSound::Close);
                } else {
                    self.cancel_was = esc_down;
                    if let Some(m) = crate::menu_mouse::poll(self.open, bridge) {
                        if m.clicked {
                            self.hotkey_wait = None;
                            self.hotkey_locked_until = 0;
                            self.hotkey_nav_suppress_until = now_hk.saturating_add(250);
                            self.sounds.play(game, UiSound::Close);
                            self.reset_edges();
                        }
                    }
                    if self.hotkey_wait.is_some() {
                        for vk in 0x08..=0xFE {
                            let locked = is_locked_nav_vk(vk);
                            if !locked && !is_bindable_vk(vk) {
                                continue;
                            }
                            let down = vk_edge(vk).0;
                            if down && !self.hotkey_listen_was[vk as usize] {
                                if locked {
                                    self.hotkey_listen_was[vk as usize] = true;
                                    self.hotkey_locked_until = now_hk.saturating_add(1600);
                                    self.hotkey_nav_suppress_until = now_hk.saturating_add(350);
                                    self.sounds.play(game, UiSound::Close);
                                    break;
                                }
                                let old = self.hotkeys_draft[slot];
                                if let Some(other) = (0..5).find(|&i| i != slot && self.hotkeys_draft[i] == vk) {
                                    self.hotkeys_draft[other] = old;
                                }
                                self.hotkeys_draft[slot] = vk;
                                self.hotkeys_dirty = self.hotkeys_draft != self.hotkeys.keys;
                                self.hotkeys_saved_until = 0;
                                self.hotkey_wait = None;
                                self.hotkey_locked_until = 0;
                                self.hotkey_nav_suppress_until = now_hk.saturating_add(350);
                                self.sounds.play(game, UiSound::Select);
                                self.reset_edges();
                                self.toggle_was = true;
                                self.accept_was = true;
                                self.cancel_was = true;
                                break;
                            }
                            if !down {
                                self.hotkey_listen_was[vk as usize] = false;
                            }
                        }
                    }
                }
                let rows = self.build_rows(bridge);
                let cur_sel = if rows.is_empty() { -1 } else { self.sel[self.st()].min(rows.len() - 1) as i32 };
                let caption = if self.hotkey_wait.is_some() {
                    if now_hk < self.hotkey_locked_until {
                        "Cannot bind menu / directional keys — press another key (Esc cancels)"
                    } else {
                        "Press any key to bind this action (nav/WASD locked, duplicates swap, Esc cancels)"
                    }
                } else if cur_sel >= 0 {
                    rows[cur_sel as usize].caption
                } else {
                    ""
                };
                let payload = self.encode_payload(game, bridge, &rows);
                return Some(View {
                    rows: payload,
                    selected: cur_sel,
                    footer: caption.to_string(),
                });
            }
        }

        let hk_menu = self.hotkeys.keys[4];
        let (mk_h, mk_t) = if self.spot_edit.is_some() || self.rates_editing || self.aux_wait.is_some() {
            (false, false)
        } else {
            vk_edge(hk_menu)
        };
        // In default F-Keys preset, top-row '2' also toggles the Mod Menu cleanly.
        let (k2_h, k2_t) = if self.spot_edit.is_some()
            || self.rates_editing
            || self.aux_wait.is_some()
            || !self.hotkeys.is_default_fkeys()
        {
            (false, false)
        } else {
            vk_edge(VK_1 + 1)
        };
        let toggle_down = mk_h || k2_h;
        let toggled = (toggle_down && !self.toggle_was) || (!toggle_down && !self.toggle_was && (mk_t || k2_t));
        self.toggle_was = toggle_down;

        if toggled {
            self.open = !self.open;
            if self.open {
                self.sounds.play(game, UiSound::Open);
                if let Some(b) = bridge {
                    self.stick_mode = b.raw_radio().stick_mode;
                }
                if !self.auto_cal_prompted {
                    if let Some(b) = bridge {
                        let (rc_src, rc_needs_setup, _, _, _) = b.rc_live();
                        let rr = b.raw_radio();
                        let rc_conn = if rr.radio_only {
                            rc_src == 1 || (rc_src == 4 && rr.axis_count > 0)
                        } else {
                            rc_src == 1 || rc_src == 2 || (rc_src == 4 && rr.axis_count > 0)
                        };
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
        // Inline keyboard typing when renaming a Saved FPV spot.
        if self.spot_edit.is_some() {
            const TYPE_KEYS: [(i32, char); 40] = [
                (VK_RETURN, '\n'),
                (VK_ESCAPE, '\x1b'),
                (VK_SPACE, ' '),
                (VK_OEM_MINUS, '-'),
                (0x30, '0'), (0x31, '1'), (0x32, '2'), (0x33, '3'), (0x34, '4'),
                (0x35, '5'), (0x36, '6'), (0x37, '7'), (0x38, '8'), (0x39, '9'),
                (0x41, 'A'), (0x42, 'B'), (0x43, 'C'), (0x44, 'D'), (0x45, 'E'),
                (0x46, 'F'), (0x47, 'G'), (0x48, 'H'), (0x49, 'I'), (0x4A, 'J'),
                (0x4B, 'K'), (0x4C, 'L'), (0x4D, 'M'), (0x4E, 'N'), (0x4F, 'O'),
                (0x50, 'P'), (0x51, 'Q'), (0x52, 'R'), (0x53, 'S'), (0x54, 'T'),
                (0x55, 'U'), (0x56, 'V'), (0x57, 'W'), (0x58, 'X'), (0x59, 'Y'),
                (0x5A, 'Z'),
            ];
            let mut commit_edit = false;
            let mut cancel_edit = false;
            for (ki, &(vk, ch)) in TYPE_KEYS.iter().enumerate() {
                let (h, t) = vk_edge(vk);
                let fire = (h && !self.spot_key_was[ki]) || (!h && !self.spot_key_was[ki] && t);
                self.spot_key_was[ki] = h;
                if !fire {
                    continue;
                }
                match ch {
                    '\n' => {
                        commit_edit = true;
                        break;
                    }
                    '\x1b' => {
                        cancel_edit = true;
                        break;
                    }
                    c => {
                        if let Some((_, ref mut buf)) = self.spot_edit {
                            if buf.len() < 24 {
                                buf.push(c);
                                self.sounds.play(game, UiSound::Nav);
                            }
                        }
                    }
                }
            }
            if !commit_edit && !cancel_edit {
                let back_down = vk_edge(VK_BACK).0 || vk_edge(VK_DELETE).0;
                if self.edit_back_rep.poll(back_down, now) {
                    if let Some((_, ref mut buf)) = self.spot_edit {
                        if buf.pop().is_some() {
                            self.sounds.play(game, UiSound::Step);
                        }
                    }
                }
            }
            if commit_edit || cancel_edit {
                if commit_edit {
                    if let Some((idx, buf)) = self.spot_edit.take() {
                        if !buf.trim().is_empty() {
                            self.pending_action = Some(MenuAction::RenameSpotTo(idx, buf));
                        }
                        self.sounds.play(game, UiSound::Select);
                    }
                } else {
                    self.spot_edit = None;
                    self.sounds.play(game, UiSound::Close);
                }
                self.reset_edges();
                self.cancel_was = true;
                self.accept_was = true;
                let rows = self.build_rows(bridge);
                let cur_sel = if rows.is_empty() { -1 } else { self.sel[self.st()].min(rows.len() - 1) as i32 };
                let caption = if cur_sel >= 0 { rows[cur_sel as usize].caption } else { "" };
                let payload = self.encode_payload(game, bridge, &rows);
                return Some(View {
                    rows: payload,
                    selected: cur_sel,
                    footer: caption.to_string(),
                });
            } else {
                // Only commit rename on clicking the Check icon (not on clicking the input box or elsewhere).
                self.spot_hover = 0;
                if let Some(m) = crate::menu_mouse::poll(self.open, bridge) {
                    if let Some((edit_idx, _)) = self.spot_edit {
                        let total_spots = crate::spots::count();
                        let max_scroll = total_spots.saturating_sub(6);
                        if self.spot_scroll > max_scroll {
                            self.spot_scroll = max_scroll;
                        }
                        if edit_idx >= self.spot_scroll && edit_idx < self.spot_scroll + 6 {
                            let slot = edit_idx - self.spot_scroll;
                            let sy = 442.0 + (slot as f32) * 72.0;
                            let on_check = (1526.0..=1564.0).contains(&m.sx) && (sy + 8.0..=sy + 54.0).contains(&m.sy);
                            if on_check {
                                self.spot_hover = 10 + (slot as i32) * 3 + 1;
                            }
                            if m.clicked && on_check {
                                if let Some((idx, buf)) = self.spot_edit.take() {
                                    if !buf.trim().is_empty() {
                                        self.pending_action = Some(MenuAction::RenameSpotTo(idx, buf));
                                    }
                                    self.sounds.play(game, UiSound::Select);
                                }
                                self.reset_edges();
                            }
                        }
                    }
                }
                let rows = self.build_rows(bridge);
                let cur_sel = if rows.is_empty() { -1 } else { self.sel[self.st()].min(rows.len() - 1) as i32 };
                let caption = "Type a new spot name — Enter or Check to save, Esc to cancel";
                let payload = self.encode_payload(game, bridge, &rows);
                return Some(View {
                    rows: payload,
                    selected: cur_sel,
                    footer: caption.to_string(),
                });
            }
        }
        if self.rates_editing {
            if self.about_open || self.tab != 4 || self.radio_sub != 3 {
                self.rates_editing = false;
            } else {
                self.poll_rates_editor(game, now);
                let ctrl_v_now = poll_vk(VK_CONTROL).0 && poll_vk(VK_V).0;
                if ctrl_v_now && !self.ctrl_v_was {
                    self.load_rates_from_clipboard();
                    self.sounds.play(game, UiSound::Step);
                }
                self.ctrl_v_was = ctrl_v_now;
                if let Some(m) = crate::menu_mouse::poll(self.open, bridge) {
                    self.rates_board_hover = 0;
                    if (758.0..=802.0).contains(&m.sy) {
                        if (969.0..=1195.0).contains(&m.sx) {
                            self.rates_board_hover = 1;
                            if m.clicked {
                                self.input_dev = "kb";
                                self.load_rates_from_clipboard();
                                self.sounds.play(game, UiSound::Step);
                            }
                        } else if (1207.0..=1465.0).contains(&m.sx) {
                            self.rates_board_hover = 2;
                            if m.clicked {
                                self.input_dev = "kb";
                                self.rates_editing = false;
                                self.apply_pasted_rates(bridge, now);
                                self.sounds.play(game, UiSound::Select);
                            }
                        } else if (1477.0..=1624.0).contains(&m.sx) {
                            self.rates_board_hover = 3;
                            if m.clicked {
                                self.input_dev = "kb";
                                self.rates_clip.clear();
                                self.rates_clip_valid = 0;
                                self.rates_feedback.clear();
                                self.rates_feedback_kind = 0;
                                self.rates_apply_until = 0;
                                self.sounds.play(game, UiSound::Step);
                            }
                        }
                    } else if m.clicked && !((969.0..=1624.0).contains(&m.sx) && (430.0..=682.0).contains(&m.sy)) {
                        self.rates_editing = false;
                        self.reset_edges();
                    }
                }
                if self.rates_editing {
                    let rows = self.build_rows(bridge);
                    let cur_sel = if rows.is_empty() { -1 } else { self.sel[self.st()].min(rows.len() - 1) as i32 };
                    let caption = "Editing Betaflight CLI rates — type or Ctrl+V to paste, Esc to finish";
                    let payload = self.encode_payload(game, bridge, &rows);
                    return Some(View {
                        rows: payload,
                        selected: cur_sel,
                        footer: caption.to_string(),
                    });
                }
            }
        }
        if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.active() {
            if let Some(b) = bridge {
                let rr = b.raw_radio();
                let prev_stage = self.cal.stage;
                if self.cal.step(&rr, now) {
                    self.sounds.play(game, UiSound::Step);
                }
                if prev_stage != 11 && self.cal.stage == 11 {
                    self.sel[4] = (self.cal.mode_preview.saturating_sub(1) as usize).min(3);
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
            } else {
                let esc_down = vk_edge(VK_ESCAPE).0;
                if esc_down && !self.cancel_was {
                    self.aux_wait = None;
                    self.cancel_was = true;
                    self.hotkey_nav_suppress_until = now.saturating_add(350);
                    self.sounds.play(game, UiSound::Close);
                } else {
                    self.cancel_was = esc_down;
                    if let Some(m) = crate::menu_mouse::poll(self.open, bridge) {
                        if m.clicked {
                            self.aux_wait = None;
                            self.hotkey_nav_suppress_until = now.saturating_add(250);
                            self.sounds.play(game, UiSound::Close);
                            self.reset_edges();
                        }
                    }
                    let binds = bridge.map(|b| self.bindings(b, &b.raw_radio())).unwrap_or_default();
                    if let Some(wait) = self.aux_wait.as_mut() {
                        if let Some(b) = bridge {
                            let rr = b.raw_radio();
                            // The press that opened this counts again once it is let go.
                            if now.saturating_sub(wait.started_ms) < 150 {
                                wait.base_btns |= rr.raw_buttons;
                            } else {
                                wait.base_btns &= rr.raw_buttons;
                            }
                            let pressed_bits = rr.raw_buttons & !wait.base_btns;
                            let mut bound_kind = 0i32;
                            let mut bound_idx = -1i32;
                            let mut bound_f = [0.0f32; 4];
                            let mut bound_flags = 0u32;
                            let max_b = if wait.aux_idx == DIAL_SLOT { 0 } else { rr.button_count.clamp(0, 32) as usize };
                            for i in 0..max_b {
                                if ((pressed_bits >> i) & 1) != 0 {
                                    bound_kind = 2;
                                    bound_idx = i as i32;
                                    // Arm / Disarm button defaults to Hold (~0.8 s, like DJI RC3 Start/Stop);
                                    // other push buttons default to tap Toggle.
                                    bound_flags = if wait.aux_idx == 0 && !rr.pad { 4 } else { 2 };
                                    bound_f = [1.0, -1.0, 0.0, 0.0];
                                    break;
                                }
                            }
                            if bound_kind == 0 {
                                let max_a = rr.axis_count.clamp(0, 8) as usize;
                                let mut best_d = 0.0f32;
                                // A gamepad's first four are the sticks, which fly; its triggers can be bound.
                                for i in if rr.pad { 4 } else { 0 }..max_a {
                                    if !rr.pad && rr.stick_axes.contains(&(i as i32)) {
                                        continue; // it flies
                                    }
                                    let d = (rr.raw_axes[i] - wait.base_axes[i]).abs();
                                    if d > 0.45 && d > best_d {
                                        best_d = d;
                                        bound_kind = 1;
                                        bound_idx = i as i32;
                                        bound_flags = match wait.aux_idx {
                                            9..=12 => ONE_WAY | (!rr.pad && rr.raw_axes[i] < wait.base_axes[i]) as u32,
                                            _ => 0, // switch hold by default
                                        };
                                        bound_f = [rr.raw_axes[i], wait.base_axes[i], 0.0, 0.0];
                                    }
                                }
                            }
                            // A button does one thing, or one on a press and one on a hold. Taken: say by
                            // what and keep the old binding. Held on, it can still be a switch's hold.
                            let taken = |flags: u32| {
                                (0..binds.len()).find(|&i| i != wait.aux_idx && same_press((bound_kind, bound_idx, flags), binds[i]))
                            };
                            let mut give_up = false;
                            if let Some(other) = taken(bound_flags).filter(|_| bound_kind != 0) {
                                let hold_free = bound_kind == 2 && wait.aux_idx < 6 && taken(4).is_none();
                                let since = *wait.refused_ms.get_or_insert(now);
                                self.bind_note = format!(
                                    "{} is already used for {}. Unbind it there first{}",
                                    bound_name(&rr, bound_kind, bound_idx),
                                    BIND_NAMES[other],
                                    if hold_free { ", or keep holding it to use a hold here" } else { " to use it here" },
                                );
                                self.bind_note_until = now.saturating_add(8000);
                                if hold_free && now.saturating_sub(since) >= 800 {
                                    bound_flags = 4;
                                    self.bind_note_until = 0;
                                } else {
                                    give_up = !hold_free;
                                    bound_kind = 0;
                                }
                            } else if bound_kind == 0 && wait.refused_ms.is_some() {
                                give_up = true;
                            }
                            if give_up {
                                self.aux_wait = None;
                                self.hotkey_nav_suppress_until = now.saturating_add(350);
                                self.reset_edges();
                                self.toggle_was = true;
                                self.accept_was = true;
                                self.cancel_was = true;
                                self.sounds.play(game, UiSound::Close);
                            } else if bound_kind != 0 {
                                let aux_idx = wait.aux_idx;
                                self.aux_wait = None;
                                self.bind_note_until = 0;
                                self.hotkey_nav_suppress_until = now.saturating_add(350);
                                self.reset_edges();
                                self.toggle_was = true;
                                self.accept_was = true;
                                self.cancel_was = true;
                                if aux_idx == 6 {
                                    b.bind_rth(bound_kind, bound_idx, bound_flags);
                                } else if aux_idx == 8 {
                                    b.bind_recording(bound_kind, bound_idx, bound_flags);
                                } else if aux_idx == DIAL_SLOT {
                                    b.bind_dial(bound_idx);
                                } else if aux_idx >= HOLD_SLOT {
                                    b.bind_hold(aux_idx - HOLD_SLOT, bound_kind, bound_idx, bound_flags & 1);
                                } else if aux_idx == 7 {
                                    self.set_flip_bind(b, rr.pad, (bound_kind, bound_idx, bound_flags));
                                } else {
                                    b.send_host_cmd_args(12, aux_idx as i32, bound_kind, bound_idx, bound_flags, bound_f);
                                }
                                self.sounds.play(game, UiSound::Select);
                            }
                        }
                    }
                }
                let rows = self.build_rows(bridge);
                let cur_sel = if rows.is_empty() { -1 } else { self.sel[self.st()].min(rows.len() - 1) as i32 };
                let note = (now < self.bind_note_until).then(|| self.bind_note.clone());
                let caption = if self.aux_wait.is_some() {
                    "Flip a switch or press a button on your controller (Esc or Click cancels)"
                } else if cur_sel >= 0 {
                    rows[cur_sel as usize].caption
                } else {
                    ""
                };
                let payload = self.encode_payload(game, bridge, &rows);
                return Some(View {
                    rows: payload,
                    selected: cur_sel,
                    footer: note.unwrap_or_else(|| caption.to_string()),
                });
            }
        }
        let nav_kb_ready = now >= self.hotkey_nav_suppress_until;
        let pad_allowed = nav_kb_ready && now >= self.kb_suppress_pad_until;
        let pad_btns = if pad_allowed { crate::pad_block::buttons() } else { 0 };
        let (lx, ly) = if pad_allowed { crate::pad_block::left_stick() } else { (0.0, 0.0) };
        if pad_allowed && (pad_btns != 0 || lx.abs() > 0.35 || ly.abs() > 0.35) {
            self.input_dev = crate::pad_block::pad_family();
        }

        let (esc_h, esc_t) = vk_edge(VK_ESCAPE);
        let kb_cancel = esc_h;
        let kb_cancel_tap = esc_t;
        if kb_cancel || kb_cancel_tap {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_cancel = !kb_cancel
            && pad_allowed
            && ((pad_btns & crate::pad_block::BTN_B) != 0);
        let cancel_down = kb_cancel || pad_cancel;
        let canceled = (cancel_down && !self.cancel_was) || (!cancel_down && !self.cancel_was && kb_cancel_tap);
        self.cancel_was = cancel_down;
        if pad_cancel {
            self.input_dev = crate::pad_block::pad_family();
        } else if kb_cancel || kb_cancel_tap {
            self.input_dev = "kb";
        }
        if canceled {
            if self.about_open {
                self.about_open = false;
                self.sounds.play(game, UiSound::Tab);
            } else if self.rec_open {
                self.rec_open = false;
                self.sounds.play(game, UiSound::Tab);
            } else {
                self.sounds.play(game, UiSound::Close);
                self.open = false;
                self.close_guard = 8;
                self.stop_wizard(bridge);
                return None;
            }
        }

        // Direct 1, 3, 4, 5 tab selection ('2' is reserved as Mod Menu toggle; skip any key bound to Mod Menu).
        for i in 0..5 {
            let vk_tab = VK_1 + i as i32;
            if i == 1 || vk_tab == hk_menu {
                continue;
            }
            let (down, tap) = if nav_kb_ready { vk_edge(vk_tab) } else { (false, false) };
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
        let (shift_h, _) = if nav_kb_ready { vk_edge(VK_SHIFT) } else { (false, false) };
        let (tab_h, tab_t) = if nav_kb_ready { vk_edge(VK_TAB) } else { (false, false) };
        let (q_h, q_t) = if nav_kb_ready { vk_edge(VK_Q) } else { (false, false) };
        let (pu_h, pu_t) = if nav_kb_ready { vk_edge(VK_PRIOR) } else { (false, false) };
        let kb_prev = q_h || pu_h || (shift_h && tab_h);
        let prev_tap = q_t || pu_t || (shift_h && tab_t);
        if kb_prev || prev_tap {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_prev = !kb_prev
            && nav_kb_ready
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_LB) != 0);
        let prev_down = kb_prev || pad_prev;
        if (prev_down && !self.tab_prev_was) || (!prev_down && !self.tab_prev_was && prev_tap) {
            let next_t = if self.about_open { self.tab } else { (self.tab + 4) % 5 };
            self.set_tab(next_t, bridge);
            self.input_dev = if pad_prev { crate::pad_block::pad_family() } else { "kb" };
            self.sounds.play(game, UiSound::Tab);
        }
        self.tab_prev_was = prev_down;

        let (e_h, e_t) = if nav_kb_ready { vk_edge(VK_E) } else { (false, false) };
        let (pd_h, pd_t) = if nav_kb_ready { vk_edge(VK_NEXT) } else { (false, false) };
        let kb_next = e_h || pd_h || (!shift_h && tab_h);
        let next_tap = e_t || pd_t || (!shift_h && tab_t);
        if kb_next || next_tap {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_next = !kb_next
            && nav_kb_ready
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_RB) != 0);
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
        let (sp_h, sp_t) = if nav_kb_ready { vk_edge(VK_OEM_4) } else { (false, false) };
        let sp_down = sp_h;
        if !rad_sub_locked && self.tab == 4 && ((sp_down && !self.sub_prev_was) || (!sp_down && !self.sub_prev_was && sp_t)) {
            self.kb_suppress_pad_until = now + 250;
            self.set_radio_sub((self.radio_sub + 3) % 4, bridge);
            self.input_dev = "kb";
            self.sounds.play(game, UiSound::Tab);
        }
        self.sub_prev_was = sp_down;

        let (sn_h, sn_t) = if nav_kb_ready { vk_edge(VK_OEM_6) } else { (false, false) };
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
        self.follow_recording(&rows);
        let (rows, nav) = match bridge {
            Some(b) if self.rec_open => (Self::recording_rows(b), 6),
            _ => (rows, self.st()),
        };
        if !rows.is_empty() && self.sel[nav] >= rows.len() {
            self.sel[nav] = rows.len() - 1;
        }

        let (up_h, up_t) = if nav_kb_ready { vk_edge(VK_UP) } else { (false, false) };
        let (w_h, w_t) = if nav_kb_ready { vk_edge(VK_W) } else { (false, false) };
        let kb_up = up_h || w_h || up_t || w_t;
        if kb_up {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_up = !kb_up
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_UP) != 0
                || ly > 0.45);
        if self.up.poll(kb_up || pad_up, now) {
            if pad_up {
                self.input_dev = crate::pad_block::pad_family();
            } else {
                self.input_dev = "kb";
            }
            if !rows.is_empty() {
                self.sel[nav] = if self.sel[nav] == 0 {
                    rows.len() - 1
                } else {
                    self.sel[nav] - 1
                };
                if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11 && self.sel[4] < 4 {
                    self.cal.mode_preview = (self.sel[4] + 1) as u8;
                }
                self.sounds.play(game, UiSound::Nav);
            }
        }

        let (dn_h, dn_t) = if nav_kb_ready { vk_edge(VK_DOWN) } else { (false, false) };
        let (s_h, s_t) = if nav_kb_ready { vk_edge(VK_S) } else { (false, false) };
        let kb_down = dn_h || s_h || dn_t || s_t;
        if kb_down {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_down = !kb_down
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_DOWN) != 0
                || ly < -0.45);
        if self.down.poll(kb_down || pad_down, now) {
            if pad_down {
                self.input_dev = crate::pad_block::pad_family();
            } else {
                self.input_dev = "kb";
            }
            if !rows.is_empty() {
                self.sel[nav] = (self.sel[nav] + 1) % rows.len();
                if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11 && self.sel[4] < 4 {
                    self.cal.mode_preview = (self.sel[4] + 1) as u8;
                }
                self.sounds.play(game, UiSound::Nav);
            }
        }

        let (lt_h, lt_t) = if nav_kb_ready { vk_edge(VK_LEFT) } else { (false, false) };
        let (a_h, a_t) = if nav_kb_ready { vk_edge(VK_A) } else { (false, false) };
        let kb_left = lt_h || a_h || lt_t || a_t;
        if kb_left {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_left = !kb_left
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_LEFT) != 0
                || lx < -0.45);
        if self.left.poll(kb_left || pad_left, now) {
            self.input_dev = if pad_left { crate::pad_block::pad_family() } else { "kb" };
            if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11 && rows.len() == 6 {
                self.sel[4] ^= 1;
                if self.sel[4] < 4 {
                    self.cal.mode_preview = (self.sel[4] + 1) as u8;
                }
                self.sounds.play(game, UiSound::Nav);
            } else if let Some(r) = rows.get(self.sel[nav]) {
                self.apply_delta(bridge, r.target, -1);
                if matches!(r.target, RowTarget::CameraTilt) {
                    self.left.hurry(now);
                }
                self.sounds.play(game, UiSound::Step);
            }
        }

        let (rt_h, rt_t) = if nav_kb_ready { vk_edge(VK_RIGHT) } else { (false, false) };
        let (d_h, d_t) = if nav_kb_ready { vk_edge(VK_D) } else { (false, false) };
        let kb_right = rt_h || d_h || rt_t || d_t;
        if kb_right {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_right = !kb_right
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_DPAD_RIGHT) != 0
                || lx > 0.45);
        if self.right.poll(kb_right || pad_right, now) {
            self.input_dev = if pad_right { crate::pad_block::pad_family() } else { "kb" };
            if !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11 && rows.len() == 6 {
                self.sel[4] ^= 1;
                if self.sel[4] < 4 {
                    self.cal.mode_preview = (self.sel[4] + 1) as u8;
                }
                self.sounds.play(game, UiSound::Nav);
            } else if let Some(r) = rows.get(self.sel[nav]) {
                self.apply_delta(bridge, r.target, 1);
                if matches!(r.target, RowTarget::CameraTilt) {
                    self.right.hurry(now);
                }
                self.sounds.play(game, UiSound::Step);
            }
        }

        let (ret_h, ret_t) = if nav_kb_ready { vk_edge(VK_RETURN) } else { (false, false) };
        let (spc_h, spc_t) = if nav_kb_ready { vk_edge(VK_SPACE) } else { (false, false) };
        let kb_accept = ret_h || spc_h;
        if kb_accept || ret_t || spc_t {
            self.kb_suppress_pad_until = now + 250;
        }
        let pad_accept = !kb_accept
            && now >= self.kb_suppress_pad_until
            && ((pad_btns & crate::pad_block::BTN_A) != 0);
        let accept_down = kb_accept || pad_accept;
        let accepted = (accept_down && !self.accept_was) || (!accept_down && !self.accept_was && (ret_t || spc_t));
        self.accept_was = accept_down;
        if accepted {
            self.input_dev = if pad_accept { crate::pad_block::pad_family() } else { "kb" };
            if let Some(r) = rows.get(self.sel[nav]) {
                self.activate(bridge, r.target, now);
                self.sounds.play(game, UiSound::Select);
            }
            if !self.open {
                return None;
            }
        }

        let rows = self.build_rows(bridge);
        self.follow_recording(&rows);
        let (del_h, del_t) = vk_edge(VK_DELETE);
        let del_fire = (del_h && !self.del_was) || (!del_h && !self.del_was && del_t);
        self.del_was = del_h;
        if del_fire && !self.about_open && self.tab == 4 && self.radio_sub == 2 {
            if let Some(r) = rows.get(self.sel[self.st()]) {
                self.clear_binding(game, bridge, r.target);
            }
        }

        // Real OS cursor hover & click support matching MenuPanel.hx's exact layout in 1920x1080 space.
        self.list_hovered = false;
        self.hotkeys_hover = 0;
        let mut wheel_scrolled = false;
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

            self.spot_hover = 0;
            self.chev_hover_slot = -1;
            self.chev_hover_dir = 0;
            self.about_hover = 0;
            self.rates_board_hover = 0;
            if self.rates_apply_until != 0 && now >= self.rates_apply_until {
                self.rates_apply_until = 0;
                if let Some(b) = bridge {
                    let st = b.live_rates().status;
                    if !st.is_empty() {
                        let ok = st.to_ascii_lowercase().contains("pasted")
                            || st.to_ascii_lowercase().contains("applied")
                            || st.to_ascii_lowercase().contains("ok");
                        self.rates_feedback = st;
                        self.rates_feedback_kind = if ok { 1 } else { 2 };
                    }
                }
            }
            let rates_ui_focused = !self.about_open
                && self.tab == 4
                && self.radio_sub == 3
                && matches!(rows.get(self.sel[4]).map(|r| r.target), Some(RowTarget::PasteRatesFocus));
            if !rates_ui_focused {
                self.rates_editing = false;
            }
            let ctrl_v_now = rates_ui_focused && poll_vk(VK_CONTROL).0 && poll_vk(VK_V).0;
            if ctrl_v_now && !self.ctrl_v_was {
                self.load_rates_from_clipboard();
                self.sounds.play(game, UiSound::Step);
            }
            self.ctrl_v_was = ctrl_v_now;
            if rates_ui_focused {
                if (969.0..=1624.0).contains(&m.sx) && (430.0..=682.0).contains(&m.sy) {
                    self.rates_board_hover = 4;
                    if m.clicked {
                        self.input_dev = "kb";
                        self.rates_editing = true;
                        self.rates_key_was = [false; 45];
                        self.sounds.play(game, UiSound::Step);
                    }
                } else if m.clicked && !(758.0..=802.0).contains(&m.sy) {
                    self.rates_editing = false;
                }
            }
            if rates_ui_focused && (758.0..=802.0).contains(&m.sy) {
                if (969.0..=1195.0).contains(&m.sx) {
                    self.rates_board_hover = 1;
                    if m.clicked {
                        self.input_dev = "kb";
                        self.load_rates_from_clipboard();
                        self.sounds.play(game, UiSound::Step);
                    }
                } else if (1207.0..=1465.0).contains(&m.sx) {
                    self.rates_board_hover = 2;
                    if m.clicked {
                        self.input_dev = "kb";
                        self.rates_editing = false;
                        self.apply_pasted_rates(bridge, now);
                        self.sounds.play(game, UiSound::Select);
                    }
                } else if (1477.0..=1624.0).contains(&m.sx) {
                    self.rates_board_hover = 3;
                    if m.clicked {
                        self.input_dev = "kb";
                        self.rates_clip.clear();
                        self.rates_clip_valid = 0;
                        self.rates_feedback.clear();
                        self.rates_feedback_kind = 0;
                        self.rates_apply_until = 0;
                        self.sounds.play(game, UiSound::Step);
                    }
                }
            }
            let hotkeys_ui_focused = !self.about_open
                && self.tab == 4
                && self.radio_sub == 3
                && matches!(rows.get(self.sel[4]).map(|r| r.target), Some(RowTarget::OpenHotkeys));
            if !hotkeys_ui_focused && (self.hotkeys_dirty || self.hotkey_wait.is_some()) {
                self.discard_hotkeys_draft();
            }
            if hotkeys_ui_focused && (969.0..=1624.0).contains(&m.sx) {
                // Top-right preset pills: F-KEYS (10) / NUMBERS (11) / CUSTOM (indicator) at y = 346..384
                if (346.0..=384.0).contains(&m.sy) {
                    if (1326.0..=1416.0).contains(&m.sx) {
                        self.hotkeys_hover = 10;
                        if m.clicked {
                            self.input_dev = "kb";
                            self.hotkeys_draft = HOTKEYS_FKEYS;
                            self.hotkeys_dirty = self.hotkeys_draft != self.hotkeys.keys;
                            self.hotkeys_saved_until = 0;
                            self.hotkey_wait = None;
                            self.sounds.play(game, UiSound::Step);
                        }
                    } else if (1424.0..=1524.0).contains(&m.sx) {
                        self.hotkeys_hover = 11;
                        if m.clicked {
                            self.input_dev = "kb";
                            self.hotkeys_draft = HOTKEYS_NUMBERS;
                            self.hotkeys_dirty = self.hotkeys_draft != self.hotkeys.keys;
                            self.hotkeys_saved_until = 0;
                            self.hotkey_wait = None;
                            self.sounds.play(game, UiSound::Step);
                        }
                    }
                } else if (756.0..=804.0).contains(&m.sy) {
                    // Bottom SAVE (20) / DEFAULT (21) buttons
                    if (969.0..=1360.0).contains(&m.sx) {
                        self.hotkeys_hover = 20;
                        if m.clicked {
                            self.input_dev = "kb";
                            self.commit_hotkeys(self.hotkeys_draft, now);
                            self.sounds.play(game, UiSound::Select);
                        }
                    } else if (1372.0..=1624.0).contains(&m.sx) {
                        self.hotkeys_hover = 21;
                        if m.clicked {
                            self.input_dev = "kb";
                            self.hotkey_wait = None;
                            self.hotkeys_draft = HOTKEYS_FKEYS;
                            self.hotkeys_dirty = self.hotkeys_draft != self.hotkeys.keys;
                            self.hotkeys_saved_until = 0;
                            self.sounds.play(game, UiSound::Step);
                        }
                    }
                } else {
                    for k in 0..5usize {
                        let cy = 432.0 + (k as f32) * 62.0;
                        if (cy..=cy + 54.0).contains(&m.sy) {
                            self.hotkeys_hover = (k + 1) as i32;
                            if m.clicked {
                                self.input_dev = "kb";
                                self.activate(bridge, RowTarget::HotkeyBind(k), now);
                                self.sounds.play(game, UiSound::Select);
                            } else if m.rclicked {
                                self.input_dev = "kb";
                                self.clear_binding(game, bridge, RowTarget::HotkeyBind(k));
                            }
                            break;
                        }
                    }
                }
            }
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
            let vis_cnt = rows.len().min(max_vis);
            if !self.about_open && !cal_card_mode && !cal_mode_pick && vis_cnt > 0 {
                let list_bottom = top + (vis_cnt as f32) * (rh + gap) - gap;
                if (292.0..=886.0).contains(&m.sx) && (top..=list_bottom).contains(&m.sy) {
                    self.list_hovered = true;
                }
            }
            // Mouse-wheel scrolling on lists & Saved FPV spots (forwarded from ui.c WM_MOUSEWHEEL via bridge)
            if let Some(b) = bridge {
                let wseq = b.raw_radio().wheel_seq;
                let wdelta = wseq.wrapping_sub(self.last_wheel_seq);
                self.last_wheel_seq = wseq;
                let spots_pane = !self.about_open
                    && self.tab == 0
                    && matches!(rows.get(self.sel[0]).map(|r| r.target), Some(RowTarget::ToggleSpot))
                    && m.sx >= 969.0;
                if wdelta != 0 && spots_pane {
                    let total = crate::spots::count();
                    let max_scroll = total.saturating_sub(6);
                    let step = if wdelta > 0 { -1isize } else { 1isize };
                    let next = (self.spot_scroll as isize + step).clamp(0, max_scroll as isize) as usize;
                    if next != self.spot_scroll {
                        self.spot_scroll = next;
                        self.sounds.play(game, UiSound::Nav);
                    }
                } else if wdelta != 0 && !self.rec_open && !rows.is_empty() && !self.about_open && !cal_card_mode && !cal_mode_pick && !self.rates_editing {
                    let st = self.st();
                    let step = if wdelta > 0 { -1isize } else { 1isize };
                    if rows.len() > max_vis {
                        let max_top = rows.len() - max_vis;
                        let next_top = (self.scroll_top as isize + step).clamp(0, max_top as isize) as usize;
                        if next_top != self.scroll_top {
                            self.scroll_top = next_top;
                            wheel_scrolled = true;
                            self.sounds.play(game, UiSound::Nav);
                        }
                        if self.list_hovered {
                            let rel = (m.sy - top).max(0.0) / (rh + gap);
                            let slot = (rel as isize).clamp(0, (max_vis - 1) as isize) as usize;
                            self.sel[st] = (self.scroll_top + slot).min(rows.len() - 1);
                        } else {
                            let hi = (self.scroll_top + max_vis - 1).min(rows.len() - 1);
                            self.sel[st] = self.sel[st].clamp(self.scroll_top, hi);
                        }
                    } else {
                        let next = (self.sel[st] as isize + step).clamp(0, rows.len().saturating_sub(1) as isize) as usize;
                        if next != self.sel[st] {
                            self.sel[st] = next;
                            self.sounds.play(game, UiSound::Nav);
                        }
                    }
                }
            }
            if self.about_open {
                if (1173.0..=1600.0).contains(&m.sx) && (586.0..=622.0).contains(&m.sy) {
                    self.about_hover = 1;
                    if m.clicked {
                        self.input_dev = "kb";
                        if let Some(b) = bridge {
                            b.send_host_cmd_args(21, 0, 0, 0, 0, [0.0; 4]);
                        }
                        self.sounds.play(game, UiSound::Select);
                    }
                } else if (758.0..=816.0).contains(&m.sy) {
                    for k in 0..5usize {
                        let tx = 969.0 + (k as f32) * (121.4 + 12.0);
                        if m.sx >= tx && m.sx <= tx + 121.4 {
                            self.about_hover = (k + 2) as i32;
                            if m.clicked {
                                self.input_dev = "kb";
                                if let Some(b) = bridge {
                                    b.send_host_cmd_args(21, (k + 1) as i32, 0, 0, 0, [0.0; 4]);
                                }
                                self.sounds.play(game, UiSound::Select);
                            }
                            break;
                        }
                    }
                }
            }
            if self.rec_open && (292.0..=872.0).contains(&m.sx) && (m.moved || m.clicked) {
                self.rec_open = false;
            }
            if let (Some(b), true, Some(RowTarget::RecOpen)) =
                (bridge, !self.about_open && self.tab == 0, rows.get(self.sel[0]).map(|r| r.target))
            {
                let panel = Self::recording_rows(b);
                let at = libm::floorf((m.sy - REC_TOP) / REC_PITCH);
                let over = (969.0..=1624.0).contains(&m.sx) && at >= 0.0 && m.sy - REC_TOP - at * REC_PITCH <= 50.0;
                if let Some(r) = panel.get(at.max(0.0) as usize).filter(|_| over && (m.moved || m.clicked)) {
                    let i = at as usize;
                    if !self.rec_open || self.sel[6] != i {
                        self.rec_open = true;
                        self.sel[6] = i;
                        self.sounds.play(game, UiSound::Nav);
                    }
                    if m.clicked {
                        self.input_dev = "kb";
                        if matches!(r.kind, RowKind::Segment) {
                            let delta = clicked_chip(&format!("r{i}"), &r.val, m.sx, 1602.0);
                            if delta != 0 {
                                self.apply_delta(bridge, r.target, delta);
                                self.sounds.play(game, UiSound::Step);
                            }
                        } else {
                            self.activate(bridge, r.target, now);
                            self.sounds.play(game, UiSound::Select);
                        }
                    }
                }
            }
            if !self.about_open && self.tab == 0
                && matches!(rows.get(self.sel[0]).map(|r| r.target), Some(RowTarget::ToggleSpot))
            {
                // Right-pane Saved FPV spots manager (`px = 969.0`, `pw = 655.0`, `top = 346.0`)
                if (1456.0..=1624.0).contains(&m.sx) && (350.0..=390.0).contains(&m.sy) {
                    self.spot_hover = 1;
                    if m.clicked {
                        self.input_dev = "kb";
                        self.spot_click_id = 1;
                        self.spot_click_until = now.saturating_add(180);
                        self.pending_action = Some(MenuAction::ToggleSpot);
                        self.sounds.play(game, UiSound::Select);
                    }
                } else {
                    let total = crate::spots::count();
                    self.spot_scroll = self.spot_scroll.min(total.saturating_sub(6));
                    let spot_count = total.saturating_sub(self.spot_scroll).min(6);
                    for i in 0..spot_count {
                        let real_idx = self.spot_scroll + i;
                        let sy = 442.0 + (i as f32) * 72.0;
                        if m.sy >= sy + 8.0 && m.sy <= sy + 54.0 {
                            if (1480.0..=1518.0).contains(&m.sx) {
                                let id = 10 + (i as i32) * 3;
                                self.spot_hover = id;
                                if m.clicked {
                                    self.input_dev = "kb";
                                    self.spot_click_id = id;
                                    self.spot_click_until = now.saturating_add(180);
                                    self.pending_action = Some(MenuAction::TeleportSpot(real_idx));
                                    self.open = false;
                                    self.close_guard = 4;
                                    self.sounds.play(game, UiSound::Select);
                                }
                                break;
                            } else if (1526.0..=1564.0).contains(&m.sx) {
                                let id = 10 + (i as i32) * 3 + 1;
                                self.spot_hover = id;
                                if m.clicked {
                                    self.input_dev = "kb";
                                    self.spot_click_id = id;
                                    self.spot_click_until = now.saturating_add(180);
                                    let cur_name = crate::spots::list(None)
                                        .get(real_idx)
                                        .map(|(n, _, _, _)| n.to_uppercase())
                                        .unwrap_or_else(|| format!("FPV SPOT {}", real_idx + 1));
                                    self.spot_edit = Some((real_idx, cur_name));
                                    self.spot_key_was = [false; 42];
                                    self.sounds.play(game, UiSound::Step);
                                }
                                break;
                            } else if (1572.0..=1610.0).contains(&m.sx) {
                                let id = 10 + (i as i32) * 3 + 2;
                                self.spot_hover = id;
                                if m.clicked {
                                    self.input_dev = "kb";
                                    self.spot_click_id = id;
                                    self.spot_click_until = now.saturating_add(180);
                                    self.pending_action = Some(MenuAction::RemoveSpot(real_idx));
                                    self.sounds.play(game, UiSound::Select);
                                }
                                break;
                            }
                        }
                    }
                }
            }

            if cal_mode_pick && (292.0..=872.0).contains(&m.sx) {
                // 2x2 Mode cards inside Stage 11 card (`gx0 = 316`, `gy0 = 478`, `cw = 260`, `ch = 96`, `gap = 12`)
                for i in 0..4usize {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let cx = 316.0 + col * 272.0;
                    let cy = 478.0 + row * 108.0;
                    if m.sx >= cx && m.sx <= cx + 260.0 && m.sy >= cy && m.sy <= cy + 96.0 {
                        if (m.moved || m.clicked) && self.sel[4] != i {
                            self.sel[4] = i;
                            self.cal.mode_preview = (i + 1) as u8;
                            self.sounds.play(game, UiSound::Nav);
                        }
                        if m.clicked {
                            self.input_dev = "kb";
                            self.activate(bridge, RowTarget::CalModePick((i + 1) as u8), now);
                            self.sounds.play(game, UiSound::Select);
                        }
                        break;
                    }
                }
                // Horizontal bottom utility buttons (`<- BACK`, `CANCEL`) at y = 764..808
                if (764.0..=808.0).contains(&m.sy) {
                    let btns = [RowTarget::CalBack, RowTarget::CalCancel];
                    for (k, target) in btns.into_iter().enumerate() {
                        let row_idx = 4 + k;
                        let bx = 292.0 + (k as f32) * 124.0;
                        if m.sx >= bx && m.sx <= bx + 114.0 {
                            if (m.moved || m.clicked) && self.sel[4] != row_idx {
                                self.sel[4] = row_idx;
                                self.sounds.play(game, UiSound::Nav);
                            }
                            if m.clicked {
                                self.input_dev = "kb";
                                self.activate(bridge, target, now);
                                self.sounds.play(game, UiSound::Select);
                            }
                            break;
                        }
                    }
                }
            } else if cal_card_mode && m.clicked && (292.0..=872.0).contains(&m.sx) {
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
                } else if self.cal.stage == 12 && (576.0..=624.0).contains(&m.sy) {
                    // Stage 12 Dial hardware Scroll/Slider toggle inside the card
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
                if !wheel_scrolled {
                    if cur_sel < self.scroll_top {
                        self.scroll_top = cur_sel;
                    }
                    if cur_sel >= self.scroll_top + max_vis {
                        self.scroll_top = cur_sel - max_vis + 1;
                    }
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
                            if !wheel_scrolled && (m.moved || m.clicked) && self.sel[self.st()] != idx {
                                self.sel[self.st()] = idx;
                                self.sounds.play(game, UiSound::Nav);
                            }
                            if matches!(rows[idx].kind, RowKind::Value) {
                                let left_chev_x = value_left_chev_x(slot, &rows[idx].val);
                                let right_chev_x = 844.0f32;
                                if (left_chev_x - 20.0..=left_chev_x + 20.0).contains(&m.sx) {
                                    self.chev_hover_slot = slot as i32;
                                    self.chev_hover_dir = -1;
                                } else if (right_chev_x - 20.0..=right_chev_x + 20.0).contains(&m.sx) {
                                    self.chev_hover_slot = slot as i32;
                                    self.chev_hover_dir = 1;
                                }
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
                                        let delta = clicked_chip(&format!("s{slot}"), &r.val, m.sx, 850.0);
                                        if delta != 0 {
                                            self.apply_delta(bridge, r.target, delta);
                                            self.sounds.play(game, UiSound::Step);
                                        }
                                    }
                                    RowKind::Slider => {
                                        if let Some((option, to)) = slider_value(r.target, m.sx) {
                                            let delta = to - self.val(option);
                                            if delta != 0 {
                                                self.apply_delta(bridge, r.target, delta);
                                                self.sounds.play(game, UiSound::Step);
                                            }
                                        }
                                    }
                                    RowKind::Value => {
                                        let left_chev_x = value_left_chev_x(slot, &r.val);
                                        let right_chev_x = 844.0f32;
                                        if matches!(r.target, RowTarget::AuxBind(_)) && m.sx < left_chev_x - 20.0 {
                                            self.activate(bridge, r.target, now);
                                            self.sounds.play(game, UiSound::Select);
                                        } else {
                                            let mid = 0.5 * (left_chev_x + right_chev_x);
                                            let delta = if m.sx <= left_chev_x + 20.0 || m.sx < mid { -1 } else { 1 };
                                            self.apply_delta(bridge, r.target, delta);
                                            self.sounds.play(game, UiSound::Step);
                                        }
                                    }
                                }
                            } else if m.rclicked && !self.about_open && self.tab == 4 && self.radio_sub == 2 {
                                self.input_dev = "kb";
                                self.sel[self.st()] = idx;
                                let r = &rows[idx];
                                self.clear_binding(game, bridge, r.target);
                            }
                            break;
                        }
                    }
                }
            }
        }

        // Refresh rows & telemetry header after any option/action update.
        let rows = self.build_rows(bridge);
        self.follow_recording(&rows);
        if !rows.is_empty() && self.sel[self.st()] >= rows.len() {
            self.sel[self.st()] = rows.len() - 1;
        }
        let cal_summary_end = !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 13;
        let cal_mode_pick_end = !self.about_open && self.tab == 4 && self.radio_sub == 0 && self.cal.stage == 11;
        let is_rad_idle_end = !self.about_open && self.tab == 4 && !self.cal.active();
        let max_vis_end = if cal_summary_end {
            4usize
        } else if cal_mode_pick_end {
            6usize
        } else if is_rad_idle_end || rows.len() > 7 {
            8usize
        } else {
            7usize
        };
        let cur_sel = if rows.is_empty() {
            self.scroll_top = 0;
            -1
        } else {
            let cs = self.sel[self.st()].min(rows.len() - 1);
            if !wheel_scrolled {
                if cs < self.scroll_top {
                    self.scroll_top = cs;
                }
                if cs >= self.scroll_top + max_vis_end {
                    self.scroll_top = cs - max_vis_end + 1;
                }
            }
            if rows.len() <= max_vis_end {
                self.scroll_top = 0;
            } else if self.scroll_top + max_vis_end > rows.len() {
                self.scroll_top = rows.len() - max_vis_end;
            }
            cs as i32
        };
        let note = match bridge {
            Some(b) if self.tab == 4 && self.radio_sub == 2 && cur_sel >= 0 => self.bind_help(b, Some(rows[cur_sel as usize].target), game.now_ms()),
            _ => None,
        };
        let caption = if let (Some(b), true) = (bridge, self.rec_open) {
            let panel = Self::recording_rows(b);
            self.sel[6] = self.sel[6].min(panel.len() - 1);
            panel[self.sel[6]].caption
        } else if cur_sel >= 0 {
            rows[cur_sel as usize].caption
        } else {
            ""
        };
        let payload = self.encode_payload(game, bridge, &rows);
        Some(View {
            rows: payload,
            selected: cur_sel,
            footer: note.unwrap_or_else(|| caption.to_string()),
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
        self.edit_back_rep.reset();
        self.edit_del_rep.reset();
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
        // A scrolling dial springs back to the middle: far from it, it was being turned when it was read.
        if !self.cal.gimbal_analog && self.cal.gimbal_center.abs() > 0.15 {
            self.cal.gimbal_center = 0.0;
        }
        if self.cal.gimbal_only {
            let axes = [-2; 4]; // the sticks keep their calibration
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
            let mut mask = (self.stick_mode as u32) << 8; // saved along with it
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
        // Note: cmd 9 (`send_calibration`) already clears wizard_active inside fpvhost/libfpv.
        // Do NOT send cmd 10 here or it will overwrite cmd 9 in the single-slot bridge buffer!
        if go_rates {
            self.set_radio_sub(1, Some(b));
        }
    }

    fn clear_binding(&mut self, game: &Game<'_>, bridge: Option<&Bridge>, target: RowTarget) {
        match target {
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
            RowTarget::FlipBind => {
                self.aux_wait = None;
                if let Some(b) = bridge {
                    self.set_flip_bind(b, b.raw_radio().pad, (0, -1, 0));
                    self.sounds.play(game, UiSound::Step);
                }
            }
            RowTarget::RecordBind => {
                self.aux_wait = None;
                if let Some(b) = bridge {
                    b.bind_recording(0, -1, 0);
                    self.sounds.play(game, UiSound::Step);
                }
            }
            RowTarget::HoldBind(which) => {
                self.aux_wait = None;
                if let Some(b) = bridge {
                    b.bind_hold(which, 0, -1, 0);
                    self.sounds.play(game, UiSound::Step);
                }
            }
            RowTarget::DialBind => {
                self.aux_wait = None;
                if let Some(b) = bridge {
                    b.bind_dial(-1);
                    self.sounds.play(game, UiSound::Step);
                }
            }
            RowTarget::HotkeyBind(slot) if slot < 5 => {
                self.hotkey_wait = None;
                let def_vk = HOTKEYS_FKEYS[slot];
                let old = self.hotkeys_draft[slot];
                if let Some(other) = (0..5).find(|&i| i != slot && self.hotkeys_draft[i] == def_vk) {
                    self.hotkeys_draft[other] = old;
                }
                self.hotkeys_draft[slot] = def_vk;
                self.hotkeys_dirty = self.hotkeys_draft != self.hotkeys.keys;
                self.hotkeys_saved_until = 0;
                self.sounds.play(game, UiSound::Step);
            }
            _ => {}
        }
    }

    fn apply_delta(&mut self, bridge: Option<&Bridge>, target: RowTarget, delta: i32) {
        let Some(b) = bridge else { return };
        match target {
            RowTarget::LangStep => {
                self.lang = (self.lang as i32 + delta).rem_euclid(LANG_COUNT as i32) as usize;
            }
            RowTarget::FlightMode if b.wing_mode().is_some() => {
                let mode = b.wing_mode().unwrap_or(0);
                b.set_flight_mode((mode + if delta == 0 { 1 } else { delta }).rem_euclid(4));
            }
            RowTarget::FlightMode => {
                b.set_flight_mode((flight_mode(b) + if delta == 0 { 1 } else { delta }).rem_euclid(3));
            }
            RowTarget::CameraSpeed => {
                let speed = b.camera_mode().unwrap_or(1) as i32;
                b.set_camera_speed((speed + if delta == 0 { 1 } else { delta }).rem_euclid(3));
            }
            RowTarget::CameraGrid => {
                b.set_camera_grid((b.camera_grid() + if delta == 0 { 1 } else { delta }).rem_euclid(4));
            }
            RowTarget::CameraTilt => {
                b.step_camera_tilt(delta);
            }
            RowTarget::LedColor => {
                let step = if delta == 0 { 1 } else { delta };
                let count = bridge::LED_NAMES.len() as i32;
                let mut next = (b.led_color() as i32 + step).rem_euclid(count);
                while bridge::LED_NAMES[next as usize].is_empty() {
                    next = (next + step.signum()).rem_euclid(count);
                }
                b.set_led_color(next);
            }
            RowTarget::RaceTakeover => {
                b.set_race_takeover(!b.race_takeover());
            }
            RowTarget::WaterDamage => b.set_water_damage(!b.water_damage()),
            RowTarget::Record => {
                b.toggle_recording();
            }
            RowTarget::RecOpen => self.rec_open |= delta > 0,
            RowTarget::RecSetting(what) => {
                let r = b.rec_settings();
                let step = if delta == 0 { 1 } else { delta };
                let next = |list: &[u32], now: u32| {
                    let at = list.iter().position(|&v| v == now).unwrap_or(0) as i32;
                    list[(at + step).rem_euclid(list.len() as i32) as usize] as i32
                };
                b.set_recording(what, match what {
                    bridge::RecSet::Osd => !r.osd as i32,
                    bridge::RecSet::Height => next(&REC_HEIGHTS, r.height),
                    bridge::RecSet::Fps => next(&REC_FPS, r.fps),
                    bridge::RecSet::Mbps => next(&REC_MBPS, r.mbps),
                });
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
                self.radar_mode = if self.radar_mode == 0 { 3 } else { 0 };
            }
            RowTarget::PlayerMarker => {
                self.player_marker = !self.player_marker;
            }
            RowTarget::TricksCounter => {
                self.tricks_counter = !self.tricks_counter;
            }
            RowTarget::ToggleSpot => {}
            RowTarget::StickModeSelect => {
                let m = ((self.stick_mode as i32 - 1 + delta).rem_euclid(4) + 1) as u8;
                self.stick_mode = m;
                if self.cal.stage == 11 {
                    self.cal.mode_preview = m;
                } else {
                    b.set_stick_mode(m);
                }
            }
            RowTarget::OpenHotkeys => {}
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
                    // Past the ones that another action has on this same button.
                    let binds = self.bindings(b, &rr);
                    let free = |mode: i32| {
                        let own = (rr.aux_kind[idx], rr.aux_index[idx], if mode == 2 { 4 } else { 0 });
                        (0..binds.len()).all(|i| i == idx || !same_press(own, binds[i]))
                    };
                    let mut next_mode = (cur_mode + delta).rem_euclid(3);
                    if !free(next_mode) {
                        next_mode = (next_mode + delta).rem_euclid(3);
                    }
                    if !free(next_mode) {
                        next_mode = cur_mode;
                    }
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
            RowTarget::AboutUpdate => {
                if let Some(b) = bridge {
                    if b.update_state() > 3 {
                        b.send_host_cmd_args(21, 6, 0, 0, 0, [0.0; 4]);
                    } else {
                        b.check_for_update();
                    }
                }
            }
            RowTarget::AboutOpenUrl(idx) => {
                if let Some(b) = bridge {
                    b.send_host_cmd_args(21, idx, 0, 0, 0, [0.0; 4]);
                }
            }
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
                self.radar_mode = if self.radar_mode == 0 { 3 } else { 0 };
            }
            RowTarget::PlayerMarker => {
                self.player_marker = !self.player_marker;
            }
            RowTarget::TricksCounter => {
                self.tricks_counter = !self.tricks_counter;
            }
            RowTarget::ToggleSpot => {}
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
            RowTarget::PasteRatesFocus => {
                self.load_rates_from_clipboard();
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
                self.apply_delta(bridge, target, 1);
            }
            RowTarget::CameraSpeed | RowTarget::CameraGrid | RowTarget::LedColor | RowTarget::RaceTakeover | RowTarget::WaterDamage | RowTarget::RecSetting(_) => {
                self.apply_delta(bridge, target, 1);
            }
            RowTarget::RecOpen => self.rec_open = true,
            RowTarget::RecFolder(action) => {
                if let Some(b) = bridge {
                    b.recording_folder(action);
                }
            }
            RowTarget::CameraTilt => {
                if let Some(b) = bridge {
                    if b.camera_mode().is_some() {
                        b.step_camera_tilt(-libm::roundf(b.gimbal_info().4) as i32);
                    } else {
                        b.send_host_cmd(8);
                    }
                }
            }
            RowTarget::Record => {
                if let Some(b) = bridge {
                    b.toggle_recording();
                }
            }
            RowTarget::CalStart => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    if rr.axis_count <= 0 {
                        self.cal.status_hint = "Plug in a USB controller or RC3 first".into();
                        return;
                    }
                    if rr.pad {
                        return; // it would fly as a radio, with no button to arm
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
                    self.sel[4] = if self.cal.stage == 11 {
                        (self.cal.mode_preview.saturating_sub(1) as usize).min(3)
                    } else {
                        0
                    };
                }
            }
            RowTarget::CalUseCenter => {
                if let Some(b) = bridge {
                    let rr = b.raw_radio();
                    self.cal.force_use_center(&rr, now);
                    if self.cal.stage == 11 {
                        self.sel[4] = (self.cal.mode_preview.saturating_sub(1) as usize).min(3);
                    }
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
                    if self.cal.stage == 11 {
                        self.sel[4] = (self.cal.mode_preview.saturating_sub(1) as usize).min(3);
                    }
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
                            refused_ms: None,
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
                            refused_ms: None,
                        });
                    }
                }
            }
            RowTarget::RecordBind => {
                if let Some(b) = bridge {
                    if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 8) {
                        self.aux_wait = None;
                        b.bind_recording(0, -1, 0);
                    } else {
                        let rr = b.raw_radio();
                        self.aux_wait = Some(AuxListen {
                            aux_idx: 8,
                            base_axes: rr.raw_axes,
                            base_btns: rr.raw_buttons,
                            started_ms: now,
                            refused_ms: None,
                        });
                    }
                }
            }
            RowTarget::HoldBind(_) | RowTarget::DialBind => {
                let slot = if let RowTarget::HoldBind(which) = target { HOLD_SLOT + which } else { DIAL_SLOT };
                if let Some(b) = bridge {
                    if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == slot) {
                        self.aux_wait = None;
                        if slot == DIAL_SLOT { b.bind_dial(-1) } else { b.bind_hold(slot - HOLD_SLOT, 0, -1, 0) }
                    } else {
                        let rr = b.raw_radio();
                        self.aux_wait = Some(AuxListen {
                            aux_idx: slot,
                            base_axes: rr.raw_axes,
                            base_btns: rr.raw_buttons,
                            started_ms: now,
                            refused_ms: None,
                        });
                    }
                }
            }
            RowTarget::FlipBind => {
                if let Some(b) = bridge {
                    if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 7) {
                        self.aux_wait = None;
                        self.set_flip_bind(b, b.raw_radio().pad, (0, -1, 0));
                    } else {
                        let rr = b.raw_radio();
                        self.aux_wait = Some(AuxListen {
                            aux_idx: 7,
                            base_axes: rr.raw_axes,
                            base_btns: rr.raw_buttons,
                            started_ms: now,
                            refused_ms: None,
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
                    if rr.pad {
                        return; // it would fly as a radio, with no button to arm
                    }
                    b.send_host_cmd_args(10, 1, 0, 0, 0, [0.0; 4]);
                    self.cal.start_full(&rr, now, self.stick_mode);
                    self.sel[4] = 0;
                }
            }
            RowTarget::OpenHotkeys => {
                if self.hotkeys_dirty {
                    self.commit_hotkeys(self.hotkeys_draft, now);
                }
            }
            RowTarget::HotkeyBind(slot) if slot < 5 => {
                self.hotkey_wait = Some(slot);
                self.hotkey_locked_until = 0;
                self.hotkey_listen_was = [false; 256];
                for vk in 0x08..=0xFE {
                    if is_bindable_vk(vk) || is_locked_nav_vk(vk) {
                        self.hotkey_listen_was[vk as usize] = vk_edge(vk).0;
                    }
                }
            }
            RowTarget::HotkeyBind(_) => {}
        }
    }

    fn record_row(rec: u32, clean: bool) -> RowDef {
        RowDef {
            kind: RowKind::Toggle,
            label: "Record video",
            val: if rec == bridge::REC_ON { "1" } else { "0" }.into(),
            caption: match rec {
                bridge::REC_ON if clean => "Recording without the OSD, because OSD in video is off. You still see it",
                bridge::REC_SAVING => "Finishing the last video",
                bridge::REC_FAILED => "The last recording stopped early. Try again, or see fpvhost.log for the reason",
                _ => "Save the flight with the game's sound. Press V in flight, or bind a switch in RADIO",
            },
            target: RowTarget::Record,
        }
    }

    fn recording_rows(b: &Bridge) -> Vec<RowDef> {
        use bridge::RecSet;
        let r = b.rec_settings();
        let mut v = Vec::with_capacity(REC_ROWS);
        v.push(RowDef {
            kind: RowKind::Toggle,
            label: "OSD in video",
            val: if r.osd { "1" } else { "0" }.into(),
            caption: "Off keeps the OSD out of the video. You still see it while you fly",
            target: RowTarget::RecSetting(RecSet::Osd),
        });
        v.push(RowDef {
            kind: RowKind::Segment,
            label: "Resolution",
            val: format!("{}|720p,1080p,1440p,Game", chip(&REC_HEIGHTS, r.height)),
            caption: "Game records at the size the game runs at. Changes apply to the next recording",
            target: RowTarget::RecSetting(RecSet::Height),
        });
        v.push(RowDef {
            kind: RowKind::Segment,
            label: "Frame rate",
            val: format!("{}|30,60", chip(&REC_FPS, r.fps)),
            caption: "Frames per second in the video. Changes apply to the next recording",
            target: RowTarget::RecSetting(RecSet::Fps),
        });
        v.push(RowDef {
            kind: RowKind::Segment,
            label: "Quality",
            val: format!("{}|Smaller,Balanced,Best", chip(&REC_MBPS, r.mbps)),
            caption: "Balanced takes about 60 to 130 MB a minute at 1080p, and Best about twice that. Busy scenes take more",
            target: RowTarget::RecSetting(RecSet::Mbps),
        });
        let own = !r.folder.ends_with("\\Videos\\LeonidaFPV");
        v.push(RowDef {
            kind: RowKind::Action,
            label: "Folder",
            val: short_path(&r.folder),
            caption: "Choose where videos are saved. A Windows folder window opens over the game",
            target: RowTarget::RecFolder(0),
        });
        v.push(RowDef {
            kind: RowKind::Action,
            label: "Show videos",
            val: "Open folder".into(),
            caption: "Open the folder in File Explorer",
            target: RowTarget::RecFolder(1),
        });
        if own {
            v.push(RowDef {
                kind: RowKind::Action,
                label: "Reset folder",
                val: "Videos".into(),
                caption: "Save to LeonidaFPV in your Videos folder again",
                target: RowTarget::RecFolder(2),
            });
        }
        v
    }

    fn build_rows(&self, bridge: Option<&Bridge>) -> Vec<RowDef> {
        let state = bridge.map_or(bridge::STATE_READY, |b| b.state());
        let flying_or_parked = state == bridge::STATE_FLYING || state == bridge::STATE_PARKED;
        let wind_on = bridge.is_some_and(|b| b.wind_enabled());
        let drain_on = bridge.is_some_and(|b| b.battery_drain());
        let rc_conn = bridge.is_some_and(|b| {
            let (src, _, _, _, _) = b.rc_live();
            let rr = b.raw_radio();
            if rr.radio_only {
                src == 1 || (src == 4 && rr.axis_count > 0)
            } else {
                src == 1 || src == 2 || (src == 4 && rr.axis_count > 0)
            }
        });
        let (g_ax, g_inv, g_ana, g_step, g_live) = bridge.map_or((-1, false, false, 5.0, 25.0), |b| b.gimbal_info());

        if self.about_open {
            // Each name in its own language; the overlay translates the rest of the menu (mod/movie/I18n.hx).
            const LANG_NAMES: [&str; LANG_COUNT] = ["English", "Español", "Português (BR)", "Français", "Deutsch", "简体中文", "日本語", "Українська"];
            return alloc::vec![
                RowDef {
                    kind: RowKind::Value,
                    label: "Language",
                    val: LANG_NAMES[self.lang.min(LANG_COUNT - 1)].into(),
                    caption: "Switch menu language across 8 supported languages",
                    target: RowTarget::LangStep,
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Version",
                    val: concat!("v", env!("CARGO_PKG_VERSION")).into(),
                    caption: "Current LeonidaFPV mod build version for GTA VI on Vodka",
                    target: RowTarget::AboutNoop,
                },
                match (newer_version(bridge), bridge.map_or(0, |b| b.update_state())) {
                    (Some(new), _) => RowDef {
                        kind: RowKind::Action,
                        label: "Update available",
                        val: new,
                        caption: "Opens the download page in your browser. Close the game before you run the new Setup",
                        target: RowTarget::AboutUpdate,
                    },
                    (None, state) => RowDef {
                        kind: RowKind::Action,
                        label: "Check for updates",
                        val: match state { 1 => "Checking...", 2 => "Up to date", 3 => "Try again", _ => "Check" }.into(),
                        caption: if state == 3 { "GitHub could not be reached. Check your connection and try again" } else { "Looks for a newer LeonidaFPV on GitHub" },
                        target: RowTarget::AboutUpdate,
                    },
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Creator",
                    val: "DeraFPV".into(),
                    caption: "Created by DeraFPV — click any icon on the right to visit @derafpv",
                    target: RowTarget::AboutOpenUrl(1),
                },
                RowDef {
                    kind: RowKind::Action,
                    label: "Support on Ko-fi",
                    val: "ko-fi.com/derafpv".into(),
                    caption: "Support ongoing open-source work (LeonidaFPV, DJI Tools & more)",
                    target: RowTarget::AboutOpenUrl(0),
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
                let mode = bridge.map_or(0, flight_mode);
                let wing = bridge.and_then(|b| b.wing_mode());
                let rec = bridge.map_or(0, |b| b.rec_state());
                let mut v = alloc::vec![
                    RowDef {
                        kind: RowKind::Action,
                        label: if state == bridge::STATE_FLYING {
                            "Resume flight"
                        } else if state == bridge::STATE_PARKED {
                            if bridge.is_some_and(|b| b.armed()) { "Fly from where it hovers" } else { "Fly from where it rests" }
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
                        val: match wing {
                            Some(m) => format!("{m}|Acro,Manual,Loiter,Home"),
                            None => format!("{mode}|Angle,Acro,Camera"),
                        },
                        caption: if let Some(m) = wing { match m {
                            0 => "Acro: INAV holds the turn rate you ask for. Arm at idle, then raise the throttle past 30% to launch",
                            1 => "Manual: your sticks move the elevons directly, with no stabilization",
                            2 => "Loiter: circles where you switched it on, at that height. It can't see buildings",
                            _ => "Return home: flies back and circles the launch point. It can't see buildings, and it doesn't land",
                        } } else { match mode {
                            0 => "Angle mode: self-levelling horizon stabilized — toggle here or with your Radio switch",
                            1 => "Acro mode: full manual freestyle & racing control — toggle here or with your Radio switch",
                            _ => "Camera mode: flies the DJI Mavic 3, which brakes and holds its place when you let go of the sticks",
                        } },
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
                        label: "Water damage",
                        val: if bridge.is_none_or(|b| b.water_damage()) { "1" } else { "0" }.into(),
                        caption: "DJI drones and INAV wings sink in water and come back in the air. Other drones survive it",
                        target: RowTarget::WaterDamage,
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "War mode",
                        val: if self.val(bridge::OPT_WAR_MODE) == 1 { "1" } else { "0" }.into(),
                        caption: "Drone detonates on high-speed impact, blasting nearby vehicles and peds",
                        target: RowTarget::Option(bridge::OPT_WAR_MODE),
                    },
                    RowDef {
                        kind: RowKind::Value,
                        label: "LED lights",
                        val: bridge::LED_NAMES[bridge.map_or(2, |b| b.led_color())].into(),
                        caption: "Lights the ground around the drone",
                        target: RowTarget::LedColor,
                    },
                    RowDef {
                        kind: RowKind::Toggle,
                        label: "Fly drone races",
                        val: if bridge.is_none_or(|b| b.race_takeover()) { "1" } else { "0" }.into(),
                        caption: "Use your own drone and radio in the game's drone races. Your Return home key goes back a few seconds",
                        target: RowTarget::RaceTakeover,
                    },
                    RowDef {
                        kind: RowKind::Action,
                        label: "Saved FPV spots",
                        val: format!("{} saved", crate::spots::count()),
                        caption: "Jump to, rename, save, or delete FPV spots on the right (or hold F3 on foot / map)",
                        target: RowTarget::ToggleSpot,
                    },
                ];
                v.insert(2, RowDef {
                    kind: RowKind::Action,
                    label: "Recording settings",
                    val: bridge.map_or_else(String::new, |b| {
                        let r = b.rec_settings();
                        if r.height == 0 { format!("Game size, {} fps", r.fps) } else { format!("{}p, {} fps", r.height, r.fps) }
                    }),
                    caption: "Press Enter to change the settings on the right, and Esc to come back",
                    target: RowTarget::RecOpen,
                });
                if state == bridge::STATE_FLYING || rec != 0 {
                    v.insert(2, Self::record_row(rec, bridge.is_some_and(|b| b.recording_clean())));
                }
                if let Some(speed) = bridge.and_then(|b| b.camera_mode()) {
                    v.insert(2, RowDef {
                        kind: RowKind::Segment,
                        label: "Camera speed",
                        val: format!("{speed}|Cine,Normal,Sport"),
                        caption: "Top speed with the stick fully over: about 5, 9 or 12 m/s",
                        target: RowTarget::CameraSpeed,
                    });
                }
                v
            }
            1 => {
                let active = self.txt(bridge::OPT_PRESET, "Freestyler (5\" 6S)");
                let mut v = Vec::with_capacity(DRONES.len());
                for (i, d) in DRONES.iter().enumerate() {
                    let on = active == d.name;
                    v.push(RowDef {
                        kind: RowKind::Check,
                        label: d.name,
                        val: if on { "1" } else { "0" }.into(),
                        caption: if bridge.is_some_and(|b| b.camera_mode().is_some()) {
                            "Camera mode flies the DJI Mavic 3. Picking another drone turns Camera mode off"
                        } else if d.name == MAVIC {
                            "The camera drone. Picking it turns Camera mode on"
                        } else {
                            "Select this aircraft: Avata 2, 5\" quads, whoops, 7\" or an INAV wing"
                        },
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
                    caption: if bridge.is_some_and(|b| b.wing_mode().is_some()) {
                        "A wing shows its own OSD. Simple and Off still work, and your layout returns with a quad"
                    } else {
                        "Switch live HUD layout: DJI Avata 2, DJI O4, Antigravity A1, Betaflight, Simple, or Off"
                    },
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
                    kind: RowKind::Toggle,
                    label: "Direction radar",
                    val: if self.radar_mode == 0 { "1" } else { "0" }.into(),
                    caption: "Minimal GTA-style top compass with custom Home (H) and Waypoint icons",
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
                let fov_frac = (self.val(bridge::OPT_FOV).clamp(1, 9) - 1) * 125;
                let fov_lbl = self.txt(bridge::OPT_FOV, "100°");
                let mot = self.val(bridge::OPT_MOTOR_VOL).clamp(0, 10);
                let beep = self.val(bridge::OPT_BEEP_VOL).clamp(0, 10);
                let wind = self.val(bridge::OPT_WIND_VOL).clamp(0, 10);
                let mut v = alloc::vec![
                    if bridge.is_some_and(|b| b.camera_mode().is_some()) {
                        RowDef {
                            kind: RowKind::Value,
                            label: "Camera tilt",
                            val: format!("{:.0}°", g_live + 0.0),
                            caption: "Up and down from the horizon (PgUp / PgDn, D-pad or gimbal dial in flight · Enter to level)",
                            target: RowTarget::CameraTilt,
                        }
                    } else { RowDef {
                        kind: RowKind::Value,
                        label: "Camera uptilt",
                        val: if g_live.is_finite() {
                            format!("{:.0}°", g_live)
                        } else {
                            self.txt(bridge::OPT_TILT, "Preset")
                        },
                        caption: "Lens tilt from -85 to 75 degrees, in flight with the D-pad or gimbal dial. Enter goes back to the drone's own",
                        target: RowTarget::CameraTilt,
                    } },
                    RowDef {
                        kind: RowKind::Slider,
                        label: "Field of view",
                        val: format!("{fov_frac}|{fov_lbl}"),
                        caption: "How wide the lens sees, on every drone and in every flight mode",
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
                ];
                if let Some(b) = bridge {
                    v.insert(2, RowDef {
                        kind: RowKind::Segment,
                        label: "Grid",
                        val: format!("{}|Off,3x3,Diagonals,Both", b.camera_grid()),
                        caption: "Lines to frame a shot or line up a gap. They stay out of your videos",
                        target: RowTarget::CameraGrid,
                    });
                }
                v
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
                                val: if rr.pad { "Not needed" } else if rr.axis_count > 0 { "Guided" } else { "Connect Radio" }.into(),
                                caption: if rr.pad {
                                    "A gamepad needs no calibration. Pick its layout with Stick mode below"
                                } else if rr.axis_count > 0 {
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
                                    bound_name(&rr, 1, g_ax)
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
                                val: if rc_conn { "Connected" } else { "Disconnected" }.into(),
                                caption: if rr.pad { "Ready to fly" } else { "Press Enter to start calibration or use [ / ] to switch sections" },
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
                                val: if self.cal.gimbal_axis >= 0 { bound_name(&rr, 1, self.cal.gimbal_axis) } else { "Waiting...".into() },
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
                        const AUX_ORDER: [(usize, &str, &str); 5] = [
                            (0, "Arm / Disarm", "Start/stop motors (Left/Right: Switch/Toggle/Hold · Del or Right-click to clear)"),
                            (1, "Angle / Acro / Camera", "A button steps through the three modes, a switch picks Angle or Acro (Del or Right-click to clear)"),
                            (3, "Turtle mode", "Flip upside-down drone onto skids (Del or Right-click to clear)"),
                            (2, "Beeper", "Sound lost-model motor beeps (Del or Right-click to clear)"),
                            (5, "Toggle OSD", "Hide or show goggles OSD in flight (Del or Right-click to clear)"),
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
                                format!("{}{}", bound_name(&rr, 2, rr.aux_index[i]), mode_sfx)
                            } else if rr.aux_kind[i] == 1 && rr.aux_index[i] >= 0 {
                                let ax_sfx = if (rr.aux_flags[i] & 4) != 0 {
                                    "Hold"
                                } else if (rr.aux_flags[i] & 2) != 0 {
                                    "Toggle"
                                } else {
                                    "Switch"
                                };
                                format!("{} ({})", bound_name(&rr, 1, rr.aux_index[i]), ax_sfx)
                            } else {
                                "None".into()
                            };
                            let is_bound = !waiting && rr.aux_kind[i] != 0 && rr.aux_index[i] >= 0;
                            v.push(RowDef {
                                kind: if is_bound { RowKind::Value } else { RowKind::Action },
                                label,
                                val,
                                caption: if i == 0 && !is_bound && !waiting && !rr.pad { "No switch needed: throttle down + yaw right for 1 s arms, yaw left disarms" } else { desc },
                                target: RowTarget::AuxBind(i),
                            });
                        }
                        let (rth_kind, rth_idx, _) = bridge.map_or((0, -1, 0), |b| b.rth_binding());
                        let rth_wait = self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 6);
                        let rth_val = if rth_wait {
                            "Flip switch / press button...".into()
                        } else if rth_kind != 0 && rth_idx >= 0 {
                            bound_name(&rr, rth_kind, rth_idx)
                        } else {
                            format!("None (Key {})", vk_name(self.hotkeys.keys[3]))
                        };
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Return to home (RTH)",
                            val: rth_val,
                            caption: "Auto-return stabilized toward Pilot (key R, stick takes over · Del/Right-click to clear)",
                            target: RowTarget::RthBind,
                        });
                        let flip_wait = self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 7);
                        let (flip_kind, flip_idx, _) = self.flip_bind[rr.pad as usize];
                        let flip_val = if flip_wait {
                            "Flip switch / press button...".into()
                        } else if flip_kind != 0 && flip_idx >= 0 {
                            bound_name(&rr, flip_kind, flip_idx)
                        } else {
                            format!("None (Key {})", vk_name(self.hotkeys.keys[1]))
                        };
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Flip upright",
                            val: flip_val,
                            caption: "Flip upside-down drone upright (key F3 · Del/Right-click to clear)",
                            target: RowTarget::FlipBind,
                        });
                        let (rec_kind, rec_idx) = bridge.map_or((0, -1), |b| b.rec_binding());
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Record video",
                            val: if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == 8) {
                                "Flip switch / press button...".into()
                            } else if rec_kind != 0 && rec_idx >= 0 {
                                bound_name(&rr, rec_kind, rec_idx)
                            } else {
                                "None (Key V)".into()
                            },
                            caption: "Start and stop recording (key V · Del/Right-click to clear)",
                            target: RowTarget::RecordBind,
                        });
                        for (which, label, key, caption) in [
                            (0, "Zoom in", "+", "Hold in Camera mode to get closer. Key + always works too (Del/Right-click to clear)"),
                            (1, "Zoom out", "-", "Hold in Camera mode to go wider. Key - always works too (Del/Right-click to clear)"),
                            (2, "Tilt up", "PgUp", "Hold to tilt the lens up. Key PgUp always works too (Del/Right-click to clear)"),
                            (3, "Tilt down", "PgDn", "Hold to tilt the lens down. Key PgDn always works too (Del/Right-click to clear)"),
                        ] {
                            let (kind, index, back) = bridge.map_or((0, -1, 0), |b| b.hold_binding(which));
                            v.push(RowDef {
                                kind: RowKind::Action,
                                label,
                                val: if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == HOLD_SLOT + which) {
                                    "Flip switch / press button...".into()
                                } else if kind == 1 && index >= 0 && !rr.pad {
                                    format!("{} {}", bound_name(&rr, kind, index), if back != 0 { "-" } else { "+" })
                                } else if kind != 0 && index >= 0 {
                                    bound_name(&rr, kind, index)
                                } else {
                                    format!("None (Key {key})")
                                },
                                caption,
                                target: RowTarget::HoldBind(which),
                            });
                        }
                        if rr.pad {
                            return v;
                        }
                        v.push(RowDef {
                            kind: RowKind::Action,
                            label: "Gimbal dial",
                            val: if self.aux_wait.as_ref().is_some_and(|w| w.aux_idx == DIAL_SLOT) {
                                "Turn the dial...".into()
                            } else if g_ax >= 0 {
                                bound_name(&rr, 1, g_ax)
                            } else {
                                "None".into()
                            },
                            caption: "Tilts the lens both ways (Click then turn the dial, Del/Right-click to clear)",
                            target: RowTarget::DialBind,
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
                        RowDef { kind: RowKind::Value, label: "Stick mode", val: format!("Mode {}", self.stick_mode), caption: if rr.pad { "Which stick does what on your gamepad. It changes at once and is saved" } else { "Mode 2 (standard), 1, 3 or 4 layout used by Calibrate" }, target: RowTarget::StickModeSelect },
                        RowDef { kind: RowKind::Value, label: "Stick deadzone", val: format!("{}%", (rr.deadzone * 100.0 + 0.5) as i32), caption: "Deadband applied around center on Roll, Pitch and Yaw (0..15%)", target: RowTarget::DeadzoneStep },
                        RowDef { kind: RowKind::Toggle, label: "Radio-only flying", val: if rr.radio_only { "1" } else { "0" }.into(), caption: "Off: a gamepad can fly, but only while no radio is connected", target: RowTarget::HostCmd(14) },
                        RowDef { kind: RowKind::Toggle, label: "Air mode", val: if rr.airmode { "1" } else { "0" }.into(), caption: "Keeps flips and dives steady with the throttle at zero (Betaflight AIRMODE)", target: RowTarget::HostCmd(22) },
                        RowDef { kind: RowKind::Toggle, label: "Invert gimbal dial", val: if g_inv { "1" } else { "0" }.into(), caption: "Reverse camera tilt up/down direction on the gimbal dial", target: RowTarget::HostCmd(5) },
                        RowDef { kind: RowKind::Action, label: "Paste BF CLI rates", val: if self.rates_clip_valid > 0 { format!("{} lines", self.rates_clip_valid) } else { "Board".into() }, caption: "Open the pasteable Betaflight CLI rates board (Ctrl+V -> Apply Rates)", target: RowTarget::PasteRatesFocus },
                        RowDef {
                            kind: RowKind::Action,
                            label: "Hotkeys",
                            val: self.hotkeys.preset_label().into(),
                            caption: "Configure quick-action hotkeys directly in the right pane, then click Save",
                            target: RowTarget::OpenHotkeys,
                        },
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
                } else if active_preset.contains("Mavic") {
                    "mavic3"
                } else if active_preset.contains("Avata") {
                    "avata2"
                } else if active_preset.contains("7\"") || active_preset.contains("Nomade") {
                    "nomade"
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
            bridge::STATE_PARKED if bridge.is_some_and(|b| b.armed()) => "Hovering",
            bridge::STATE_PARKED => "Parked on ground",
            bridge::STATE_READY => "Ready to fly",
            _ => "Starting host",
        };

        let mode_label = ["Angle", "Acro", "Camera"][bridge.map_or(0, flight_mode) as usize];

        let osd_idx = self.val(bridge::OPT_OSD).clamp(0, 5);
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
        let fov = if fov_v == 0 { 100.0 } else { (60 + 10 * fov_v) as f32 }; // 0 only before the host has answered

        let cam_summary = format!("{} deg / FOV {}", uptilt as i32, self.txt(bridge::OPT_FOV, "100°"));
        let is_wide = self.val(bridge::OPT_ASPECT) == 1;
        let video_summary = format!(
            "{} {}",
            self.txt(bridge::OPT_VIDEO, "Analog"),
            if is_wide { "16:9" } else { "4:3" }
        );

        let (rc_src, rc_needs_setup, rc_axes, rc_btns, rc_dev) = bridge
            .map(|b| b.rc_live())
            .unwrap_or((0, false, [0.0, 0.0, -1.0, 0.0], 0, String::new()));
        let rr_hdr = bridge.map(|b| b.raw_radio()).unwrap_or_default();
        let rc_conn = if rr_hdr.radio_only {
            rc_src == 1 || (rc_src == 4 && rr_hdr.axis_count > 0)
        } else {
            rc_src == 1 || rc_src == 2 || (rc_src == 4 && rr_hdr.axis_count > 0)
        };
        let radio_name = if rc_conn && !rc_dev.is_empty() {
            short_device(&rc_dev)
        } else if rc_conn {
            if rc_needs_setup { "USB Radio (Not Calibrated)".into() } else { "USB Radio".into() }
        } else {
            "No controller".into()
        };
        let lower_dev = rc_dev.to_ascii_lowercase();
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
        let osd_bg_url = if !self.about_open && self.tab == 2 {
            crate::hero_tex::url_for_osd_bg(game)
        } else {
            String::new()
        };
        let osd_ov_url = if !self.about_open && self.tab == 2 {
            crate::hero_tex::url_for_osd_ov(game, osd_idx)
        } else {
            String::new()
        };
        let osd_tricks_url = if !self.about_open && self.tab == 2 {
            crate::hero_tex::url_for_osd_tricks(game)
        } else {
            String::new()
        };

        let menu_key_lbl = clean_field(&vk_name(self.hotkeys.keys[4]));
        let mut out = format!(
            "HDR\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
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
            if self.tricks_counter { 1 } else { 0 },
            osd_bg_url,
            osd_ov_url,
            menu_key_lbl,
            self.scroll_top,
            if self.list_hovered { 1 } else { 0 },
            osd_tricks_url
        );

        for r in rows {
            out.push_str(&format!("\nROW\t{}\t{}\t{}", r.kind.name(), r.label, r.val));
        }
        if let (Some(b), Some(RowTarget::RecOpen)) = (bridge.filter(|_| self.tab == 0), rows.get(self.sel[0]).map(|r| r.target)) {
            out.push_str(&format!("\nREC\t{}", if self.rec_open { self.sel[6] as i32 } else { -1 }));
            for r in Self::recording_rows(b) {
                out.push_str(&format!("\nRECROW\t{}\t{}\t{}", r.kind.name(), r.label, clean_field(&r.val)));
            }
        }
        out.push_str(&format!("\nVER\t{}\t{}", env!("CARGO_PKG_VERSION"), newer_version(bridge).unwrap_or_default()));
        out.push_str(&format!("\nCHEV\t{}\t{}", self.chev_hover_slot, self.chev_hover_dir));
        if self.about_open {
            let soc_url = crate::hero_tex::url_for_about_socials(game);
            out.push_str(&format!("\nABOUT_HOV\t{}\t{}", self.about_hover, soc_url));
        }

        if !self.about_open && self.tab == 0 {
            let spots_focused = rows.get(self.sel[0]).is_some_and(|r| matches!(r.target, RowTarget::ToggleSpot));
            let mut items = String::new();
            let mut spot_total = 0usize;
            let spot_scroll = if spots_focused {
                let ppos = game.player().and_then(|p| p.position()).ok();
                let all_spots = crate::spots::list(ppos);
                spot_total = all_spots.len();
                let clamped_scroll = self.spot_scroll.min(spot_total.saturating_sub(6));
                for (k, (name, dist, sx, sy)) in all_spots.into_iter().skip(clamped_scroll).take(6).enumerate() {
                    if k > 0 {
                        items.push(';');
                    }
                    let clean_name: String = clean_field(&name)
                        .chars()
                        .map(|c| match c {
                            '|' | ';' => ' ',
                            _ => c,
                        })
                        .collect();
                    items.push_str(&format!("{clean_name}|{dist}|{:.0}|{:.0}", sx, sy));
                }
                clamped_scroll
            } else {
                0
            };
            let (edit_idx, edit_buf) = match self.spot_edit.as_ref() {
                Some((idx, buf)) => (*idx as i32, buf.as_str()),
                None => (-1, ""),
            };
            let click_id = if game.now_ms() < self.spot_click_until { self.spot_click_id } else { 0 };
            out.push_str(&format!(
                "\nSPOTS\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                if spots_focused { 1 } else { 0 },
                items,
                edit_idx,
                clean_field(edit_buf),
                self.spot_hover,
                click_id,
                spot_total,
                spot_scroll
            ));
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
                } else if rr.pad && rr.aux_kind[i] != 0 && rr.aux_index[i] >= 0 {
                    bind_tokens.push(bound_name(&rr, rr.aux_kind[i], rr.aux_index[i]).to_uppercase());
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
            // The panel names a gamepad's triggers: 1 PlayStation, 2 Xbox.
            let pad_kind = if !rr.pad { 0 } else if crate::pad_block::pad_family() == "ps" { 1 } else { 2 };
            let g_info = format!("{g_info},{pad_kind}");
            let smsg = clean_field(&lr.status);
            let stitle = clean_field(cal_title);
            let shint = clean_field(cal_hint);
            let slive = clean_field(live_status_txt);
            out.push_str(&format!(
                "\nRAD\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{},{},{}\t{},{},{}\t{},{},{}\t{},{},{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.radio_sub,
                self.cal.stage,
                step_dot,
                cal_pct,
                if self.cal.center_alert { 1 } else { 0 },
                stitle,
                shint,
                cal_cam,
                cal_glow,
                if self.cal.stage >= 11 && !self.cal.gimbal_only { self.cal.mode_preview } else { self.stick_mode },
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
                uact_idx,
                if rc_needs_setup { 1 } else { 0 }
            ));
            let rates_ui_focused = self.radio_sub == 3
                && matches!(rows.get(self.sel[4]).map(|r| r.target), Some(RowTarget::PasteRatesFocus));
            if rates_ui_focused {
                let (_, preview_lines) = preview_bf_rates(&self.rates_clip);
                let joined = preview_lines.join("|");
                let fb = clean_field(&self.rates_feedback);
                out.push_str(&format!(
                    "\nRATES_UI\t{}\t{}\t{}\t{}\t{}\t{}",
                    if self.rates_editing { 2 } else { 1 },
                    self.rates_board_hover,
                    self.rates_clip_valid,
                    self.rates_feedback_kind,
                    fb,
                    joined
                ));
            }
            let hotkeys_ui_focused = self.radio_sub == 3
                && matches!(rows.get(self.sel[4]).map(|r| r.target), Some(RowTarget::OpenHotkeys));
            if hotkeys_ui_focused {
                let wait_idx = self.hotkey_wait.map_or(-1, |i| i as i32);
                let saved_flash = if self.hotkeys_saved_until != 0 && game.now_ms() < self.hotkeys_saved_until {
                    1
                } else {
                    0
                };
                let locked_flash = if self.hotkey_wait.is_some()
                    && self.hotkey_locked_until != 0
                    && game.now_ms() < self.hotkey_locked_until
                {
                    1
                } else {
                    0
                };
                out.push_str(&format!(
                    "\nHOTKEYS\t1\t{}\t{}\t{},{},{},{},{}\t{}\t{}\t{}\t{}",
                    preset_label_for(&self.hotkeys_draft),
                    wait_idx,
                    clean_field(&vk_name(self.hotkeys_draft[0])),
                    clean_field(&vk_name(self.hotkeys_draft[1])),
                    clean_field(&vk_name(self.hotkeys_draft[2])),
                    clean_field(&vk_name(self.hotkeys_draft[3])),
                    clean_field(&vk_name(self.hotkeys_draft[4])),
                    if self.hotkeys_dirty { 1 } else { 0 },
                    self.hotkeys_hover,
                    saved_flash,
                    locked_flash
                ));
            }
        }
        out
    }

    fn load_rates_from_clipboard(&mut self) {
        let clip = read_clipboard_utf8();
        let (valid_cnt, _) = preview_bf_rates(&clip);
        self.rates_clip = clip;
        self.rates_clip_valid = valid_cnt;
        self.rates_apply_until = 0;
        if self.rates_clip.trim().is_empty() {
            self.rates_feedback = "Clipboard is empty. Copy Betaflight 'set ...' rate lines first.".into();
            self.rates_feedback_kind = 2;
        } else if valid_cnt > 0 {
            self.rates_feedback = format!(
                "Found {} Betaflight rate line{} — click Apply Rates to load.",
                valid_cnt,
                if valid_cnt == 1 { "" } else { "s" }
            );
            self.rates_feedback_kind = 1;
        } else {
            self.rates_feedback = "No Betaflight rate lines detected (expected e.g. set roll_rc_rate = 70).".into();
            self.rates_feedback_kind = 2;
        }
    }

    fn apply_pasted_rates(&mut self, bridge: Option<&Bridge>, now: u64) {
        if self.rates_clip_valid == 0 {
            self.load_rates_from_clipboard();
        }
        if self.rates_clip_valid == 0 {
            self.rates_feedback = "Nothing valid to apply. Copy Betaflight CLI rates, then Paste (Ctrl+V).".into();
            self.rates_feedback_kind = 2;
            return;
        }
        write_clipboard_utf8(&self.rates_clip);
        if let Some(b) = bridge {
            b.send_host_cmd(15);
            self.rates_feedback = format!(
                "Applied {} Betaflight rate line{} to your active quad!",
                self.rates_clip_valid,
                if self.rates_clip_valid == 1 { "" } else { "s" }
            );
            self.rates_feedback_kind = 1;
            self.rates_apply_until = now.saturating_add(160);
        }
    }

    fn poll_rates_editor(&mut self, game: &Game<'_>, now: u64) -> bool {
        let esc_down = poll_vk(VK_ESCAPE).0;
        if esc_down && !self.cancel_was {
            self.rates_editing = false;
            self.cancel_was = true;
            self.sounds.play(game, UiSound::Step);
            return true;
        }
        let shift = poll_vk(VK_SHIFT).0;
        let ctrl = poll_vk(VK_CONTROL).0;
        if ctrl {
            return true;
        }
        let keys: [(i32, char, char); 43] = [
            (0x41, 'a', 'A'), (0x42, 'b', 'B'), (0x43, 'c', 'C'), (0x44, 'd', 'D'),
            (0x45, 'e', 'E'), (0x46, 'f', 'F'), (0x47, 'g', 'G'), (0x48, 'h', 'H'),
            (0x49, 'i', 'I'), (0x4A, 'j', 'J'), (0x4B, 'k', 'K'), (0x4C, 'l', 'L'),
            (0x4D, 'm', 'M'), (0x4E, 'n', 'N'), (0x4F, 'o', 'O'), (0x50, 'p', 'P'),
            (0x51, 'q', 'Q'), (0x52, 'r', 'R'), (0x53, 's', 'S'), (0x54, 't', 'T'),
            (0x55, 'u', 'U'), (0x56, 'v', 'V'), (0x57, 'w', 'W'), (0x58, 'x', 'X'),
            (0x59, 'y', 'Y'), (0x5A, 'z', 'Z'),
            (0x30, '0', ')'), (0x31, '1', '!'), (0x32, '2', '@'), (0x33, '3', '#'),
            (0x34, '4', '$'), (0x35, '5', '%'), (0x36, '6', '^'), (0x37, '7', '&'),
            (0x38, '8', '*'), (0x39, '9', '('),
            (VK_SPACE, ' ', ' '),
            (VK_OEM_MINUS, '-', '_'),
            (0xBB, '=', '+'),
            (0xBE, '.', '.'),
            (VK_RETURN, '\n', '\n'),
            (VK_TAB, ' ', ' '),
            (0xBC, ',', ','),
        ];
        let mut changed = false;
        for (idx, &(vk, lo, hi)) in keys.iter().enumerate() {
            let down = poll_vk(vk).0;
            if down && !self.rates_key_was[idx] && self.rates_clip.len() < 1024 {
                self.rates_clip.push(if shift { hi } else { lo });
                changed = true;
            }
            self.rates_key_was[idx] = down;
        }
        let back_rep = self.edit_back_rep.poll(poll_vk(VK_BACK).0, now);
        let del_rep = self.edit_del_rep.poll(poll_vk(VK_DELETE).0, now);
        if (back_rep || del_rep) && self.rates_clip.pop().is_some() {
            changed = true;
        }
        if changed {
            let (vc, _) = preview_bf_rates(&self.rates_clip);
            self.rates_clip_valid = vc;
            if self.rates_clip.trim().is_empty() {
                self.rates_feedback.clear();
                self.rates_feedback_kind = 0;
            } else if vc > 0 {
                self.rates_feedback = format!(
                    "Found {} Betaflight rate line{} — click Apply Rates to load.",
                    vc,
                    if vc == 1 { "" } else { "s" }
                );
                self.rates_feedback_kind = 1;
            } else {
                self.rates_feedback = "Keep typing (e.g. set roll_rc_rate = 70) or press Ctrl+V.".into();
                self.rates_feedback_kind = 0;
            }
        }
        true
    }
}

fn write_clipboard_utf8(text: &str) {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    unsafe {
        use core::ffi::c_void;
        use zrox_rt::win32::resolve_proc;
        const CF_UNICODETEXT: u32 = 13;
        const GMEM_MOVEABLE: u32 = 0x0002;
        let Some(p_open) = resolve_proc("user32.dll", "OpenClipboard") else { return };
        let Some(p_empty) = resolve_proc("user32.dll", "EmptyClipboard") else { return };
        let Some(p_set) = resolve_proc("user32.dll", "SetClipboardData") else { return };
        let Some(p_close) = resolve_proc("user32.dll", "CloseClipboard") else { return };
        let Some(p_alloc) = resolve_proc("kernel32.dll", "GlobalAlloc") else { return };
        let Some(p_lock) = resolve_proc("kernel32.dll", "GlobalLock") else { return };
        let Some(p_unlock) = resolve_proc("kernel32.dll", "GlobalUnlock") else { return };
        let open_cb: unsafe extern "system" fn(*mut c_void) -> i32 = core::mem::transmute(p_open);
        let empty_cb: unsafe extern "system" fn() -> i32 = core::mem::transmute(p_empty);
        let set_cb: unsafe extern "system" fn(u32, *mut c_void) -> *mut c_void = core::mem::transmute(p_set);
        let close_cb: unsafe extern "system" fn() -> i32 = core::mem::transmute(p_close);
        let galloc: unsafe extern "system" fn(u32, usize) -> *mut c_void = core::mem::transmute(p_alloc);
        let glock: unsafe extern "system" fn(*mut c_void) -> *mut u16 = core::mem::transmute(p_lock);
        let gunlock: unsafe extern "system" fn(*mut c_void) -> i32 = core::mem::transmute(p_unlock);
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        wide.push(0);
        if open_cb(core::ptr::null_mut()) == 0 {
            return;
        }
        empty_cb();
        let h = galloc(GMEM_MOVEABLE, wide.len() * 2);
        if !h.is_null() {
            let dst = glock(h);
            if !dst.is_null() {
                core::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                gunlock(h);
                set_cb(CF_UNICODETEXT, h);
            }
        }
        close_cb();
    }
    #[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
    {
        let _ = text;
    }
}

fn read_clipboard_utf8() -> String {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    unsafe {
        use core::ffi::c_void;
        use zrox_rt::win32::resolve_proc;
        const CF_UNICODETEXT: u32 = 13;
        let Some(p_open) = resolve_proc("user32.dll", "OpenClipboard") else { return String::new() };
        let Some(p_get) = resolve_proc("user32.dll", "GetClipboardData") else { return String::new() };
        let Some(p_close) = resolve_proc("user32.dll", "CloseClipboard") else { return String::new() };
        let Some(p_lock) = resolve_proc("kernel32.dll", "GlobalLock") else { return String::new() };
        let Some(p_unlock) = resolve_proc("kernel32.dll", "GlobalUnlock") else { return String::new() };
        let open_cb: unsafe extern "system" fn(*mut c_void) -> i32 = core::mem::transmute(p_open);
        let get_cb: unsafe extern "system" fn(u32) -> *mut c_void = core::mem::transmute(p_get);
        let close_cb: unsafe extern "system" fn() -> i32 = core::mem::transmute(p_close);
        let glock: unsafe extern "system" fn(*mut c_void) -> *const u16 = core::mem::transmute(p_lock);
        let gunlock: unsafe extern "system" fn(*mut c_void) -> i32 = core::mem::transmute(p_unlock);
        if open_cb(core::ptr::null_mut()) == 0 {
            return String::new();
        }
        let mut result = String::new();
        let h = get_cb(CF_UNICODETEXT);
        if !h.is_null() {
            let ptr = glock(h);
            if !ptr.is_null() {
                let mut len = 0usize;
                while len < 4096 && *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = core::slice::from_raw_parts(ptr, len);
                result = String::from_utf16_lossy(slice);
                gunlock(h);
            }
        }
        close_cb();
        result
    }
    #[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
    {
        String::new()
    }
}

fn is_bf_rate_key(k: &str) -> bool {
    matches!(
        k,
        "rates_type"
            | "roll_rc_rate"
            | "pitch_rc_rate"
            | "yaw_rc_rate"
            | "roll_srate"
            | "pitch_srate"
            | "yaw_srate"
            | "roll_expo"
            | "pitch_expo"
            | "yaw_expo"
            | "roll_rate_limit"
            | "pitch_rate_limit"
            | "yaw_rate_limit"
            | "thr_mid"
            | "thr_expo"
            | "throttle_mid"
            | "throttle_expo"
    )
}

fn preview_bf_rates(raw: &str) -> (usize, Vec<String>) {
    let mut valid = 0usize;
    let mut lines = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let lower = t.to_ascii_lowercase();
        let is_valid = if let Some(rest) = lower.strip_prefix("set ") {
            if let Some((lhs, rhs)) = rest.split_once('=') {
                is_bf_rate_key(lhs.trim()) && !rhs.trim().is_empty()
            } else {
                false
            }
        } else {
            false
        };
        if is_valid {
            valid += 1;
        }
        if lines.len() < 11 {
            let mut clean = String::new();
            for ch in t.chars().take(54) {
                clean.push(match ch {
                    '\t' | '\n' | '\r' | '|' => ' ',
                    c => c,
                });
            }
            lines.push(clean);
        }
    }
    (valid, lines)
}

/// The left arrow of a value row: where the movie drew it, or a guess from the English text.
fn value_left_chev_x(slot: usize, val: &str) -> f32 {
    if let Some(&(x, _)) = crate::overlay::menu_hits(&format!("v{slot}")).as_deref().and_then(|d| d.first()) {
        return x;
    }
    let mut est_w = 10.0f32;
    for ch in val.chars().map(|c| c.to_ascii_uppercase()) {
        est_w += match ch {
            'I' | '1' | ' ' | '.' | ',' | '%' | ':' | '(' | ')' | '/' | '-' => 8.0,
            'M' | 'W' | 'O' | 'Q' | 'G' | 'D' => 14.2,
            _ => 12.2,
        };
    }
    let val_w = est_w.clamp(36.0, 255.0);
    816.0 - val_w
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
