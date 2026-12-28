//! Keeps the controller (and the keyboard and mouse, which Larp hands the game as a controller)
//! from the character while a drone flies.
//!
//! The game reads its controller through GameInput, which Larp provides: every reading's
//! `GetGamepadState` goes through one table of Larp's. That entry is swapped for ours, which asks
//! Larp's own and then, during a flight, hands the game a controller at rest (only Menu, the pause
//! button, gets through). The drone is not affected: libfpv reads the radio and the gamepad itself.
//! Found at run time from the game's own import of `GameInputCreate`, so it follows Larp updates.
//! Vodka and Tequila, relatives of Larp, provide GameInput the same way from their own programs.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering};

/// GameInput's `IGameInputReading::GetGamepadState`: slot 22 of the reading's table.
const GAMEPAD_STATE_SLOT: usize = 22;
/// `GameInputGamepadMenu`: the pause button (Start, Esc).
const MENU: u32 = 0x1;
/// Raw Microsoft `GameInputGamepadButtons` masks mirrored for the F12 menu while GameInput is blocked.
pub const BTN_A: u32 = 0x0004;
pub const BTN_B: u32 = 0x0008;
pub const BTN_DPAD_UP: u32 = 0x0040;
pub const BTN_DPAD_DOWN: u32 = 0x0080;
pub const BTN_DPAD_LEFT: u32 = 0x0100;
pub const BTN_DPAD_RIGHT: u32 = 0x0200;
pub const BTN_LB: u32 = 0x0400;
pub const BTN_RB: u32 = 0x0800;

static LAST_BUTTONS: AtomicU32 = AtomicU32::new(0);
static LAST_LX: AtomicI32 = AtomicI32::new(0);
static LAST_LY: AtomicI32 = AtomicI32::new(0);
const VK_ESCAPE: i32 = 0x1B;
/// What runs the game and holds its GameInput. Tequila's native renderer keeps it in a library: its
/// program, also called tequila.exe, is the game itself.
const TRANSLATORS: [&str; 5] = ["larp.exe", "vodka.exe", "vodka-continued.exe", "tequila_native.dll", "tequila.exe"];

static BLOCKING: AtomicBool = AtomicBool::new(false);
/// libfpv's settings window is open: Esc and Start are its too (Esc closes it).
static SETTINGS: AtomicBool = AtomicBool::new(false);
/// When the mod last asked for the block (ms, `sys::now_ms`): a mod that stopped running (the
/// game paused its scripts, a loading screen) must not leave the controller blocked.
static RENEWED: AtomicU64 = AtomicU64::new(0);
/// How long a block lasts without being asked for again.
const BLOCK_HOLD_MS: u64 = 250;
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// 0 not tried yet, 1 installed, 2 gave up.
static STATE: AtomicUsize = AtomicUsize::new(0);
static TRIES: AtomicUsize = AtomicUsize::new(0);
/// Where the last try stopped (for the log): 1 import, 2 reading.
static STAGE: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct PadState {
    buttons: u32,
    left_trigger: f32,
    right_trigger: f32,
    left_x: f32,
    left_y: f32,
    right_x: f32,
    right_y: f32,
}

type GetGamepadState = unsafe extern "system" fn(*const c_void, *mut PadState) -> bool;

unsafe extern "system" fn gamepad_state(this: *const c_void, out: *mut PadState) -> bool {
    let original: GetGamepadState = core::mem::transmute(ORIGINAL.load(Ordering::Acquire));
    let ok = original(this, out);
    if ok && !out.is_null() {
        LAST_BUTTONS.store((*out).buttons, Ordering::Relaxed);
        LAST_LX.store(((*out).left_x * 1000.0) as i32, Ordering::Relaxed);
        LAST_LY.store(((*out).left_y * 1000.0) as i32, Ordering::Relaxed);
    }
    let fresh = zrox_rt::sys::now_ms().saturating_sub(RENEWED.load(Ordering::Relaxed)) < BLOCK_HOLD_MS;
    if ok && !out.is_null() && BLOCKING.load(Ordering::Relaxed) && fresh {
        // Larp stops passing the keyboard on while a controller's sticks are in use, so Esc is
        // read from Windows too: pausing works while the sticks fly the drone.
        let settings = SETTINGS.load(Ordering::Relaxed);
        let esc = !settings && zrox_rt::win32::focused_window().is_some() && zrox_rt::win32::async_key_down(VK_ESCAPE);
        let menu = if settings { 0 } else { ((*out).buttons & MENU) | if esc { MENU } else { 0 } };
        out.write(PadState { buttons: menu, left_trigger: 0.0, right_trigger: 0.0, left_x: 0.0, left_y: 0.0, right_x: 0.0, right_y: 0.0 });
    }
    ok
}

/// Latest raw `GameInputGamepadButtons` mask seen before blocking.
pub fn buttons() -> u32 {
    LAST_BUTTONS.load(Ordering::Relaxed)
}

/// Latest left analog stick `(x, y)` in `-1.0..1.0` seen before blocking.
pub fn left_stick() -> (f32, f32) {
    (
        LAST_LX.load(Ordering::Relaxed) as f32 / 1000.0,
        LAST_LY.load(Ordering::Relaxed) as f32 / 1000.0,
    )
}

/// Passive controller family check (`"ps"` if a Sony DualSense/DualShock HID gamepad is present,
/// otherwise `"xbox"`). Uses read-only `GetRawInputDeviceList` (cached 2 s) so it never opens
/// devices or interferes with Vodka / DualSense Bluetooth HID reports.
pub fn pad_family() -> &'static str {
    static NEXT_CHECK_MS: AtomicU64 = AtomicU64::new(0);
    static IS_PS: AtomicBool = AtomicBool::new(false);
    let now = zrox_rt::sys::now_ms();
    if now >= NEXT_CHECK_MS.load(Ordering::Relaxed) {
        NEXT_CHECK_MS.store(now.saturating_add(2000), Ordering::Relaxed);
        IS_PS.store(unsafe { detect_sony_hid_gamepad() }, Ordering::Relaxed);
    }
    if IS_PS.load(Ordering::Relaxed) { "ps" } else { "xbox" }
}

unsafe fn detect_sony_hid_gamepad() -> bool {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RawInputDeviceList {
        h_device: *mut c_void,
        dw_type: u32,
    }
    #[repr(C)]
    struct RidDeviceInfoHid {
        dw_vendor_id: u32,
        dw_product_id: u32,
        dw_version_number: u32,
        us_usage_page: u16,
        us_usage: u16,
    }
    #[repr(C)]
    struct RidDeviceInfo {
        cb_size: u32,
        dw_type: u32,
        hid: RidDeviceInfoHid,
        _pad: [u32; 2],
    }
    const _: () = assert!(core::mem::size_of::<RidDeviceInfo>() == 32);
    type GetListFn = unsafe extern "system" fn(*mut RawInputDeviceList, *mut u32, u32) -> u32;
    type GetInfoFn = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, *mut u32) -> u32;

    let Some(p_list) = zrox_rt::win32::resolve_proc("user32.dll", "GetRawInputDeviceList") else { return false };
    let Some(p_info) = zrox_rt::win32::resolve_proc("user32.dll", "GetRawInputDeviceInfoW") else { return false };
    let get_list: GetListFn = core::mem::transmute(p_list);
    let get_info: GetInfoFn = core::mem::transmute(p_info);

    let elem_sz = core::mem::size_of::<RawInputDeviceList>() as u32;
    let mut count = 0u32;
    if get_list(core::ptr::null_mut(), &mut count, elem_sz) != 0 || count == 0 {
        return false;
    }
    let cap = (count as usize).min(64);
    let mut list = [RawInputDeviceList { h_device: core::ptr::null_mut(), dw_type: 0 }; 64];
    let mut n = cap as u32;
    let got = get_list(list.as_mut_ptr(), &mut n, elem_sz);
    if got == u32::MAX {
        return false;
    }
    let got = (got as usize).min(cap);
    for dev in &list[..got] {
        // RIM_TYPEHID == 2
        if dev.dw_type != 2 {
            continue;
        }
        let mut info = RidDeviceInfo {
            cb_size: core::mem::size_of::<RidDeviceInfo>() as u32,
            dw_type: 0,
            hid: RidDeviceInfoHid { dw_vendor_id: 0, dw_product_id: 0, dw_version_number: 0, us_usage_page: 0, us_usage: 0 },
            _pad: [0; 2],
        };
        let mut sz = info.cb_size;
        // RIDI_DEVICEINFO == 0x2000000B
        if get_info(dev.h_device, 0x2000_000B, (&mut info as *mut RidDeviceInfo).cast(), &mut sz) != u32::MAX {
            if info.hid.dw_vendor_id == 0x054C
                && info.hid.us_usage_page == 0x01
                && (info.hid.us_usage == 0x04 || info.hid.us_usage == 0x05)
            {
                return true;
            }
        }
    }
    false
}

/// Turns the block on (during a flight, or while libfpv's settings window is open) or off.
pub fn set(flying: bool, settings: bool) {
    SETTINGS.store(settings, Ordering::Relaxed);
    BLOCKING.store(flying || settings, Ordering::Relaxed);
    RENEWED.store(zrox_rt::sys::now_ms(), Ordering::Relaxed);
}

/// Swaps the table entry in, once; called each tick until it worked (the game may not have a
/// reading yet in its first moments). Gives up quietly after a few hundred tries.
pub fn install() {
    if STATE.load(Ordering::Relaxed) != 0 {
        return;
    }
    let tries = TRIES.fetch_add(1, Ordering::Relaxed);
    if tries == 300 || tries == 3000 {
        // SAFETY: as in try_install.
        let base = zrox::hooks::game_base();
        zrox::log!("leonidafpv: controller block: still waiting (stage {}, game at {base:#x}, translator {})", STAGE.load(Ordering::Relaxed), unsafe { translator() }.map_or("not found", |(name, _)| name));
    }
    if tries > 6000 {
        STATE.store(2, Ordering::Relaxed);
        // SAFETY: as in try_install.
        let bound = unsafe { game_import("GameInputCreate") };
        zrox::log!("leonidafpv: controller block: no GameInput reading found (GameInputCreate bound at {bound:?}); the character keeps the controller during flights");
        return;
    }
    // SAFETY: reads the game's mapped PE headers and calls Larp's GameInput as the game does.
    match unsafe { try_install() } {
        Ok(()) => {
            STATE.store(1, Ordering::Relaxed);
            // SAFETY: only looks the module up.
            let name = unsafe { translator() }.map_or("?", |(name, _)| name);
            zrox::log!("leonidafpv: controller block ready (GameInput GetGamepadState) in {name}");
        }
        Err(Some(e)) => {
            STATE.store(2, Ordering::Relaxed);
            zrox::log!("leonidafpv: controller block: {e}");
        }
        Err(None) => {} // no reading yet: next tick
    }
}

unsafe fn try_install() -> Result<(), Option<&'static str>> {
    // Not bound yet in the first moments: next tick.
    STAGE.store(1, Ordering::Relaxed);
    let create = game_import("GameInputCreate").ok_or(None)?;
    STAGE.store(2, Ordering::Relaxed);
    let create: unsafe extern "system" fn(*mut *const *const usize) -> i32 = core::mem::transmute(create);
    let mut input: *const *const usize = core::ptr::null();
    if create(&mut input) < 0 || input.is_null() {
        return Err(Some("GameInputCreate failed"));
    }
    let table = *input;
    if !in_translator(*table.add(4)) {
        return Err(Some("GameInput's table is not code"));
    }
    // IGameInput::GetCurrentReading(kind, device, reading): slot 4; any kind.
    let current: unsafe extern "system" fn(*const c_void, u32, *const c_void, *mut *const *const usize) -> i32 =
        core::mem::transmute(*table.add(4));
    let mut reading: *const *const usize = core::ptr::null();
    if current(input.cast(), u32::MAX, core::ptr::null(), &mut reading) < 0 || reading.is_null() {
        return Err(None);
    }
    let rtable = *reading as *mut usize;
    let release: unsafe extern "system" fn(*const c_void) -> u32 = core::mem::transmute(*rtable.add(2));
    let slot = rtable.add(GAMEPAD_STATE_SLOT);
    let result = patch(slot);
    release(reading.cast());
    result
}

unsafe fn patch(slot: *mut usize) -> Result<(), Option<&'static str>> {
    let api = zrox_rt::win32::api().ok_or(Some("no Win32 API"))?;
    let ours = gamepad_state as *const () as usize;
    let current = slot.read_volatile();
    if current == ours {
        return Ok(());
    }
    if current == 0 {
        return Err(Some("empty GetGamepadState entry"));
    }
    ORIGINAL.store(current, Ordering::Release);
    let mut old = 0u32;
    if (api.virtual_protect)(slot as *const c_void, 8, 0x04 /* PAGE_READWRITE */, &mut old) == 0 {
        return Err(Some("VirtualProtect failed"));
    }
    slot.write_volatile(ours);
    let mut unused = 0u32;
    (api.virtual_protect)(slot as *const c_void, 8, old, &mut unused);
    Ok(())
}

/// The game's import slot for GameInput.dll's ordinal 1 (GameInputCreate), game build 1.0.2.1 (the
/// only build the loader links this mod into). Larp clears the import table after binding, so the
/// slot is taken from the file's table, not looked up at run time.
const GAMEINPUT_CREATE_IAT_RVA: u32 = 0x0679_3F10;

/// Where Larp bound the game's GameInputCreate, once it has (`name` is for the log only).
unsafe fn game_import(_name: &str) -> Option<usize> {
    if zrox::hooks::game_base() == 0 {
        return None;
    }
    let bound = (zrox_rt::link::game_addr(GAMEINPUT_CREATE_IAT_RVA) as *const usize).read_volatile();
    // Only once bound to Larp's code (before binding it still holds the import's thunk).
    in_translator(bound).then_some(bound)
}

/// The program running the game: its name and where its image is.
unsafe fn translator() -> Option<(&'static str, *const u8)> {
    TRANSLATORS.iter().find_map(|&name| zrox_rt::win32::find_module(name).map(|base| (name, base)))
}

/// Whether `addr` lies in the translator's image, where its GameInput code
/// and tables are.
unsafe fn in_translator(addr: usize) -> bool {
    let Some((_, base)) = translator() else { return false };
    let base = base as usize;
    let nt = base + (base as *const u8).add(0x3C).cast::<u32>().read_unaligned() as usize;
    let size = ((nt + 24 + 56) as *const u32).read_unaligned() as usize; // SizeOfImage
    addr >= base && addr < base + size
}