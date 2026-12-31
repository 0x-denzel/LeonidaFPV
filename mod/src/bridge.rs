//! The block fpvhost.dll shares with this mod (its C twin is `FpvBridge` in fpvhost/fpvhost.c).
//! fpvhost's own thread runs libfpv and writes the drone camera into the game's camera object;
//! this mod only fills in requests and reads status. No calls cross between the two.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
use core::sync::atomic::{AtomicI32, AtomicI64, Ordering};

use zrox::{Error, Result, Vec3};

const MAGIC: u32 = 0x5650_4C46;
const VERSION: u32 = 28;
pub const MAX_SIGNAL_LINES: usize = 320;
pub const SIGNAL_BYTES: usize = 5;
pub const MAX_OPTIONS: usize = 20;
pub const OSD_COLS: usize = 30;
pub const OSD_CELLS: usize = 16 * OSD_COLS;
pub const MAX_PLANES: usize = 48;

/// A surface a line probe hit, valid as a disc of `radius` around `point` (fpvhost.c WorldPlane).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Plane {
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub radius: f32,
    /// 0: the map or something without physics; else an id for the moving thing that was hit.
    pub object: u32,
    /// With `object`: where that thing is and how fast it moves (game world, m and m/s), for
    /// fpvhost to move the disc along between our publishes.
    pub origin: [f32; 3],
    pub velocity: [f32; 3],
    /// With `object`: its rotation, quaternion x, y, z, w (local right, forward, up to game world,
    /// right-handed), and how fast it turns (rad/s, world axes). Identity and zero when unknown.
    pub rotation: [f32; 4],
    pub angular: [f32; 3],
}

pub const CMD_SPAWN: u32 = 1;
#[allow(dead_code)]
pub const CMD_DESPAWN: u32 = 2;
pub const CMD_FLIP: u32 = 3;
pub const CMD_PARK: u32 = 4;
pub const CMD_RESUME: u32 = 5;

pub const STATE_STARTING: i32 = 0;
pub const STATE_READY: i32 = 1;
pub const STATE_FLYING: i32 = 2;
/// The drone is parked: disarmed and silent, it falls and comes to rest, and waits for `resume`.
pub const STATE_PARKED: i32 = 3;

/// Published with the world probes. Zero duration leaves the live camera alone.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CameraStep {
    pub last_lens: [f32; 3],
    pub velocity: [f32; 3],
    pub forward: [f32; 3],
    pub fov: f32,
    pub seconds: f32,
}

#[repr(C)]
pub struct Bridge {
    magic: u32,
    version: u32,
    request: AtomicI32,
    done: AtomicI32,
    command: u32,
    spawn: [f32; 3],
    heading: f32,
    ground: f32,
    camera: AtomicI64,
    writing: AtomicI32,
    state: AtomicI32,
    writes: AtomicI32,
    position: [f32; 3],
    speed_kmh: f32,
    armed: u32,
    message: [u8; 160],
    velocity: [f32; 3],
    world_seq: AtomicI32,
    water: f32,
    has_water: u32,
    plane_count: u32,
    /// The game runs (not paused): the mod's clock (ms, low 32 bits, never 0) at its last tick;
    /// 0 while the game is paused. The host pauses the drone when it is 0 or goes stale.
    game_alive: u32,
    /// `now_us` when the planes were probed, for fpvhost to move them on from there.
    world_us: u64,
    planes: [Plane; MAX_PLANES],
    cell_voltage: f32,
    throttle: f32,
    opt_request: AtomicI32,
    opt_done: AtomicI32,
    opt_index: i32,
    opt_delta: i32,
    menu_seq: AtomicI32,
    opt_count: u32,
    opt_values: [i32; MAX_OPTIONS],
    opt_labels: [[u8; 24]; MAX_OPTIONS],
    opt_texts: [[u8; 40]; MAX_OPTIONS],
    configurator: [u8; 64],
    osd_seq: AtomicI32,
    osd_rows: u32,
    osd: [u8; OSD_CELLS],
    pilot: [f32; 3],
    pilot_valid: u32,
    flags: u32,
    video_noise: f32,
    video_seq: AtomicI32,
    video_line_count: u32,
    video_picture_lines: u32,
    video_roll: f32,
    video_lines: [u8; MAX_SIGNAL_LINES * SIGNAL_BYTES],
    /// Bit 0: libfpv's settings window is open (it has the mouse and keyboard); bit 1: F1 is its key.
    overlay_open: u32,
    /// The drone's props, motors and arms in camera space (fpvhost.c publish_props).
    props_seq: AtomicI32,
    prop_count: u32,
    prop_tan: f32,
    prop_radius: f32,
    prop_blades: u32,
    prop_ducted: u32,
    prop_axes: [f32; 9],
    prop_center: [f32; 3],
    prop_hubs: [f32; 16],
    prop_broken: u32,
    rotation: [f32; 4],
    drone_model: u32,
    /// mod -> host: 0 the drone's camera, 1 the game's own camera (F1), for libfpv's Auto hearing.
    view: u32,
    /// mod -> host: the game's mean wind (wind.rs), m/s, the way the air moves; with `wind_valid`.
    wind: [f32; 3],
    wind_valid: u32,
    /// NUL-terminated UTF-8 profile directory, immutable after host startup.
    data_dir: [u8; 260 * 3],
    cell_count: u32,
    pack_voltage: f32,
    mah_drawn: f32,
    capacity_mah: f32,
    camera_tilt_deg: f32,
    camera_fov_y: f32,
    cam_forward: [f32; 3],
    cam_right: [f32; 3],
    armed_seconds: f32,
    rc_quality: i32,
    arming_disable: [u8; 96],
    signal_strength: f32,
    wind_enabled: u32,
    battery_drain: u32,
    rc_source: u32,
    rc_needs_setup: u32,
    rc_axes: [f32; 4],
    rc_buttons: u32,
    rc_device: [u8; 64],
    active_preset: [u8; 64],
    presets_uptilt: f32,
    host_cmd_seq: AtomicI32,
    host_cmd_done: AtomicI32,
    host_cmd: u32,
    gimbal_axis: i32,
    gimbal_inverted: u32,
    gimbal_analog: u32,
    gimbal_step_deg: f32,
    gimbal_live_deg: f32,
    host_cmd_a: i32,
    host_cmd_b: i32,
    host_cmd_c: i32,
    host_cmd_flags: u32,
    host_cmd_f: [f32; 4],
    cal_min: [f32; 4],
    cal_center: [f32; 4],
    cal_max: [f32; 4],
    raw_axis_count: i32,
    raw_button_count: i32,
    raw_buttons: u32,
    radio_complete: i32,
    raw_axes: [f32; 8],
    stick_deadzone: f32,
    radio_only: u32,
    stick_axes: [i32; 4],
    aux_kind: [i32; 6],
    aux_index: [i32; 6],
    aux_flags: [u32; 6],
    aux_live: [f32; 6],
    rates_valid: i32,
    bf_rates_type: i32,
    bf_rc_rate: [i32; 3],
    bf_srate: [i32; 3],
    bf_expo: [i32; 3],
    bf_limit: [i32; 3],
    bf_thr_mid: i32,
    bf_thr_expo: i32,
    bf_max_dps: [f32; 3],
    rates_status_msg: [u8; 48],
    wizard_active: i32,
    angular_velocity: [f32; 3],
    impact_count: u32,
    rth_state: u32,
    rth_aux_kind: i32,
    rth_aux_index: i32,
    rth_aux_flags: u32,
    // Bridge v20
    camera_step: CameraStep,
    hazard_seq: AtomicI32,
    track_seq: AtomicI32,
    track: Track,
    // Bridge v21
    camera_mode: u32,
    camera_speed: u32,
    /// mod -> host: the camera tilt key held, -1 down, 1 up.
    tilt_input: i32,
    rec_state: u32,
    rec_seconds: u32,
    rec_available: u32,
    rec_aux_kind: i32,
    rec_aux_index: i32,
    rec_aux_flags: u32,
    rec_message: [u8; 68],
    // Bridge v22
    /// Belly touches on walls and ceilings: a count << 2, with the last one's kind (1 wall, 2 ceiling).
    tap: u32,
    /// 0 when it is not a wing, else 1 Acro, 2 Manual, 3 Loiter, 4 Return home.
    wing_mode: u32,
    /// The LED colour chosen: 0 off, then one colour (LED_NAMES). 1 is no longer a choice.
    led_color: u32,
    led_count: u32,
    led_at: [[f32; 3]; 4],
    led_rgb: [u32; 4],
    /// Mod to host: 1 the player sits in the race's drone, 2 libfpv flies it.
    race_in: u32,
    race_state: i32,
    race_route: i32,
    race_time_ms: i32,
    race_target_ms: i32,
    race_pad: u32,
    race_takeover: u32,
    race_image: u64,
    // Bridge v23
    /// 0: the OSD is hidden while a video records.
    rec_osd: u32,
    rec_spare: u32,
    /// 0: the game's own.
    rec_height: u32,
    rec_fps: u32,
    rec_mbps: u32,
    /// 2: the folder window is open.
    rec_ready: u32,
    rec_folder: [u8; 232],
    // Bridge v24
    zoom_input: i32,
    /// 1 to 10 in camera mode, 0 outside it.
    camera_zoom: f32,
    /// 0 off, 1 3x3, 2 diagonals, 3 both.
    camera_grid: u32,
    /// What zooms in and out on the device that flies.
    zoom_kind: [i32; 2],
    zoom_index: [i32; 2],
    /// 0 not asked, 1 asking, 2 this is the latest, 3 failed, else the newer version, 0xMMmmpp.
    update_state: u32,
    // Bridge v25
    /// What tilts up and down on the device that flies.
    tilt_kind: [i32; 2],
    tilt_index: [i32; 2],
    /// Bit 0 zoom in, 1 zoom out, 2 tilt up, 3 tilt down: that axis turned the other way.
    hold_flags: u32,
    // Bridge v26: water (water.h)
    water_state: u32,
    splash_seq: AtomicI32,
    splash_kind: u32,
    splash_at: [f32; 3],
    splash_velocity: [f32; 3],
    splash_heading: f32,
    water_damage: u32,
    // Bridge v28: the OSD the pilot sees while a video without it records
    /// Odd while this writes.
    pilot_seq: AtomicI32,
    /// lib.rs `pilot_osd`, UTF-8, ends with a zero.
    pilot_osd: [u8; PILOT_OSD_BYTES],
}

/// analog.dll takes 2048 (pilot_osd.h).
const PILOT_OSD_BYTES: usize = 2044;

pub const LED_NAMES: [&str; 9] = ["Off", "", "Pink", "Cyan", "Blue", "Orange", "Green", "Red", "Purple"];

pub const REC_ON: u32 = 1;
pub const REC_SAVING: u32 = 2;
pub const REC_FAILED: u32 = 3;

/// What host command 32 sets.
#[derive(Clone, Copy)]
pub enum RecSet {
    Osd,
    Height,
    Fps,
    Mbps,
}

pub struct RecSettings {
    pub osd: bool,
    pub height: u32,
    pub fps: u32,
    pub mbps: u32,
    pub folder: alloc::string::String,
}

#[derive(Clone, Default)]
pub struct RawRadio {
    pub axis_count: i32,
    pub button_count: i32,
    pub raw_buttons: u32,
    pub complete: bool,
    pub raw_axes: [f32; 8],
    pub deadzone: f32,
    pub radio_only: bool,
    pub airmode: bool,
    /// 1 to 4: a gamepad flies with it, and the calibration starts with it.
    pub stick_mode: u8,
    /// The gamepad flies, not a radio: these are its buttons.
    pub pad: bool,
    /// A radio is connected, but the gamepad has the drone armed and keeps it until it disarms.
    pub pad_holds: bool,
    /// After a swap in the air: 1 raise the throttle to take over, 2 lower it, 0 nothing held.
    pub swap_hold: usize,
    pub wheel_seq: i16,
    pub stick_axes: [i32; 4],
    pub aux_kind: [i32; 6],
    pub aux_index: [i32; 6],
    pub aux_flags: [u32; 6],
    pub aux_live: [f32; 6],
    pub wizard_active: bool,
}

#[derive(Clone, Default)]
pub struct LiveRates {
    pub valid: bool,
    pub rates_type: i32,
    pub rc_rate: [i32; 3],
    pub srate: [i32; 3],
    pub expo: [i32; 3],
    pub limit: [i32; 3],
    pub thr_mid: i32,
    pub thr_expo: i32,
    pub max_dps: [f32; 3],
    pub status: alloc::string::String,
}

/// Live drone telemetry published by fpvhost for DJI Goggles 3 / O4 OSD rendering.
#[derive(Clone, Default)]
pub struct DjiTelemetry {
    pub flags: u32,
    pub cell_count: u32,
    pub cell_voltage: f32,
    pub pack_voltage: f32,
    pub mah_drawn: f32,
    pub capacity_mah: f32,
    pub camera_tilt_deg: f32,
    pub camera_fov_y: f32,
    pub cam_forward: [f32; 3],
    pub cam_right: [f32; 3],
    pub armed_seconds: f32,
    pub rc_quality: i32,
    pub arming_disable: alloc::string::String,
    pub signal_strength: f32,
    pub video_noise: f32,
    pub speed_kmh: f32,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub rotation: [f32; 4],
    /// Camera mode's speed while it is on: 0 Cine, 1 Normal, 2 Sport.
    pub camera_mode: Option<u32>,
    /// The length of the video being recorded.
    pub rec_seconds: Option<u32>,
    /// Camera mode's zoom, 1 to 10.
    pub zoom: Option<f32>,
}

/// One coherent snapshot for the recorded aircraft. No member participates
/// in the live world's physics, surface probes or radio state.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Track {
    pub mode: u32,
    pub flags: u32,
    pub at: [f32; 3],
    pub rotation: [f32; 4],
    pub lens: [f32; 3],
    pub speed: f32,
    pub volts: f32,
    pub altitude: f32,
    pub rate: f32,
    pub whoop: u32,
    tan: f32,
    radius: f32,
    blades: u32,
    ducted: u32,
    axes: [f32; 9],
    center: [f32; 3],
    hubs: [f32; 16],
    broken: u32,
}

impl Track {
    pub const GOGGLES: u32 = 1;
    pub const FREE: u32 = 2;

    pub fn watching(&self) -> bool {
        matches!(self.mode, Self::GOGGLES | Self::FREE)
    }

    pub fn props(&self) -> Option<Props> {
        if !(0.001..0.5).contains(&self.radius) || !(2..=6).contains(&self.blades)
            || !self.tan.is_finite()
            || !self.axes.iter().chain(&self.center).chain(&self.hubs).all(|v| v.is_finite())
        {
            return None;
        }
        Some(Props {
            tan: self.tan,
            radius: self.radius,
            blades: self.blades,
            ducted: self.ducted != 0,
            axes: self.axes,
            center: self.center,
            hubs: self.hubs,
            broken: self.broken,
        })
    }
}


/// The drone's own props as the onboard camera sees them. Camera space: x right, y up,
/// z forward, metres.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Props {
    /// tan of half the vertical field of view.
    pub tan: f32,
    pub radius: f32,
    pub blades: u32,
    pub ducted: bool,
    /// The drone's right, forward and up axes.
    pub axes: [f32; 9],
    pub center: [f32; 3],
    /// Per motor: hub x, y, z and rpm (+ turns from right toward forward).
    /// On wings, the pusher occupies 0..4 and elements 4 and 5 are
    /// actual left and right servo travel, from -1 (down) to +1 (up).
    pub hubs: [f32; 16],
    pub broken: u32,
}

impl Props {
    /// v16 extension. Bit 31 marks a wing, bit 30 selects the GT, bit 29 disables LEDs. Bits 0..3
    /// keep their original damaged-prop meaning.
    pub fn wing(&self) -> bool {
        self.broken & (1 << 31) != 0
    }

    pub fn mojito(&self) -> bool {
        self.wing() && self.broken & (1 << 30) != 0
    }

    pub fn leds_off(&self) -> bool {
        self.wing() && self.broken & (1 << 29) != 0
    }

    fn matches_count(&self, count: u32) -> bool {
        if self.wing() { count == 1 } else { count == 4 }
    }

    pub fn five_inch_or_larger(&self) -> bool {
        !self.wing() && !self.ducted && self.radius.is_finite() && self.radius >= 0.060
    }

    /// Live prop radius in metres. Includes 5.1-inch racers and excludes ducted whoops.
    pub fn five_inch(&self) -> bool {
        self.five_inch_or_larger() && self.radius <= 0.0675
    }

    /// Undo the camera-space transform. The flight model and the contact
    /// probes both use body axes, independently of the pilot's camera tilt.
    pub fn motor_offset(&self, i: usize) -> [f32; 3] {
        [0, 3, 6].map(|a| (0..3).map(|k| (self.hubs[4 * i + k] - self.center[k]) * self.axes[a + k]).sum())
    }
}

/// The menu's rows as the host published them.
#[derive(Clone, Default, PartialEq)]
pub struct MenuRows {
    pub values: alloc::vec::Vec<i32>,
    pub labels: alloc::vec::Vec<alloc::string::String>,
    pub texts: alloc::vec::Vec<alloc::string::String>,
}

/// Option rows (fpvhost.c O_*).
pub const OPT_PRESET: usize = 0;
pub const OPT_VIDEO: usize = 1;
pub const OPT_ASPECT: usize = 2;
pub const OPT_OSD: usize = 3;
pub const OPT_TILT: usize = 4;
pub const OPT_FOV: usize = 5;
pub const OPT_RATES: usize = 6;
pub const OPT_THR_EXPO: usize = 7;
pub const OPT_HEAR: usize = 8;
pub const OPT_MOTOR_VOL: usize = 9;
pub const OPT_BEEP_VOL: usize = 10;
pub const OPT_WIND_VOL: usize = 11;
pub const OPT_TONE: usize = 12;
pub const OPT_PROPS: usize = 13;
pub const OPT_SIGNAL_LOSS: usize = 14;
pub const OPT_CONFIGURATOR: usize = 15;
pub const OPT_PHYSICS: usize = 16;
pub const OPT_PILOT_GEAR: usize = 17;
/// War mode: the war drone only, and it explodes on vehicles and people (war.rs).
pub const OPT_WAR_MODE: usize = 18;
pub const OPT_NPC_REACTIONS: usize = 19;
/// fpv_drone_flags bits mirrored from libfpv.h.
pub const FLAG_ARMED: u32 = 1 << 0;
pub const FLAG_FAILSAFE: u32 = 1 << 1;
pub const FLAG_CRASHED: u32 = 1 << 2;
pub const FLAG_ON_GROUND: u32 = 1 << 5;
pub const FLAG_MODE_ANGLE: u32 = 1 << 6;
pub const FLAG_MODE_HORIZON: u32 = 1 << 7;
pub const FLAG_TURTLE: u32 = 1 << 8;
/// fpv_drone_flags: the pilot's OSD disable switch is on.
pub const FLAG_OSD_DISABLED: u32 = 1 << 9;
/// fpv_drone_flags: libfpv hears the drone from the pilot (its "Hear the drone from" setting and
/// the view): the game's own sound is then heard from the character too.
pub const FLAG_HEARD_FROM_PILOT: u32 = 1 << 12;

const _: () = {
    assert!(core::mem::size_of::<Plane>() == 84);
    assert!(core::mem::offset_of!(Plane, rotation) == 56);
    assert!(core::mem::offset_of!(Plane, angular) == 72);
    assert!(core::mem::offset_of!(Bridge, camera) == 40);
    assert!(core::mem::offset_of!(Bridge, writing) == 48);
    assert!(core::mem::offset_of!(Bridge, message) == 80);
    assert!(core::mem::offset_of!(Bridge, world_seq) == 252);
    assert!(core::mem::offset_of!(Bridge, world_us) == 272);
    assert!(core::mem::offset_of!(Bridge, planes) == 280);
    assert!(core::mem::offset_of!(Bridge, opt_request) == 4320);
    assert!(core::mem::offset_of!(Bridge, opt_values) == 4344);
    assert!(core::mem::offset_of!(Bridge, opt_labels) == 4424);
    assert!(core::mem::offset_of!(Bridge, opt_texts) == 4904);
    assert!(core::mem::offset_of!(Bridge, configurator) == 5704);
    assert!(core::mem::offset_of!(Bridge, osd_seq) == 5768);
    assert!(core::mem::offset_of!(Bridge, osd) == 5776);
    assert!(core::mem::offset_of!(Bridge, pilot) == 6256);
    assert!(core::mem::offset_of!(Bridge, video_seq) == 6280);
    assert!(core::mem::offset_of!(Bridge, video_lines) == 6296);
    assert!(core::mem::offset_of!(Bridge, overlay_open) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES);
    assert!(core::mem::offset_of!(Bridge, wind_enabled) == 9016);
    assert!(core::mem::offset_of!(Bridge, host_cmd_seq) == 9184);
    assert!(core::mem::offset_of!(Bridge, props_seq) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 4);
    assert!(core::mem::offset_of!(Bridge, prop_hubs) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 76);
    assert!(core::mem::offset_of!(Bridge, rotation) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 144);
    assert!(core::mem::offset_of!(Bridge, view) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 164);
    assert!(core::mem::offset_of!(Bridge, wind) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 168);
    assert!(core::mem::offset_of!(Bridge, data_dir) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 184);
    assert!(core::mem::offset_of!(Bridge, cell_count) == 8860);
    assert!(core::mem::offset_of!(Bridge, pack_voltage) == 8864);
    assert!(core::mem::offset_of!(Bridge, arming_disable) == 8916);
    assert!(core::mem::offset_of!(Bridge, gimbal_axis) == 9196);
    assert!(core::mem::offset_of!(Bridge, host_cmd_a) == 9216);
    assert!(core::mem::offset_of!(Bridge, raw_axis_count) == 9296);
    assert!(core::mem::offset_of!(Bridge, rates_valid) == 9464);
    assert!(core::mem::offset_of!(Bridge, wizard_active) == 9588);
    assert!(core::mem::offset_of!(Bridge, angular_velocity) == 9592);
    assert!(core::mem::offset_of!(Bridge, impact_count) == 9604);
    assert!(core::mem::offset_of!(Bridge, rth_state) == 9608);
    assert!(core::mem::offset_of!(Bridge, rth_aux_flags) == 9620);
    assert!(core::mem::size_of::<CameraStep>() == 44);
    assert!(core::mem::offset_of!(Bridge, camera_step) == 9624);
    assert!(core::mem::offset_of!(Bridge, hazard_seq) == 9668);
    assert!(core::mem::offset_of!(Bridge, track) == 9676);
    assert!(core::mem::size_of::<Track>() == 200);
    assert!(core::mem::offset_of!(Bridge, camera_mode) == 9876);
    assert!(core::mem::offset_of!(Bridge, rec_message) == 9912);
    assert!(core::mem::offset_of!(Bridge, tap) == 9980);
    assert!(core::mem::offset_of!(Bridge, led_color) == 9988);
    assert!(core::mem::offset_of!(Bridge, race_in) == 10060);
    assert!(core::mem::offset_of!(Bridge, race_image) == 10088);
    assert!(core::mem::offset_of!(Bridge, rec_osd) == 10096);
    assert!(core::mem::offset_of!(Bridge, zoom_input) == 10352);
    assert!(core::mem::offset_of!(Bridge, water_state) == 10404);
    assert!(core::mem::offset_of!(Bridge, pilot_seq) == 10448);
    assert!(core::mem::size_of::<Bridge>() == 12496);
};

pub const WATER_SINKS: u32 = 1;

static mut BRIDGE: usize = 0;

/// Remembers the bridge address the loader put in our config.
pub fn set(address: u64) {
    // SAFETY: written once while the mod registers, before any reader runs.
    unsafe { BRIDGE = address as usize };
}

pub fn get() -> Result<&'static Bridge> {
    // SAFETY: set once during registration.
    let at = unsafe { BRIDGE };
    if at == 0 {
        return Err(Error::Refused("fpvhost is not running (no bridge in the config)"));
    }
    // SAFETY: the loader got this address from fpvhost, which keeps the block for the process'
    // life. Fields the host writes are only read through atomics or volatile reads.
    // Check the common header before borrowing the full block. Older hosts have a shorter tail.
    let b = at as *const Bridge;
    if unsafe { read_volatile(addr_of!((*b).magic)) } != MAGIC || unsafe { read_volatile(addr_of!((*b).version)) } != VERSION {
        return Err(Error::Refused("fpvhost.dll is a different version than this mod"));
    }
    Ok(unsafe { &*b })
}

impl Bridge {
    pub fn data_dir(&self) -> Option<&str> {
        let dir = core::ffi::CStr::from_bytes_until_nul(&self.data_dir).ok()?.to_str().ok()?;
        (!dir.is_empty()).then_some(dir)
    }

    fn raw(&self) -> *mut Bridge {
        self as *const Bridge as *mut Bridge
    }

    pub fn state(&self) -> i32 {
        self.state.load(Ordering::Acquire)
    }

    /// Whether the host has handled every request so far.
    pub fn idle(&self) -> bool {
        self.done.load(Ordering::Acquire) == self.request.load(Ordering::Acquire)
    }

    pub fn spawn(&self, at: Vec3, heading: f32, ground: f32) {
        let p = self.raw();
        // SAFETY: the host reads these only after `request` changes (SeqCst below).
        unsafe {
            write_volatile(addr_of_mut!((*p).spawn), [at.x, at.y, at.z]);
            write_volatile(addr_of_mut!((*p).heading), heading);
            write_volatile(addr_of_mut!((*p).ground), ground);
            write_volatile(addr_of_mut!((*p).command), CMD_SPAWN);
        }
        self.request.fetch_add(1, Ordering::SeqCst);
    }

    /// Tells the host whether the game is running (each tick) or paused.
    pub fn set_game_running(&self, running: bool) {
        let v = if running { (zrox_rt::sys::now_ms() as u32) | 1 } else { 0 };
        // SAFETY: a plain u32 the host only reads.
        unsafe { write_volatile(addr_of_mut!((*self.raw()).game_alive), v) };
    }

    pub fn flip(&self) {
        // SAFETY: as in `spawn`.
        unsafe { write_volatile(addr_of_mut!((*self.raw()).command), CMD_FLIP) };
        self.request.fetch_add(1, Ordering::SeqCst);
    }

    fn command(&self, command: u32) {
        // SAFETY: as in `spawn`.
        unsafe { write_volatile(addr_of_mut!((*self.raw()).command), command) };
        self.request.fetch_add(1, Ordering::SeqCst);
    }

    /// Disarms the drone on idle sticks and silences it; it falls to rest and waits for `resume`.
    pub fn park(&self) {
        self.command(CMD_PARK);
    }

    /// Flies the parked drone on from where it rests.
    pub fn resume(&self) {
        self.command(CMD_RESUME);
    }

    #[allow(dead_code)]
    pub fn despawn(&self) {
        // SAFETY: as in `spawn`.
        unsafe { write_volatile(addr_of_mut!((*self.raw()).command), CMD_DESPAWN) };
        self.request.fetch_add(1, Ordering::SeqCst);
    }

    /// Lets the host write the drone camera into this camera object.
    pub fn attach_camera(&self, object: usize) {
        self.camera.store(object as i64, Ordering::SeqCst);
    }

    /// Stops the host writing the camera object, and waits for a write in progress to finish.
    /// True once no write is in progress: the game may then destroy the camera. False if the host
    /// was still inside a write when the wait gave up (its thread stalled): the camera must then
    /// be left alive, since the host may still write it.
    #[must_use]
    pub fn detach_camera(&self) -> bool {
        self.camera.store(0, Ordering::SeqCst);
        let mut spins = 0u32;
        while self.writing.load(Ordering::SeqCst) != 0 {
            if spins >= 50_000_000 {
                return false;
            }
            core::hint::spin_loop();
            spins += 1;
        }
        true
    }

    pub fn writes(&self) -> i32 {
        self.writes.load(Ordering::Relaxed)
    }

    pub fn hazards(&self) -> i32 {
        self.hazard_seq.load(Ordering::Acquire)
    }

    /// Keep the preceding snapshot if a concurrent publication wins every retry.
    pub fn track(&self) -> Option<Track> {
        for _ in 0..8 {
            let seq = self.track_seq.load(Ordering::Acquire);
            if seq & 1 != 0 { continue; }
            // SAFETY: repr(C), all bit patterns valid, bracketed by the host sequence.
            let track = unsafe { read_volatile(addr_of!(self.track)) };
            core::sync::atomic::fence(Ordering::Acquire);
            if self.track_seq.load(Ordering::Relaxed) == seq { return Some(track); }
        }
        None
    }

    pub fn position(&self) -> Vec3 {
        // SAFETY: plain floats the host updates; a torn read only mixes two recent positions.
        let p = unsafe { read_volatile(addr_of!(self.position)) };
        Vec3::new(p[0], p[1], p[2])
    }

    /// The drone's attitude, quaternion (x, y, z, w); a torn read is a few ms stale, not wrong.
    pub fn rotation(&self) -> [f32; 4] {
        unsafe { read_volatile(addr_of!(self.rotation)) }
    }

    /// leonidafpv.ini drone_model: 0 none, 1 the game's drone prop where the drone flies.
    pub fn drone_model(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.drone_model)) }
    }

    pub fn velocity(&self) -> Vec3 {
        let v = unsafe { read_volatile(addr_of!(self.velocity)) };
        Vec3::new(v[0], v[1], v[2])
    }

    /// Publishes the surfaces around the drone. The host copies a set only when `world_seq` is
    /// even and unchanged across its copy.
    pub fn publish_world(&self, planes: &[Plane], water: Option<f32>, step: Option<CameraStep>) {
        let p = self.raw();
        let n = planes.len().min(MAX_PLANES);
        self.world_seq.fetch_add(1, Ordering::SeqCst);
        // SAFETY: the host ignores the block while world_seq is odd.
        unsafe {
            for (i, plane) in planes[..n].iter().enumerate() {
                write_volatile(addr_of_mut!((*p).planes[i]), *plane);
            }
            write_volatile(addr_of_mut!((*p).plane_count), n as u32);
            // Stamped with when the probes started (the poses' moment), not now: the probes take a
            // few milliseconds, and a late stamp put moving things behind where they were, by
            // more the faster they went (a drone on a bus that pulls away hops back).
            let now = zrox_rt::sys::now_us();
            let probed = crate::world::probed_us();
            let stamp = if probed != 0 && probed <= now && now - probed < 100_000 { probed } else { now };
            write_volatile(addr_of_mut!((*p).world_us), stamp);
            write_volatile(addr_of_mut!((*p).camera_step), step.unwrap_or_default());
            write_volatile(addr_of_mut!((*p).water), water.unwrap_or(0.0));
            write_volatile(addr_of_mut!((*p).has_water), water.is_some() as u32);
        }
        self.world_seq.fetch_add(1, Ordering::SeqCst);
    }

    pub fn cell_voltage(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.cell_voltage)) }
    }

    #[allow(dead_code)]
    pub fn throttle(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.throttle)) }
    }

    pub fn speed_kmh(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.speed_kmh)) }
    }

    pub fn armed(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.armed)) != 0 }
    }

    pub fn options_idle(&self) -> bool {
        self.opt_done.load(Ordering::Acquire) == self.opt_request.load(Ordering::Acquire)
    }

    /// Asks the host to change option index by delta (0: the row's action).
    pub fn change_option(&self, index: usize, delta: i32) {
        let p = self.raw();
        // SAFETY: the host reads these only after opt_request changes.
        unsafe {
            write_volatile(addr_of_mut!((*p).opt_index), index as i32);
            write_volatile(addr_of_mut!((*p).opt_delta), delta);
        }
        self.opt_request.fetch_add(1, Ordering::SeqCst);
    }

    /// The menu rows, if a whole set could be read.
    pub fn menu_rows(&self) -> Option<MenuRows> {
        let s1 = self.menu_seq.load(Ordering::Acquire);
        if s1 & 1 != 0 || s1 == 0 {
            return None;
        }
        // SAFETY: plain data the host rewrites only while menu_seq is odd; checked below.
        let (count, values, labels, texts) = unsafe {
            (
                read_volatile(addr_of!(self.opt_count)) as usize,
                read_volatile(addr_of!(self.opt_values)),
                read_volatile(addr_of!(self.opt_labels)),
                read_volatile(addr_of!(self.opt_texts)),
            )
        };
        if self.menu_seq.load(Ordering::Acquire) != s1 {
            return None;
        }
        let n = count.min(MAX_OPTIONS);
        Some(MenuRows {
            values: values[..n].to_vec(),
            labels: labels[..n].iter().map(|l| text(l)).collect(),
            texts: texts[..n].iter().map(|l| text(l)).collect(),
        })
    }

    /// Betaflight's OSD characters and the rows it shows, with the sequence they came with.
    pub fn osd(&self, out: &mut [u8; OSD_CELLS]) -> Option<(i32, usize)> {
        // The host's write takes well under a microsecond: a few tries always find a whole set.
        (0..8).find_map(|_| self.osd_once(out))
    }

    fn osd_once(&self, out: &mut [u8; OSD_CELLS]) -> Option<(i32, usize)> {
        let s1 = self.osd_seq.load(Ordering::Acquire);
        if s1 & 1 != 0 || s1 == 0 {
            return None;
        }
        // SAFETY: as in menu_rows.
        let (cells, rows) = unsafe { (read_volatile(addr_of!(self.osd)), read_volatile(addr_of!(self.osd_rows))) };
        if self.osd_seq.load(Ordering::Acquire) != s1 {
            return None;
        }
        *out = cells;
        Some((s1, (rows as usize).clamp(1, 16)))
    }

    pub fn set_pilot(&self, feet: Option<Vec3>) {
        let p = self.raw();
        // SAFETY: plain floats; a torn read only mixes two recent positions.
        unsafe {
            if let Some(f) = feet {
                write_volatile(addr_of_mut!((*p).pilot), [f.x, f.y, f.z]);
            }
            write_volatile(addr_of_mut!((*p).pilot_valid), feet.is_some() as u32);
        }
    }

    /// The wind the drone flies in (m/s, the way the air moves; x east, y north). None: still air.
    pub fn set_wind(&self, wind: Option<[f32; 2]>) {
        let p = self.raw();
        // SAFETY: plain floats; a torn read only mixes two means a tick apart.
        unsafe {
            if let Some([x, y]) = wind {
                write_volatile(addr_of_mut!((*p).wind), [x, y, 0.0]);
            }
            write_volatile(addr_of_mut!((*p).wind_valid), wind.is_some() as u32);
        }
    }

    /// The analog signal of the last field (fpvhost.c publish_signal): its sequence, the lines
    /// (picture first), how many are picture, and the roll. None while there is none.
    pub fn signal(&self, out: &mut alloc::vec::Vec<u8>) -> Option<(i32, usize, usize, f32)> {
        for _ in 0..8 {
            let s1 = self.video_seq.load(Ordering::Acquire);
            if s1 & 1 != 0 {
                continue;
            }
            // SAFETY: as in menu_rows.
            let (n, pic, roll) = unsafe {
                (
                    read_volatile(addr_of!(self.video_line_count)) as usize,
                    read_volatile(addr_of!(self.video_picture_lines)) as usize,
                    read_volatile(addr_of!(self.video_roll)),
                )
            };
            let n = n.min(MAX_SIGNAL_LINES);
            out.clear();
            let base = addr_of!(self.video_lines) as *const u8;
            for i in 0..n * SIGNAL_BYTES {
                out.push(unsafe { read_volatile(base.add(i)) });
            }
            if self.video_seq.load(Ordering::Acquire) != s1 {
                continue;
            }
            return if n == 0 { None } else { Some((s1, n, pic.min(n), roll)) };
        }
        None
    }

    /// Frame geometry for the reflection prop and optional in-view blades.
    pub fn props(&self) -> Option<Props> {
        for _ in 0..8 {
            let s1 = self.props_seq.load(Ordering::Acquire);
            if s1 & 1 != 0 {
                continue;
            }
            // SAFETY: as in menu_rows.
            let (count, p) = unsafe {
                (
                    read_volatile(addr_of!(self.prop_count)),
                    Props {
                        tan: read_volatile(addr_of!(self.prop_tan)),
                        radius: read_volatile(addr_of!(self.prop_radius)),
                        blades: read_volatile(addr_of!(self.prop_blades)),
                        ducted: read_volatile(addr_of!(self.prop_ducted)) != 0,
                        axes: read_volatile(addr_of!(self.prop_axes)),
                        center: read_volatile(addr_of!(self.prop_center)),
                        hubs: read_volatile(addr_of!(self.prop_hubs)),
                        broken: read_volatile(addr_of!(self.prop_broken)),
                    },
                )
            };
            if self.props_seq.load(Ordering::Acquire) != s1 {
                continue;
            }
            return p.matches_count(count).then_some(p);
        }
        None
    }

    pub fn video_noise(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.video_noise)) }
    }

    /// Whether libfpv's settings window is open (fpvhost ui.c).
    pub fn overlay_open(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.overlay_open)) & 1 != 0 }
    }

    /// Whether the player picked F1 as libfpv's settings key: it then opens the window, not the outside view.
    pub fn f1_is_settings_key(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.overlay_open)) & 2 != 0 }
    }

    /// Tells fpvhost which view shows: the game's own camera (F1) or the drone's.
    pub fn set_view(&self, outside: bool) {
        // SAFETY: a plain u32 the host only reads.
        unsafe { write_volatile(addr_of_mut!((*self.raw()).view), outside as u32) }
    }

    pub fn flags(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.flags)) }
    }

    pub fn dji_telemetry(&self) -> DjiTelemetry {
        unsafe {
            let disable = read_volatile(addr_of!(self.arming_disable));
            DjiTelemetry {
                flags: read_volatile(addr_of!(self.flags)),
                cell_count: read_volatile(addr_of!(self.cell_count)),
                cell_voltage: read_volatile(addr_of!(self.cell_voltage)),
                pack_voltage: read_volatile(addr_of!(self.pack_voltage)),
                mah_drawn: read_volatile(addr_of!(self.mah_drawn)),
                capacity_mah: read_volatile(addr_of!(self.capacity_mah)),
                camera_tilt_deg: read_volatile(addr_of!(self.camera_tilt_deg)),
                camera_fov_y: read_volatile(addr_of!(self.camera_fov_y)),
                cam_forward: read_volatile(addr_of!(self.cam_forward)),
                cam_right: read_volatile(addr_of!(self.cam_right)),
                armed_seconds: read_volatile(addr_of!(self.armed_seconds)),
                rc_quality: read_volatile(addr_of!(self.rc_quality)),
                arming_disable: text(&disable),
                signal_strength: read_volatile(addr_of!(self.signal_strength)),
                video_noise: read_volatile(addr_of!(self.video_noise)),
                speed_kmh: read_volatile(addr_of!(self.speed_kmh)),
                position: read_volatile(addr_of!(self.position)),
                velocity: read_volatile(addr_of!(self.velocity)),
                rotation: read_volatile(addr_of!(self.rotation)),
                camera_mode: self.camera_mode(),
                rec_seconds: (self.rec_state() == REC_ON).then(|| read_volatile(addr_of!(self.rec_seconds))),
                zoom: self.camera_zoom(),
            }
        }
    }

    pub fn rc_live(&self) -> (u32, bool, [f32; 4], u32, alloc::string::String) {
        unsafe {
            let dev = read_volatile(addr_of!(self.rc_device));
            (
                read_volatile(addr_of!(self.rc_source)),
                // A gamepad (source 2) needs no calibration, whatever radio was set up before.
                read_volatile(addr_of!(self.rc_needs_setup)) != 0 && read_volatile(addr_of!(self.rc_source)) != 2,
                read_volatile(addr_of!(self.rc_axes)),
                read_volatile(addr_of!(self.rc_buttons)),
                text(&dev),
            )
        }
    }

    pub fn gimbal_info(&self) -> (i32, bool, bool, f32, f32) {
        unsafe {
            (
                read_volatile(addr_of!(self.gimbal_axis)),
                read_volatile(addr_of!(self.gimbal_inverted)) != 0,
                read_volatile(addr_of!(self.gimbal_analog)) != 0,
                read_volatile(addr_of!(self.gimbal_step_deg)),
                read_volatile(addr_of!(self.gimbal_live_deg)),
            )
        }
    }

    pub fn wind_enabled(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.wind_enabled)) != 0 }
    }

    pub fn battery_drain(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.battery_drain)) != 0 }
    }

    #[allow(dead_code)]
    pub fn active_preset(&self) -> alloc::string::String {
        let p = unsafe { read_volatile(addr_of!(self.active_preset)) };
        text(&p)
    }

    pub fn presets_uptilt(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.presets_uptilt)) }
    }

    pub fn send_host_cmd(&self, cmd: u32) {
        let p = self.raw();
        unsafe {
            write_volatile(addr_of_mut!((*p).host_cmd), cmd);
        }
        self.host_cmd_seq.fetch_add(1, Ordering::SeqCst);
    }

    pub fn send_host_cmd_args(&self, cmd: u32, a: i32, b: i32, c: i32, flags: u32, f: [f32; 4]) {
        let p = self.raw();
        unsafe {
            write_volatile(addr_of_mut!((*p).host_cmd_a), a);
            write_volatile(addr_of_mut!((*p).host_cmd_b), b);
            write_volatile(addr_of_mut!((*p).host_cmd_c), c);
            write_volatile(addr_of_mut!((*p).host_cmd_flags), flags);
            write_volatile(addr_of_mut!((*p).host_cmd_f), f);
            write_volatile(addr_of_mut!((*p).host_cmd), cmd);
        }
        self.host_cmd_seq.fetch_add(1, Ordering::SeqCst);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn send_calibration(
        &self,
        stick_axes: [i32; 4],
        inv_mask: u32,
        cal_min: [f32; 4],
        cal_center: [f32; 4],
        cal_max: [f32; 4],
        deadzone: f32,
        gimbal_axis: i32,
        gimbal_center: f32,
        gimbal_min: f32,
        gimbal_max: f32,
    ) {
        let mut packed: u32 = 0;
        for (k, &ax) in stick_axes.iter().enumerate() {
            let byte = (ax.clamp(-127, 127) as i8) as u8 as u32;
            packed |= byte << (k * 8);
        }
        let p = self.raw();
        unsafe {
            write_volatile(addr_of_mut!((*p).cal_min), cal_min);
            write_volatile(addr_of_mut!((*p).cal_center), cal_center);
            write_volatile(addr_of_mut!((*p).cal_max), cal_max);
        }
        self.send_host_cmd_args(
            9,
            packed as i32,
            inv_mask as i32,
            gimbal_axis,
            0,
            [deadzone, gimbal_center, gimbal_min, gimbal_max],
        );
    }

    pub fn raw_radio(&self) -> RawRadio {
        unsafe {
            let ro = read_volatile(addr_of!(self.radio_only));
            RawRadio {
                axis_count: read_volatile(addr_of!(self.raw_axis_count)),
                button_count: read_volatile(addr_of!(self.raw_button_count)),
                raw_buttons: read_volatile(addr_of!(self.raw_buttons)),
                complete: read_volatile(addr_of!(self.radio_complete)) != 0,
                raw_axes: read_volatile(addr_of!(self.raw_axes)),
                deadzone: read_volatile(addr_of!(self.stick_deadzone)),
                radio_only: (ro & 1) != 0,
                airmode: (ro & 2) != 0,
                stick_mode: ((ro >> 6) & 3) as u8 + 1,
                pad: (ro & 4) != 0,
                pad_holds: (ro & 8) != 0,
                swap_hold: ((ro >> 4) & 3) as usize,
                wheel_seq: (ro >> 16) as u16 as i16,
                stick_axes: read_volatile(addr_of!(self.stick_axes)),
                aux_kind: read_volatile(addr_of!(self.aux_kind)),
                aux_index: read_volatile(addr_of!(self.aux_index)),
                aux_flags: read_volatile(addr_of!(self.aux_flags)),
                aux_live: read_volatile(addr_of!(self.aux_live)),
                wizard_active: read_volatile(addr_of!(self.wizard_active)) != 0,
            }
        }
    }

    pub fn live_rates(&self) -> LiveRates {
        unsafe {
            let msg = read_volatile(addr_of!(self.rates_status_msg));
            LiveRates {
                valid: read_volatile(addr_of!(self.rates_valid)) != 0,
                rates_type: read_volatile(addr_of!(self.bf_rates_type)),
                rc_rate: read_volatile(addr_of!(self.bf_rc_rate)),
                srate: read_volatile(addr_of!(self.bf_srate)),
                expo: read_volatile(addr_of!(self.bf_expo)),
                limit: read_volatile(addr_of!(self.bf_limit)),
                thr_mid: read_volatile(addr_of!(self.bf_thr_mid)),
                thr_expo: read_volatile(addr_of!(self.bf_thr_expo)),
                max_dps: read_volatile(addr_of!(self.bf_max_dps)),
                status: text(&msg),
            }
        }
    }

    pub fn angular_velocity(&self) -> [f32; 3] {
        unsafe { read_volatile(addr_of!(self.angular_velocity)) }
    }

    pub fn impact_count(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.impact_count)) }
    }

    pub fn tap(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.tap)) }
    }

    pub fn throttle_stick(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.rc_axes))[2] }
    }

    /// The camera's live tilt on the frame, degrees.
    pub fn uptilt(&self) -> f32 {
        unsafe { read_volatile(addr_of!(self.gimbal_live_deg)) }
    }

    pub fn rth_state(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.rth_state)) }
    }

    pub fn rth_binding(&self) -> (i32, i32, u32) {
        unsafe {
            (
                read_volatile(addr_of!(self.rth_aux_kind)),
                read_volatile(addr_of!(self.rth_aux_index)),
                read_volatile(addr_of!(self.rth_aux_flags)),
            )
        }
    }

    pub fn toggle_rth(&self) {
        self.send_host_cmd(19);
    }

    /// Camera mode's speed (0 Cine, 1 Normal, 2 Sport) while it is on.
    pub fn camera_mode(&self) -> Option<u32> {
        unsafe { (read_volatile(addr_of!(self.camera_mode)) != 0).then(|| read_volatile(addr_of!(self.camera_speed)).min(2)) }
    }

    /// On an INAV wing: 0 Acro, 1 Manual, 2 Loiter, 3 Return home.
    pub fn wing_mode(&self) -> Option<i32> {
        match unsafe { read_volatile(addr_of!(self.wing_mode)) } {
            n @ 1..=4 => Some(n as i32 - 1),
            _ => None,
        }
    }

    /// How many of the lights to draw, where on the drone and in what colour.
    pub fn led_lights(&self) -> (usize, [[f32; 3]; 4], [u32; 4]) {
        unsafe {
            (
                read_volatile(addr_of!(self.led_count)).min(4) as usize,
                read_volatile(addr_of!(self.led_at)),
                read_volatile(addr_of!(self.led_rgb)),
            )
        }
    }

    pub fn led_color(&self) -> usize {
        (unsafe { read_volatile(addr_of!(self.led_color)) } as usize).min(LED_NAMES.len() - 1)
    }

    pub fn set_led_color(&self, choice: i32) {
        self.send_host_cmd_args(29, choice, 0, 0, 0, [0.0; 4]);
    }

    /// Whether the player sits in the race's drone, and whether libfpv flies it.
    pub fn set_race_in(&self, seated: bool, flown: bool) {
        let p = self.raw();
        unsafe {
            write_volatile(addr_of_mut!((*p).race_image), zrox::hooks::game_base() as u64);
            write_volatile(addr_of_mut!((*p).race_in), seated as u32 | (flown as u32) << 1);
        }
    }

    /// The game's race state, -1 while it isn't known (race_run.rs).
    pub fn race_state(&self) -> i32 {
        unsafe { read_volatile(addr_of!(self.race_state)) }
    }

    /// The route (0 free flight), the game's final time and its time to beat (ms).
    pub fn race_times(&self) -> (i32, i32, i32) {
        unsafe {
            (
                read_volatile(addr_of!(self.race_route)),
                read_volatile(addr_of!(self.race_time_ms)),
                read_volatile(addr_of!(self.race_target_ms)),
            )
        }
    }

    pub fn race_takeover(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.race_takeover)) != 0 }
    }

    pub fn set_race_takeover(&self, on: bool) {
        self.send_host_cmd_args(31, on as i32, 0, 0, 0, [0.0; 4]);
    }

    /// WATER_SINKS while a drone that water killed goes down, 2 while it is held in the air after.
    pub fn water_state(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.water_state)) }
    }

    pub fn splash_seq(&self) -> i32 {
        self.splash_seq.load(Ordering::Acquire)
    }

    /// The last splash: where, the drone's velocity and heading, with the jet, and whether water killed it.
    pub fn splash(&self) -> (Vec3, Vec3, f32, bool, bool) {
        unsafe {
            let v = |p: *const [f32; 3]| { let [x, y, z] = read_volatile(p); Vec3::new(x, y, z) };
            let kind = read_volatile(addr_of!(self.splash_kind));
            (v(addr_of!(self.splash_at)), v(addr_of!(self.splash_velocity)), read_volatile(addr_of!(self.splash_heading)), kind & 1 != 0, kind & 2 != 0)
        }
    }

    pub fn water_place(&self, at: Vec3, heading: f32) {
        self.send_host_cmd_args(39, 0, 0, 0, 0, [at.x, at.y, at.z, heading]);
    }

    pub fn water_damage(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.water_damage)) != 0 }
    }

    pub fn set_water_damage(&self, on: bool) {
        self.send_host_cmd_args(40, on as i32, 0, 0, 0, [0.0; 4]);
    }

    pub fn race_go_to(&self, at: Vec3, heading: f32) {
        self.send_host_cmd_args(30, 0, 0, 0, 0, [at.x, at.y, at.z, heading]);
    }

    /// The last host command is done, so another won't replace it.
    pub fn host_idle(&self) -> bool {
        self.host_cmd_done.load(Ordering::Acquire) == self.host_cmd_seq.load(Ordering::Acquire)
    }

    /// 0 Angle, 1 Acro, 2 Camera; a wing takes its own modes (wing_mode).
    pub fn set_flight_mode(&self, mode: i32) {
        self.send_host_cmd_args(24, mode, 0, 0, 0, [0.0; 4]);
    }

    pub fn set_camera_speed(&self, speed: i32) {
        self.send_host_cmd_args(25, speed, 0, 0, 0, [0.0; 4]);
    }

    pub fn step_camera_tilt(&self, degrees: i32) {
        self.send_host_cmd_args(26, degrees, 0, 0, 0, [0.0; 4]);
    }

    /// The camera tilt keys, while held: -1 down, 1 up.
    pub fn set_tilt_input(&self, way: i32) {
        unsafe { write_volatile(addr_of!(self.tilt_input).cast_mut(), way) };
    }

    /// The camera zoom keys, while held: -1 out, 1 in.
    pub fn set_zoom_input(&self, way: i32) {
        unsafe { write_volatile(addr_of!(self.zoom_input).cast_mut(), way) };
    }

    /// 1 to 10 while camera mode is on.
    pub fn camera_zoom(&self) -> Option<f32> {
        Some(unsafe { read_volatile(addr_of!(self.camera_zoom)) }).filter(|&z| z >= 1.0)
    }

    /// 0 zooms in, 1 out.
    /// What is held to zoom (0 in, 1 out) and tilt (2 up, 3 down): kind, index, and 1 for an axis
    /// turned the other way.
    pub fn hold_binding(&self, which: usize) -> (i32, i32, u32) {
        let (kind, index) = if which < 2 {
            unsafe { (read_volatile(addr_of!(self.zoom_kind)), read_volatile(addr_of!(self.zoom_index))) }
        } else {
            unsafe { (read_volatile(addr_of!(self.tilt_kind)), read_volatile(addr_of!(self.tilt_index))) }
        };
        let flags = unsafe { read_volatile(addr_of!(self.hold_flags)) };
        (kind[which & 1], index[which & 1], flags >> which & 1)
    }

    pub fn bind_hold(&self, which: usize, kind: i32, index: i32, flags: u32) {
        self.send_host_cmd_args(36, which as i32, kind, index, flags, [0.0; 4]);
    }

    /// The radio's gimbal dial, or -1 for none.
    pub fn bind_dial(&self, axis: i32) {
        self.send_host_cmd_args(38, axis, 0, 0, 0, [0.0; 4]);
    }

    /// The framing lines: 0 off, 1 3x3, 2 diagonals, 3 both.
    pub fn camera_grid(&self) -> i32 {
        unsafe { read_volatile(addr_of!(self.camera_grid)) as i32 }
    }

    /// See `update_state`.
    pub fn update_state(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.update_state)) }
    }

    pub fn check_for_update(&self) {
        self.send_host_cmd(37);
    }

    pub fn set_stick_mode(&self, mode: u8) {
        self.send_host_cmd_args(41, mode as i32, 0, 0, 0, [0.0; 4]);
    }

    pub fn set_camera_grid(&self, lines: i32) {
        self.send_host_cmd_args(35, lines, 0, 0, 0, [0.0; 4]);
    }

    pub fn rec_state(&self) -> u32 {
        unsafe { read_volatile(addr_of!(self.rec_state)) }
    }

    /// The last video's file name, or why there is none.
    pub fn rec_message(&self) -> alloc::string::String {
        text(&unsafe { read_volatile(addr_of!(self.rec_message)) })
    }

    pub fn rec_settings(&self) -> RecSettings {
        unsafe {
            RecSettings {
                osd: read_volatile(addr_of!(self.rec_osd)) != 0,
                height: read_volatile(addr_of!(self.rec_height)),
                fps: read_volatile(addr_of!(self.rec_fps)),
                mbps: read_volatile(addr_of!(self.rec_mbps)),
                folder: text(&read_volatile(addr_of!(self.rec_folder))),
            }
        }
    }

    pub fn set_recording(&self, what: RecSet, value: i32) {
        self.send_host_cmd_args(32, what as i32, value, 0, 0, [0.0; 4]);
    }

    /// 0 choose a folder, 1 open it, 2 back to the Videos folder.
    pub fn recording_folder(&self, action: i32) {
        self.send_host_cmd_args(33, action, 0, 0, 0, [0.0; 4]);
    }

    /// Windows' folder window is open. It belongs to the game's process, so its keys look like the game's.
    pub fn choosing_folder(&self) -> bool {
        unsafe { read_volatile(addr_of!(self.rec_ready)) & 2 != 0 }
    }

    /// What analog.dll draws over the picture after the recorder has its copy.
    pub fn set_pilot_osd(&self, text: &str) {
        let mut out = [0u8; PILOT_OSD_BYTES];
        if text.len() < PILOT_OSD_BYTES {
            out[..text.len()].copy_from_slice(text.as_bytes());
        }
        // SAFETY: only the game thread writes these.
        unsafe {
            if read_volatile(addr_of!(self.pilot_osd)) == out {
                return;
            }
            self.pilot_seq.fetch_add(1, Ordering::SeqCst);
            write_volatile(addr_of_mut!((*self.raw()).pilot_osd), out);
            self.pilot_seq.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A video without the OSD is being recorded: the movie may show none of it.
    pub fn recording_clean(&self) -> bool {
        self.rec_state() == REC_ON && unsafe { read_volatile(addr_of!(self.rec_osd)) } == 0
    }

    pub fn toggle_recording(&self) {
        self.send_host_cmd(27);
    }

    pub fn rec_binding(&self) -> (i32, i32) {
        unsafe { (read_volatile(addr_of!(self.rec_aux_kind)), read_volatile(addr_of!(self.rec_aux_index))) }
    }

    pub fn bind_recording(&self, kind: i32, index: i32, flags: u32) {
        self.send_host_cmd_args(28, 0, kind, index, flags, [0.0; 4]);
    }

    /// The gamepad button that flips upright, or -1, so that it does nothing else in flight.
    pub fn set_pad_flip(&self, button: i32) {
        self.send_host_cmd_args(34, button, 0, 0, 0, [0.0; 4]);
    }

    pub fn bind_rth(&self, kind: i32, index: i32, flags: u32) {
        self.send_host_cmd_args(20, 0, kind, index, flags, [0.0; 4]);
    }

    /// The host's last status line.
    pub fn message(&self) -> alloc::string::String {
        let m = unsafe { read_volatile(addr_of!(self.message)) };
        let n = m.iter().position(|&c| c == 0).unwrap_or(m.len());
        alloc::string::String::from_utf8_lossy(&m[..n]).into_owned()
    }
}

fn text(bytes: &[u8]) -> alloc::string::String {
    let n = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
    alloc::string::String::from_utf8_lossy(&bytes[..n]).into_owned()
}
