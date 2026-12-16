//! Native GTA VI `cellphone` home-grid app tile ("LeonidaFPV") with custom icon & label.
//!
//! Injects a 15th tile (`joaat("leonidafpv")`) at the end of the home screen grid right before
//! the post-grid notification header call, serves our uploaded 128x128 Vice Sunset FPV Quad
//! texture (`hero_tex::phone_icon_ready`) via verified asset-override + picture-gate hooks,
//! resolves `FPV_LABEL_HASH` to `"LeonidaFPV"` via `TextTable::Find`, shields focus events from
//! the title script, and launches/parks the FPV drone while closing the phone cleanly on select.

use alloc::vec::Vec;
use core::ffi::c_void;
use core::ptr::{addr_of_mut, copy_nonoverlapping, null, read_unaligned, read_volatile, write_volatile};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};

use zrox::Game;
use zrox_rt::hooks::{self, CallSite};
use zrox_rt::win32::{self, MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE};

use crate::hero_tex;

// ---- Build 0x6AF7_83D4 (game_scarlett_master.exe 1.0.2.1) RVAs ----

const VM_CALL_SITE_RVA: u32 = 0x03DE_7503;
const VM_RESUME_RVA: u32 = 0x03DE_7511;
const VM_CALL_SITE_BYTES: [u8; 14] = [
    0x48, 0x8D, 0x8C, 0x24, 0xA8, 0x00, 0x00, 0x00, // lea rcx, [rsp+0xa8]
    0xC5, 0xF8, 0x77, // vzeroupper
    0x41, 0xFF, 0xD7, // call r15
];

#[derive(Clone, Copy)]
struct HandlerSig {
    rva: u32,
    hash_at: usize,
    hash: u64,
}

const H_REG_OBJ: HandlerSig = HandlerSig { rva: 0x044C_CEE0, hash_at: 0x9E, hash: 0xA6F1_6282_0AC1_73A1 };
const H_UNREG_OBJ: HandlerSig = HandlerSig { rva: 0x044C_E460, hash_at: 0x90, hash: 0x74EC_2C52_5D39_9F5C };
const H_ARR_CLEARED: HandlerSig = HandlerSig { rva: 0x044C_C860, hash_at: 0x3A, hash: 0xE8F9_2156_D811_AA3F };
const H_ARR_APPENDED: HandlerSig = HandlerSig { rva: 0x044C_C7C0, hash_at: 0x3A, hash: 0xBDA2_D65C_B47B_15BE };
const H_FIELD_CHANGED: HandlerSig = HandlerSig { rva: 0x044C_C9A0, hash_at: 0x3A, hash: 0x635B_9DBE_C306_DF1D };
const H_ARR_REMOVED: HandlerSig = HandlerSig { rva: 0x044C_C900, hash_at: 0x3D, hash: 0xB780_F854_7195_3647 };
const H_LOCALIZED_TEXT: HandlerSig = HandlerSig { rva: 0x0375_89B0, hash_at: 0x57, hash: 0x2383_CE86_E9D5_2467 };
const H_PEEK_MSG: HandlerSig = HandlerSig { rva: 0x044C_CBA0, hash_at: 0x47, hash: 0x0D80_86C8_6FDC_8EFC };

const ALL_HANDLERS: [HandlerSig; 8] = [
    H_REG_OBJ,
    H_UNREG_OBJ,
    H_ARR_CLEARED,
    H_ARR_APPENDED,
    H_FIELD_CHANGED,
    H_ARR_REMOVED,
    H_LOCALIZED_TEXT,
    H_PEEK_MSG,
];

const HOOKED_HANDLERS: [HandlerSig; 6] = [
    H_REG_OBJ,
    H_UNREG_OBJ,
    H_ARR_CLEARED,
    H_ARR_APPENDED,
    H_LOCALIZED_TEXT,
    H_PEEK_MSG,
];

const RVA_SCRIPT_NEW: u32 = 0x007C_D470;
const RVA_HEAP_START: u32 = 0x0ABC_E178;
const RVA_CARD_BASE: u32 = 0x0ABC_E1E8;
const RVA_CARD_TABLE: u32 = 0x0ABC_E1F8;

// Picture-override & picture-gate RVAs (Kerosene pictures-and-textures)
const RVA_ASSET_PICTURE: u32 = 0x0403_7A10;
const RVA_ASSET_READY: u32 = 0x013B_8A20;
const RVA_ASSET_SIZE: u32 = 0x015B_E960;
const RVA_TXD_LOOKUP: u32 = 0x01A2_FED0;

// Text lookup RVA (Kerosene own-pages)
const RVA_TEXT_FIND: u32 = 0x0375_80D0;
const TEXT_ANY_TABLE_ID: u64 = 0xFFFF_FFFE_A5B6_7FD4;

// ---- GTA VI cellphone UI protocol constants ----

const QUEUE_CELLPHONE: u32 = 0xC44A_10D7;
const HOME_OBJ_NAME: u32 = 0x5AF9_E133;
const HOME_GRID_FIELD_ABS: usize = 0x30;
const HOME_LABEL_A_ABS: usize = 0x4C; // field +0x44 -> raw +0x4c
const HOME_LABEL_B_ABS: usize = 0x50; // field +0x48 -> raw +0x50
const LABEL_NOTIF_CARD: u32 = 0xA785_3678;

const EVT_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EVT_ITEM_SELECTED: u32 = 0xB841_988C;
const ACT_HOME_A: u32 = 0xE15D_E0A1;
const ACT_HOME_B_CLOSE: u32 = 0xDE4D_21CB;

const SETTINGS_APP_ID: u32 = 0xA4FE_B6F7;
const SETTINGS_APP_INDEX: u32 = 13;

const FPV_APP_ID: u32 = zrox_rt::hash::joaat("leonidafpv");
const FPV_LABEL_HASH: u32 = 0x4C46_5056; // "LFPV"
const FALLBACK_LABEL_HASH: u32 = 0x5F4B_6E6F;
const FALLBACK_ICON_KEY: u64 = 0x3593_53AA_D1C4_6E7D; // weather_icon_clouds
const FPV_LABEL_CSTR: &[u8] = b"LeonidaFPV\0";
const PHONE_ICON_DIM: u32 = 128;

// ---- Runtime state ----

static INSTALL_STATE: AtomicU8 = AtomicU8::new(0);
static GAME_BASE: AtomicUsize = AtomicUsize::new(0);
static LAUNCH_REQUESTED: AtomicBool = AtomicBool::new(false);

static ICON_DICT_KEY: AtomicU64 = AtomicU64::new(0);
static ICON_TEX_HASH: AtomicU32 = AtomicU32::new(0);
static ICON_HOOKS_OK: AtomicBool = AtomicBool::new(false);
static LABEL_HOOKS_OK: AtomicBool = AtomicBool::new(false);
static LOG_PIC_HIT: AtomicBool = AtomicBool::new(false);
static LOG_READY_HIT: AtomicBool = AtomicBool::new(false);
static LOG_SIZE_SAMPLE: AtomicBool = AtomicBool::new(false);
static LOG_SIZE_HIT: AtomicBool = AtomicBool::new(false);
static SIZE_FMT: AtomicU8 = AtomicU8::new(0); // 0=unknown, 1=[u16;2], 2=[u32;2], 3=[f32;2]
static SIZE_RET_KIND: AtomicU8 = AtomicU8::new(0); // 0=orig, 1=a0, 2=1

#[repr(C)]
struct FakeTextVtable {
    dtor: unsafe extern "system" fn(*mut c_void, u8),
    get_record: unsafe extern "system" fn(*mut c_void, usize, *mut u8) -> u8,
    s2: unsafe extern "system" fn(*mut c_void) -> usize,
    s3: unsafe extern "system" fn(*mut c_void) -> usize,
    s4: unsafe extern "system" fn(*mut c_void) -> usize,
    s5: unsafe extern "system" fn(*mut c_void) -> usize,
}
unsafe impl Sync for FakeTextVtable {}

#[repr(C)]
struct FakeTextEntry {
    vtable: *const FakeTextVtable,
}
unsafe impl Sync for FakeTextEntry {}

unsafe extern "system" fn fake_text_dtor(_entry: *mut c_void, _flags: u8) {}

unsafe extern "system" fn fake_text_get_record(_entry: *mut c_void, _flag: usize, record: *mut u8) -> u8 {
    if !record.is_null() {
        write_volatile(record.add(0x18) as *mut *const u8, FPV_LABEL_CSTR.as_ptr());
    }
    1
}

unsafe extern "system" fn fake_text_zero(_entry: *mut c_void) -> usize {
    0
}

static FAKE_TEXT_VTABLE: FakeTextVtable = FakeTextVtable {
    dtor: fake_text_dtor,
    get_record: fake_text_get_record,
    s2: fake_text_zero,
    s3: fake_text_zero,
    s4: fake_text_zero,
    s5: fake_text_zero,
};

static FAKE_TEXT_ENTRY: FakeTextEntry = FakeTextEntry {
    vtable: &FAKE_TEXT_VTABLE,
};

struct PhoneFillState {
    home_obj: usize,
    saw_cleared: bool,
    append_count: u32,
    injected: bool,
    focused_ours: bool,
    label_pending: bool,
}

static mut FILL_STATE: PhoneFillState = PhoneFillState {
    home_obj: 0,
    saw_cleared: false,
    append_count: 0,
    injected: false,
    focused_ours: false,
    label_pending: false,
};

#[repr(C)]
struct NativeContext {
    args: *mut u64,
    results: *mut u64,
    arg_cells: i32,
    result_cells: i32,
}

type HandlerFn = unsafe extern "system" fn(*mut NativeContext);
type ScriptNewFn = unsafe extern "system" fn(*mut usize, usize);
type AssetPicFn = unsafe extern "system" fn(usize, usize, u64, usize) -> usize;
type AssetReadyFn = unsafe extern "system" fn(usize) -> u8;
type AssetSizeFn = unsafe extern "system" fn(u64, u64, u64, u64) -> usize;
type TxdLookupFn = unsafe extern "system" fn(usize, u32, u64, u32, usize) -> usize;
type TextFindFn = unsafe extern "system" fn(usize, u32, u8, *mut u64) -> *const c_void;

#[inline]
unsafe fn verify_handler(base: usize, sig: HandlerSig) -> bool {
    let p = (base + sig.rva as usize + sig.hash_at) as *const u8;
    let b = core::slice::from_raw_parts(p, 13);
    if b[0] != 0x48 || b[1] != 0xB9 || b[10] != 0x48 || b[11] != 0x89 || b[12] != 0x08 {
        return false;
    }
    let found = u64::from_le_bytes([b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9]]);
    found == sig.hash
}

/// Scans `[scan_rva .. scan_rva + scan_len]` for `E8 rel32` call sites targeting `target_rva`.
unsafe fn find_call_sites(base: usize, scan_rva: u32, scan_len: usize, target_rva: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let max_end = hooks::game_size();
    let start = scan_rva as usize;
    let end = start.saturating_add(scan_len).min(max_end);
    if end <= start + 5 {
        return out;
    }
    let slice = core::slice::from_raw_parts((base + start) as *const u8, end - start);
    for i in 0..=(slice.len() - 5) {
        if slice[i] == 0xE8 {
            let rel = i32::from_le_bytes([slice[i + 1], slice[i + 2], slice[i + 3], slice[i + 4]]) as i64;
            let call_rva = (start + i) as i64;
            if call_rva + 5 + rel == target_rva as i64 {
                out.push((start + i) as u32);
            }
        }
    }
    out
}

unsafe extern "system" fn hook_asset_picture(context: usize, data: usize, asset_key: u64, place: usize) -> usize {
    let base = GAME_BASE.load(Ordering::Acquire);
    let our_key = ICON_DICT_KEY.load(Ordering::Acquire);
    if our_key != 0 && asset_key == our_key && context != 0 {
        let renderer = read_volatile((context + 0x18) as *const usize);
        let hash = ICON_TEX_HASH.load(Ordering::Acquire);
        if renderer != 0 && hash != 0 {
            let lookup: TxdLookupFn = core::mem::transmute(base + RVA_TXD_LOOKUP as usize);
            let mut out = lookup(renderer, 1u32, asset_key, hash, place);
            if out == 0 && data != 0 {
                let kind_alt = read_volatile((data + 0x10) as *const u32);
                if kind_alt != 1 {
                    out = lookup(renderer, kind_alt, asset_key, hash, place);
                }
            }
            if !LOG_PIC_HIT.swap(true, Ordering::AcqRel) {
                zrox::log!(
                    "leonidafpv: phone icon picture hook answered (key={:#x} renderer={:#x} out={:#x})",
                    asset_key,
                    renderer,
                    out
                );
            }
            return out;
        }
    }
    let orig: AssetPicFn = core::mem::transmute(base + RVA_ASSET_PICTURE as usize);
    orig(context, data, asset_key, place)
}

unsafe extern "system" fn hook_asset_ready(reference: usize) -> u8 {
    let our_key = ICON_DICT_KEY.load(Ordering::Acquire);
    if our_key != 0 && reference != 0 {
        let key = read_volatile((reference + 0x8) as *const u64);
        if key == our_key {
            if !LOG_READY_HIT.swap(true, Ordering::AcqRel) {
                zrox::log!("leonidafpv: phone icon ready-gate answered (key={:#x})", key);
            }
            return 1;
        }
    }
    let base = GAME_BASE.load(Ordering::Acquire);
    let orig: AssetReadyFn = core::mem::transmute(base + RVA_ASSET_READY as usize);
    orig(reference)
}

unsafe extern "system" fn hook_asset_size(a0: u64, a1: u64, a2: u64, a3: u64) -> usize {
    let base = GAME_BASE.load(Ordering::Acquire);
    let orig: AssetSizeFn = core::mem::transmute(base + RVA_ASSET_SIZE as usize);
    let ret = orig(a0, a1, a2, a3);
    let our_key = ICON_DICT_KEY.load(Ordering::Acquire);

    if a0 != 0 && a1 != our_key && !LOG_SIZE_SAMPLE.load(Ordering::Acquire) {
        let v0 = read_volatile(a0 as *const u32);
        let v1 = read_volatile((a0 + 4) as *const u32);
        if v0 != 0 {
            let lo = v0 & 0xFFFF;
            let hi = v0 >> 16;
            let fmt = if (16..=4096).contains(&lo) && (16..=4096).contains(&hi) {
                1u8
            } else if (16..=4096).contains(&v0) && (16..=4096).contains(&v1) {
                2u8
            } else if (16.0..=4096.0).contains(&f32::from_bits(v0)) && (16.0..=4096.0).contains(&f32::from_bits(v1)) {
                3u8
            } else {
                1u8
            };
            let rk = if ret == a0 as usize {
                1u8
            } else if ret == 1 {
                2u8
            } else {
                0u8
            };
            SIZE_FMT.store(fmt, Ordering::Release);
            SIZE_RET_KIND.store(rk, Ordering::Release);
            if !LOG_SIZE_SAMPLE.swap(true, Ordering::AcqRel) {
                zrox::log!(
                    "leonidafpv: phone size-gate sample a0={:#x} a1={:#x} ret={:#x} v0={:#x} v1={:#x} fmt={} rk={}",
                    a0,
                    a1,
                    ret,
                    v0,
                    v1,
                    fmt,
                    rk
                );
            }
        }
    }

    if our_key != 0 && a1 == our_key && a0 != 0 {
        let cur0 = read_volatile(a0 as *const u32);
        if cur0 == 0 {
            let fmt = SIZE_FMT.load(Ordering::Acquire);
            match fmt {
                2 => {
                    write_volatile(a0 as *mut u32, PHONE_ICON_DIM);
                    write_volatile((a0 + 4) as *mut u32, PHONE_ICON_DIM);
                }
                3 => {
                    let dim_f = (PHONE_ICON_DIM as f32).to_bits();
                    write_volatile(a0 as *mut u32, dim_f);
                    write_volatile((a0 + 4) as *mut u32, dim_f);
                }
                _ => {
                    write_volatile(a0 as *mut u32, PHONE_ICON_DIM | (PHONE_ICON_DIM << 16));
                }
            }
            let out_ret = match SIZE_RET_KIND.load(Ordering::Acquire) {
                1 => a0 as usize,
                2 => 1,
                _ => ret,
            };
            if !LOG_SIZE_HIT.swap(true, Ordering::AcqRel) {
                zrox::log!(
                    "leonidafpv: phone icon size-gate answered 128x128 (fmt={} out_ret={:#x})",
                    fmt,
                    out_ret
                );
            }
            return out_ret;
        }
    }
    ret
}

unsafe extern "system" fn hook_text_find(
    table: usize,
    hash: u32,
    exact: u8,
    table_found_out: *mut u64,
) -> *const c_void {
    if hash == FPV_LABEL_HASH {
        if !table_found_out.is_null() {
            write_volatile(table_found_out, TEXT_ANY_TABLE_ID);
        }
        return (&FAKE_TEXT_ENTRY as *const FakeTextEntry).cast();
    }
    let base = GAME_BASE.load(Ordering::Acquire);
    let orig: TextFindFn = core::mem::transmute(base + RVA_TEXT_FIND as usize);
    orig(table, hash, exact, table_found_out)
}

unsafe fn install_picture_and_label_hooks(base: usize) {
    let game_len = hooks::game_size();

    // 1. Custom icon hooks (`asset_override` + picture-gate) as one atomic CallSite group.
    let pic_sites = find_call_sites(base, 0x0231_10D0, 0x190, RVA_ASSET_PICTURE);
    if !pic_sites.is_empty() {
        let mut sites = Vec::with_capacity(pic_sites.len() + 3);
        for s in pic_sites {
            sites.push(CallSite {
                call_rva: s,
                original_rva: RVA_ASSET_PICTURE,
                replacement: hook_asset_picture as *const c_void,
            });
        }
        sites.push(CallSite {
            call_rva: 0x013B_88D7,
            original_rva: RVA_ASSET_READY,
            replacement: hook_asset_ready as *const c_void,
        });
        sites.push(CallSite {
            call_rva: 0x022C_AD03,
            original_rva: RVA_ASSET_READY,
            replacement: hook_asset_ready as *const c_void,
        });
        sites.push(CallSite {
            call_rva: 0x015B_E764,
            original_rva: RVA_ASSET_SIZE,
            replacement: hook_asset_size as *const c_void,
        });
        match hooks::redirect_with_tail_jumps(base, game_len, &sites, &[]) {
            Ok(_) => {
                ICON_HOOKS_OK.store(true, Ordering::Release);
                zrox::log!("leonidafpv: phone custom icon hooks installed");
            }
            Err(e) => {
                zrox::log!("leonidafpv: phone custom icon hooks skipped ({})", e);
            }
        }
    } else {
        zrox::log!("leonidafpv: phone custom icon hooks skipped (no picture call site)");
    }

    // 2. Custom label hook (`TextTable::Find` callers in `0x0375_D280` & `0x00C3_F5D0` / `0x00C3_F3E0`).
    let mut text_sites = find_call_sites(base, 0x0375_D280, 0x140, RVA_TEXT_FIND);
    text_sites.extend(find_call_sites(base, 0x00C3_F5D0, 0x140, RVA_TEXT_FIND));
    if !text_sites.is_empty() {
        let site_count = text_sites.len();
        let calls: Vec<CallSite> = text_sites
            .into_iter()
            .map(|s| CallSite {
                call_rva: s,
                original_rva: RVA_TEXT_FIND,
                replacement: hook_text_find as *const c_void,
            })
            .collect();
        match hooks::redirect_with_tail_jumps(base, game_len, &calls, &[]) {
            Ok(_) => {
                LABEL_HOOKS_OK.store(true, Ordering::Release);
                zrox::log!("leonidafpv: phone custom label hooks installed (LeonidaFPV, sites={})", site_count);
            }
            Err(e) => {
                zrox::log!("leonidafpv: phone custom label hooks skipped ({})", e);
            }
        }
    } else {
        zrox::log!("leonidafpv: phone custom label hooks skipped (no text call site)");
    }
}

/// Writes an emitted byte slice and advances `cur`.
fn push_bytes(buf: &mut [u8], cur: &mut usize, src: &[u8]) {
    buf[*cur..*cur + src.len()].copy_from_slice(src);
    *cur += src.len();
}

/// Emits the Script VM dispatcher stub into `stub_buf` (`stub_va` is its virtual base address).
fn build_vm_stub(
    stub_buf: &mut [u8],
    stub_va: usize,
    base: usize,
    hook_fn: usize,
) -> usize {
    let mut c = 0usize;
    let mut cmp_fixups = [0usize; 6];
    let mut je_fixups = [0usize; 6];

    push_bytes(stub_buf, &mut c, &[0x48, 0x8D, 0x8C, 0x24, 0xA8, 0x00, 0x00, 0x00]); // lea rcx, [rsp+0xa8]
    push_bytes(stub_buf, &mut c, &[0xC5, 0xF8, 0x77]); // vzeroupper

    for i in 0..6 {
        push_bytes(stub_buf, &mut c, &[0x4C, 0x3B, 0x3D, 0, 0, 0, 0]); // cmp r15, [rip+disp32]
        cmp_fixups[i] = c;
        push_bytes(stub_buf, &mut c, &[0x74, 0]); // je rel8 slow_path
        je_fixups[i] = c;
    }

    // Fast path
    push_bytes(stub_buf, &mut c, &[0x41, 0xFF, 0xD7]); // call r15
    push_bytes(stub_buf, &mut c, &[0xFF, 0x25, 0, 0, 0, 0]); // jmp [rip+resume_slot]
    let fast_jmp_end = c;

    // Slow path
    let slow_start = c;
    push_bytes(stub_buf, &mut c, &[0x4C, 0x89, 0xFA]); // mov rdx, r15
    push_bytes(stub_buf, &mut c, &[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 0x20
    push_bytes(stub_buf, &mut c, &[0xFF, 0x15, 0, 0, 0, 0]); // call [rip+hook_slot]
    let slow_call_end = c;
    push_bytes(stub_buf, &mut c, &[0x48, 0x83, 0xC4, 0x20]); // add rsp, 0x20
    push_bytes(stub_buf, &mut c, &[0xFF, 0x25, 0, 0, 0, 0]); // jmp [rip+resume_slot]
    let slow_jmp_end = c;

    // Align data table to 8 bytes
    while c & 7 != 0 {
        stub_buf[c] = 0xCC;
        c += 1;
    }
    let data_off = c;
    for sig in HOOKED_HANDLERS {
        let va = (base + sig.rva as usize) as u64;
        push_bytes(stub_buf, &mut c, &va.to_le_bytes());
    }
    let resume_slot_off = c;
    push_bytes(stub_buf, &mut c, &((base + VM_RESUME_RVA as usize) as u64).to_le_bytes());
    let hook_slot_off = c;
    push_bytes(stub_buf, &mut c, &(hook_fn as u64).to_le_bytes());

    // Patch RIP-relative displacements & short jumps
    for i in 0..6 {
        let slot_va = stub_va + data_off + i * 8;
        let next_va = stub_va + cmp_fixups[i];
        let disp = (slot_va as i128 - next_va as i128) as i32;
        stub_buf[cmp_fixups[i] - 4..cmp_fixups[i]].copy_from_slice(&disp.to_le_bytes());

        let rel8 = (slow_start as i32 - je_fixups[i] as i32) as i8;
        stub_buf[je_fixups[i] - 1] = rel8 as u8;
    }
    let resume_va = stub_va + resume_slot_off;
    let hook_va = stub_va + hook_slot_off;

    let d_fast = (resume_va as i128 - (stub_va + fast_jmp_end) as i128) as i32;
    stub_buf[fast_jmp_end - 4..fast_jmp_end].copy_from_slice(&d_fast.to_le_bytes());

    let d_call = (hook_va as i128 - (stub_va + slow_call_end) as i128) as i32;
    stub_buf[slow_call_end - 4..slow_call_end].copy_from_slice(&d_call.to_le_bytes());

    let d_slow = (resume_va as i128 - (stub_va + slow_jmp_end) as i128) as i32;
    stub_buf[slow_jmp_end - 4..slow_jmp_end].copy_from_slice(&d_slow.to_le_bytes());

    c
}

/// Idempotently verifies game build + signatures and installs the native Script VM phone hook.
pub fn install() {
    if INSTALL_STATE.swap(1, Ordering::AcqRel) != 0 {
        return;
    }
    if !zrox_rt::link::is_linked() {
        zrox::log!("leonidafpv: phone hook skipped (mod unlinked)");
        return;
    }
    if zrox_rt::link::game_timestamp() != zrox_rt::layout::game::TIMESTAMP {
        zrox::log!("leonidafpv: phone hook skipped (unexpected game build timestamp)");
        return;
    }
    let base = zrox_rt::link::game_base();
    let Some(api) = win32::api() else {
        zrox::log!("leonidafpv: phone hook skipped (win32 APIs unavailable)");
        return;
    };

    for sig in ALL_HANDLERS {
        // SAFETY: verified game image RVA within linked build.
        if !unsafe { verify_handler(base, sig) } {
            zrox::log!("leonidafpv: phone hook skipped (handler {:#x} signature mismatch)", sig.rva);
            return;
        }
    }

    let site = base + VM_CALL_SITE_RVA as usize;
    // SAFETY: reading 14 bytes from linked game `.text` at verified Script VM call site.
    let actual = unsafe { core::slice::from_raw_parts(site as *const u8, VM_CALL_SITE_BYTES.len()) };
    if actual != VM_CALL_SITE_BYTES {
        zrox::log!("leonidafpv: phone hook skipped (VM call site already patched or mismatched)");
        return;
    }

    // SAFETY: reserving/committing a private RW page for the JIT dispatcher stub.
    let stub = unsafe { (api.virtual_alloc)(null(), 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as *mut u8;
    if stub.is_null() {
        zrox::log!("leonidafpv: phone hook skipped (VirtualAlloc failed)");
        return;
    }

    GAME_BASE.store(base, Ordering::Release);
    // SAFETY: writing into freshly allocated 4 KB stub buffer.
    let buf = unsafe { core::slice::from_raw_parts_mut(stub, 4096) };
    buf.fill(0xCC);
    let _stub_len = build_vm_stub(buf, stub as usize, base, phone_vm_hook as *const () as usize);

    let mut old_stub = 0u32;
    // SAFETY: locking stub page RX before publishing site branch.
    if unsafe { (api.virtual_protect)(stub.cast(), 4096, PAGE_EXECUTE_READ, &mut old_stub) } == 0 {
        zrox::log!("leonidafpv: phone hook skipped (VirtualProtect RX failed)");
        return;
    }
    // SAFETY: flushing I-cache for our newly generated stub.
    unsafe { (api.flush_instruction_cache)((api.get_current_process)(), stub.cast(), 4096) };

    let mut patch = [0u8; 14];
    patch[..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
    patch[6..14].copy_from_slice(&(stub as u64).to_le_bytes());

    let mut old_site = 0u32;
    // SAFETY: temporarily making the 14-byte verified `.text` site writable.
    if unsafe { (api.virtual_protect)(site as *const c_void, 14, PAGE_EXECUTE_READWRITE, &mut old_site) } == 0 {
        zrox::log!("leonidafpv: phone hook skipped (VirtualProtect RWX on VM site failed)");
        return;
    }
    // SAFETY: writing our 14-byte verified relay jump over the 14-byte matched site.
    unsafe { copy_nonoverlapping(patch.as_ptr(), site as *mut u8, 14) };
    let mut unused = 0u32;
    // SAFETY: restoring original `.text` page protection & flushing instruction cache.
    unsafe {
        (api.virtual_protect)(site as *const c_void, 14, old_site, &mut unused);
        (api.flush_instruction_cache)((api.get_current_process)(), site as *const c_void, 14);
        install_picture_and_label_hooks(base);
    }

    zrox::log!("leonidafpv: phone hook installed (15th home-grid LeonidaFPV tile active)");
}

/// Returns `true` once when the user clicks the FPV tile inside GTA VI's in-game phone.
pub fn take_launch_request() -> bool {
    LAUNCH_REQUESTED.swap(false, Ordering::AcqRel)
}

/// Ensures the phone VM hook is installed and kicks off lazy GPU upload of our custom icon.
pub fn tick(game: &Game<'_>, _on_foot: bool) {
    install();
    if ICON_HOOKS_OK.load(Ordering::Acquire) && ICON_DICT_KEY.load(Ordering::Acquire) == 0 {
        if let Some((dict_key, tex_hash)) = hero_tex::phone_icon_ready(game) {
            ICON_TEX_HASH.store(tex_hash, Ordering::Release);
            ICON_DICT_KEY.store(dict_key, Ordering::Release);
            zrox::log!(
                "leonidafpv: phone custom icon ready (dict={:#x} tex={:#x})",
                dict_key,
                tex_hash
            );
        }
    }
}

#[inline]
unsafe fn call_1(rva: u32, a0: u64) {
    let base = GAME_BASE.load(Ordering::Acquire);
    let mut args = [a0, 0u64];
    let mut ctx = NativeContext {
        args: args.as_mut_ptr(),
        results: core::ptr::null_mut(),
        arg_cells: 1,
        result_cells: 0,
    };
    let f: HandlerFn = core::mem::transmute(base + rva as usize);
    f(&mut ctx);
}

#[inline]
unsafe fn write_ref(base: usize, slot: usize, target: usize) {
    write_volatile(slot as *mut usize, target);
    if target == 0 {
        return;
    }
    let heap_start = read_volatile((base + RVA_HEAP_START as usize) as *const usize);
    if heap_start == 0 {
        return;
    }
    if target >= heap_start && target < heap_start.saturating_add(0x0020_0000) {
        let card_base = read_volatile((base + RVA_CARD_BASE as usize) as *const usize);
        let card_table = read_volatile((base + RVA_CARD_TABLE as usize) as *const usize);
        if card_base != 0 && card_table != 0 && slot >= card_base && slot < card_base.saturating_add(0x0100_0000) {
            let idx = (slot - card_base) >> 9;
            let byte_ptr = (card_table + idx) as *mut u8;
            let cur = read_volatile(byte_ptr);
            write_volatile(byte_ptr, cur | 0x20);
        }
    }
}

unsafe fn inject_fpv_tile(base: usize, home_obj: usize) {
    let grid_list = read_volatile((home_obj + HOME_GRID_FIELD_ABS) as *const usize);
    if grid_list == 0 {
        return;
    }
    let storage = read_volatile((grid_list + 0x8) as *const usize);
    let count = read_volatile((grid_list + 0x10) as *const u32);
    if storage == 0 || count == 0 {
        return;
    }
    let room = read_volatile((storage + 0xC) as *const u32);
    if count >= room {
        zrox::log!("leonidafpv: phone grid storage full (count={} room={})", count, room);
        return;
    }

    let last_idx = (count - 1) as usize;
    let last_wrapper = read_volatile((storage + 0x28 + last_idx * 8) as *const usize);
    if last_wrapper == 0 {
        return;
    }
    let wrapper_class = read_volatile(last_wrapper as *const usize);
    let last_item = read_volatile((last_wrapper + 0x8) as *const usize);
    if wrapper_class == 0 || last_item == 0 {
        return;
    }
    let item_class = read_volatile(last_item as *const usize);
    if item_class == 0 {
        return;
    }

    let script_new: ScriptNewFn = core::mem::transmute(base + RVA_SCRIPT_NEW as usize);

    let mut new_wrapper: usize = 0;
    script_new(&mut new_wrapper, wrapper_class);
    if new_wrapper == 0 {
        return;
    }

    let grid_list = read_volatile((home_obj + HOME_GRID_FIELD_ABS) as *const usize);
    let storage = read_volatile((grid_list + 0x8) as *const usize);
    if grid_list == 0 || storage == 0 {
        return;
    }
    write_ref(base, storage + 0x28 + (count as usize) * 8, new_wrapper);

    let mut new_item: usize = 0;
    script_new(&mut new_item, item_class);
    if new_item == 0 {
        return;
    }

    let grid_list = read_volatile((home_obj + HOME_GRID_FIELD_ABS) as *const usize);
    let storage = read_volatile((grid_list + 0x8) as *const usize);
    if grid_list == 0 || storage == 0 {
        return;
    }
    let last_wrapper = read_volatile((storage + 0x28 + last_idx * 8) as *const usize);
    let new_wrapper = read_volatile((storage + 0x28 + (count as usize) * 8) as *const usize);
    if last_wrapper == 0 || new_wrapper == 0 {
        return;
    }
    let last_item = read_volatile((last_wrapper + 0x8) as *const usize);
    if last_item == 0 {
        return;
    }

    write_ref(base, new_wrapper + 0x8, new_item);
    write_volatile((new_wrapper + 0x10) as *mut u32, 0);

    let custom_key = ICON_DICT_KEY.load(Ordering::Acquire);
    let use_custom_icon = ICON_HOOKS_OK.load(Ordering::Acquire) && custom_key != 0;
    let icon_key = if use_custom_icon { custom_key } else { FALLBACK_ICON_KEY };
    let label_hash = if LABEL_HOOKS_OK.load(Ordering::Acquire) {
        FPV_LABEL_HASH
    } else {
        FALLBACK_LABEL_HASH
    };

    copy_nonoverlapping((last_item + 0x8) as *const u8, (new_item + 0x8) as *mut u8, 0x20);
    let f = new_item + 0x8;
    write_volatile((f + 0x00) as *mut u32, FPV_APP_ID);
    write_volatile((f + 0x04) as *mut u32, label_hash);
    write_volatile((f + 0x08) as *mut u64, icon_key);
    write_volatile((f + 0x10) as *mut u8, if use_custom_icon { 0 } else { 1 });

    call_1(H_FIELD_CHANGED.rva, (f + 0x00) as u64);
    call_1(H_FIELD_CHANGED.rva, (f + 0x08) as u64);
    call_1(H_FIELD_CHANGED.rva, (f + 0x10) as u64);
    call_1(H_FIELD_CHANGED.rva, (f + 0x04) as u64);

    write_volatile((grid_list + 0x10) as *mut u32, count + 1);
    let ver = read_volatile((grid_list + 0x14) as *const u32);
    write_volatile((grid_list + 0x14) as *mut u32, ver.wrapping_add(1));
    call_1(H_ARR_APPENDED.rva, (home_obj + HOME_GRID_FIELD_ABS) as u64);

    zrox::log!(
        "leonidafpv: phone tile injected at idx={} custom_icon={} custom_label={}",
        count,
        use_custom_icon,
        LABEL_HOOKS_OK.load(Ordering::Acquire)
    );
}

unsafe extern "system" fn phone_vm_hook(ctx: *mut NativeContext, handler: usize) {
    let orig: HandlerFn = core::mem::transmute(handler);
    if ctx.is_null() || (*ctx).arg_cells < 0 {
        orig(ctx);
        return;
    }

    let base = GAME_BASE.load(Ordering::Acquire);
    let rva = handler.saturating_sub(base) as u32;
    let argc = (*ctx).arg_cells;
    let args = (*ctx).args;
    let st = &mut *addr_of_mut!(FILL_STATE);

    if rva == H_UNREG_OBJ.rva {
        if argc >= 1 && !args.is_null() && (*args as usize) == st.home_obj {
            st.home_obj = 0;
            st.saw_cleared = false;
            st.append_count = 0;
            st.injected = false;
            st.focused_ours = false;
            st.label_pending = false;
        }
        orig(ctx);
        return;
    }

    if rva == H_LOCALIZED_TEXT.rva {
        if st.home_obj != 0
            && st.saw_cleared
            && st.append_count >= 10
            && !st.injected
            && argc >= 2
            && !args.is_null()
            && (*args.add(1) as u32) == LABEL_NOTIF_CARD
        {
            st.injected = true;
            st.saw_cleared = false;
            inject_fpv_tile(base, st.home_obj);
        }
        orig(ctx);
        return;
    }

    if rva == H_PEEK_MSG.rva
        && st.focused_ours
        && st.label_pending
        && st.home_obj != 0
        && LABEL_HOOKS_OK.load(Ordering::Acquire)
        && argc >= 1
        && !args.is_null()
        && (*args as u32) == QUEUE_CELLPHONE
    {
        st.label_pending = false;
        let p44 = st.home_obj + HOME_LABEL_A_ABS;
        let p48 = st.home_obj + HOME_LABEL_B_ABS;
        write_volatile(p44 as *mut u32, FPV_LABEL_HASH);
        write_volatile(p48 as *mut u32, FPV_LABEL_HASH);
        call_1(H_FIELD_CHANGED.rva, p44 as u64);
        call_1(H_FIELD_CHANGED.rva, p48 as u64);
    }

    orig(ctx);

    if rva == H_REG_OBJ.rva {
        if argc >= 2 && !args.is_null() && (*args as u32) == HOME_OBJ_NAME {
            let obj = *args.add(1) as usize;
            if obj != 0 {
                st.home_obj = obj;
                st.saw_cleared = false;
                st.append_count = 0;
                st.injected = false;
                st.focused_ours = false;
                st.label_pending = false;
            }
        }
    } else if rva == H_ARR_CLEARED.rva {
        if st.home_obj != 0 && argc >= 1 && !args.is_null() && (*args as usize) == st.home_obj + HOME_GRID_FIELD_ABS {
            st.saw_cleared = true;
            st.append_count = 0;
            st.injected = false;
            st.focused_ours = false;
            st.label_pending = false;
        }
    } else if rva == H_ARR_APPENDED.rva {
        if st.home_obj != 0
            && st.saw_cleared
            && argc >= 1
            && !args.is_null()
            && (*args as usize) == st.home_obj + HOME_GRID_FIELD_ABS
        {
            st.append_count = st.append_count.saturating_add(1);
        }
    } else if rva == H_PEEK_MSG.rva {
        let res = (*ctx).results;
        if (*ctx).result_cells >= 1
            && !res.is_null()
            && (read_unaligned(res) & 0xFFFF_FFFF) != 0
            && argc >= 2
            && !args.is_null()
            && (*args as u32) == QUEUE_CELLPHONE
        {
            let evt = *args.add(1) as *mut u32;
            if !evt.is_null() {
                let kind = read_volatile(evt);
                let w1 = read_volatile(evt.add(1));
                let w2 = read_volatile(evt.add(2));
                if kind == EVT_ITEM_FOCUSED {
                    if w2 == FPV_APP_ID {
                        st.focused_ours = true;
                        st.label_pending = true;
                        write_volatile(evt.add(1), SETTINGS_APP_INDEX);
                        write_volatile(evt.add(2), SETTINGS_APP_ID);
                    } else {
                        st.focused_ours = false;
                        st.label_pending = false;
                    }
                } else if kind == EVT_ITEM_SELECTED && st.focused_ours {
                    if w1 == 0 && w2 == ACT_HOME_A {
                        st.focused_ours = false;
                        st.label_pending = false;
                        write_volatile(evt.add(2), ACT_HOME_B_CLOSE);
                        LAUNCH_REQUESTED.store(true, Ordering::Release);
                        zrox::log!("leonidafpv: phone LeonidaFPV tile selected -> launching drone");
                    } else if w2 == ACT_HOME_B_CLOSE {
                        st.focused_ours = false;
                        st.label_pending = false;
                    }
                }
            }
        }
    }
}
