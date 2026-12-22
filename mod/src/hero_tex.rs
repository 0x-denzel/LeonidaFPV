//! Lazy GTA VI GPU texture uploader for the 4 pre-baked 24-frame 3D drone turntable sheets.
//! GTA VI Scaleform rejects SWF Tag 21 embedded bitmaps, so we upload RGBA DDS textures through
//! `Game::create_texture` and pass their `img://<dict_key>/<tex_hash>` URLs to `MenuPanel.hx`.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::UnsafeCell;

use zrox::textures::{self, RuntimeTexture};
use zrox::Game;

static AVATA2_RLE: &[u8] = include_bytes!("hero_assets/hero_avata2.rle");
static FIVE_RLE: &[u8] = include_bytes!("hero_assets/hero_five.rle");
static WHOOP75_RLE: &[u8] = include_bytes!("hero_assets/hero_whoop75.rle");
static WHOOP65_RLE: &[u8] = include_bytes!("hero_assets/hero_whoop65.rle");
static ERA_RLE: &[u8] = include_bytes!("hero_assets/hero_era.rle");
static ERA_NANO_RLE: &[u8] = include_bytes!("hero_assets/hero_era_nano.rle");
static CHUPITO_RLE: &[u8] = include_bytes!("hero_assets/hero_chupito.rle");
static MOJITO_RLE: &[u8] = include_bytes!("hero_assets/hero_mojito.rle");
static MAVIC3_RLE: &[u8] = include_bytes!("hero_assets/hero_mavic3.rle");
/// The game's own drone (model.rs HASH), which flies for the SkyDart350.
static GTA_RLE: &[u8] = include_bytes!("hero_assets/hero_gta.rle");
/// More of the game's drones, as loader/src/game_drones.rs refits them.
static FLUID75_RLE: &[u8] = include_bytes!("hero_assets/hero_fluid75.rle");
static SLAYER_RLE: &[u8] = include_bytes!("hero_assets/hero_slayer.rle");
static NOMADE_RLE: &[u8] = include_bytes!("hero_assets/hero_nomade.rle");
static RADIO_BOXER_RLE: &[u8] = include_bytes!("hero_assets/radio_boxer.rle");
/// The combo HUD art (tools/bake_combo_sheet.py), shown by Osd.hx.
static COMBO_SHEET_RLE: &[u8] = include_bytes!("hero_assets/combo_sheet.rle");
static PHONE_ICON_RLE: &[u8] = include_bytes!("hero_assets/phone_icon.rle");
static OSD_BG_RLE: &[u8] = include_bytes!("hero_assets/osd_preview_bg.rle");
static OSD_OV_AVATA2_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_avata2.rle");
static OSD_OV_O4_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_o4.rle");
static OSD_OV_BF_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_betaflight.rle");
static OSD_OV_SIMPLE_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_simple.rle");
static OSD_OV_TRICKS_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_tricks.rle");
static OSD_OV_A1_RLE: &[u8] = include_bytes!("hero_assets/osd_ov_a1.rle");
static ABOUT_SOCIALS_RLE: &[u8] = include_bytes!("hero_assets/about_socials.rle");

const NAMES: [&str; 24] = [
    "lfpv_hero_avata2",
    "lfpv_hero_five",
    "lfpv_hero_whoop75",
    "lfpv_hero_whoop65",
    "lfpv_radio_boxer",
    "lfpv_combo_sheet",
    "lfpv_phone_icon",
    "lfpv_osd_bg",
    "lfpv_osd_avata2",
    "lfpv_osd_o4",
    "lfpv_osd_bf",
    "lfpv_osd_simple",
    "lfpv_about_socials",
    "lfpv_osd_ov_tricks",
    "lfpv_osd_a1",
    "lfpv_hero_era",
    "lfpv_hero_era_nano",
    "lfpv_hero_chupito",
    "lfpv_hero_mojito",
    "lfpv_hero_mavic3",
    "lfpv_hero_gta",
    "lfpv_hero_fluid75",
    "lfpv_hero_slayer",
    "lfpv_hero_nomade",
];

enum Entry {
    Idle,
    Pending(RuntimeTexture),
    Ready(RuntimeTexture, String),
    Failed,
}

struct Bank {
    entries: [Entry; 24],
    /// How often each was freed: part of its name, so the movie never meets a freed one again.
    freed: [u32; 24],
    /// When the menu closed (`u64::MAX`: it is open, 0: nothing left to free).
    closed_ms: u64,
}

struct Slot(UnsafeCell<Bank>);
unsafe impl Sync for Slot {}

static BANK: Slot = Slot(UnsafeCell::new(Bank {
    entries: [
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
        Entry::Idle, Entry::Idle, Entry::Idle, Entry::Idle,
    ],
    freed: [0; 24],
    closed_ms: 0,
}));

/// The drone turntables: 17 MB each on the graphics card, and the same in memory.
fn is_turntable(idx: usize) -> bool {
    matches!(idx, 0..=3 | 15..=23)
}

fn name_of(b: &Bank, idx: usize) -> String {
    match b.freed[idx] {
        0 => String::from(NAMES[idx]),
        n => alloc::format!("{}_{n}", NAMES[idx]),
    }
}

/// Every frame. Frees the turntables 2 s after the menu closed: MenuPanel.hx lets go of its one
/// when it closes, and the game may still be drawing the last frames with it.
pub fn tick(game: &Game<'_>, menu_open: bool) {
    let b = bank();
    if menu_open {
        b.closed_ms = u64::MAX;
        return;
    }
    let now = game.now_ms();
    if b.closed_ms == u64::MAX {
        b.closed_ms = now.max(1);
    }
    if b.closed_ms == 0 || now < b.closed_ms + 2000 {
        return;
    }
    let mut waiting = false;
    for idx in (0..NAMES.len()).filter(|&i| is_turntable(i)) {
        match &b.entries[idx] {
            Entry::Ready(tex, _) => {
                tex.release(game);
                b.entries[idx] = Entry::Idle;
                b.freed[idx] += 1;
            }
            // Still on its way: url_for_idx makes it Ready, or Failed.
            Entry::Pending(_) => {
                url_for_idx(game, idx);
                waiting |= matches!(b.entries[idx], Entry::Ready(..) | Entry::Pending(_));
            }
            _ => {}
        }
    }
    if !waiting {
        b.closed_ms = 0;
    }
}

fn bank() -> &'static mut Bank {
    // SAFETY: home thread only.
    unsafe { &mut *BANK.0.get() }
}

fn kind_index(kind: &str) -> usize {
    match kind {
        "avata2" => 0,
        "whoop75" => 2,
        "whoop65" => 3,
        "era" => 15,
        "era_nano" => 16,
        "chupito" => 17,
        "mojito" => 18,
        "mavic3" => 19,
        "gta" => 20,
        "fluid75" => 21,
        "slayer" => 22,
        "nomade" => 23,
        _ => 1,
    }
}

fn decode_rle(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if data.len() < 4 {
        return None;
    }
    let w = u16::from_le_bytes([data[0], data[1]]) as u32;
    let h = u16::from_le_bytes([data[2], data[3]]) as u32;
    let total = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    let mut out = vec![0u8; total];
    let mut src = 4usize;
    let mut dst = 0usize;
    while src < data.len() && dst < total {
        let tag = data[src];
        src += 1;
        if tag == 0 {
            if src + 1 >= data.len() {
                break;
            }
            let cnt = u16::from_le_bytes([data[src], data[src + 1]]) as usize;
            src += 2;
            dst = dst.saturating_add(cnt * 4).min(total);
        } else {
            let bytes = (tag as usize) * 4;
            if src + bytes > data.len() || dst + bytes > total {
                break;
            }
            out[dst..dst + bytes].copy_from_slice(&data[src..src + bytes]);
            src += bytes;
            dst += bytes;
        }
    }
    Some((w, h, out))
}

/// Returns the `img://<dict_key>/<tex_hash>` URL for `kind` once uploaded to GTA VI's TXD store,
/// kicking off the background GPU upload on first request.
pub fn url_for(game: &Game<'_>, kind: &str) -> String {
    url_for_idx(game, kind_index(kind))
}

/// Returns the `img://<dict_key>/<tex_hash>` URL for the 24-frame 3D Radiomaster Boxer controller sheet.
pub fn url_for_radio(game: &Game<'_>) -> String {
    url_for_idx(game, 4)
}

/// Returns the img://<dict_key>/<tex_hash> URL for the combo HUD sheet (empty until uploaded).
pub fn url_for_combo(game: &Game<'_>) -> String {
    url_for_idx(game, 5)
}

/// Returns the img://<dict_key>/<tex_hash> URL for the 640x360 OSD preview backdrop.
pub fn url_for_osd_bg(game: &Game<'_>) -> String {
    url_for_idx(game, 7)
}

/// Returns the img://<dict_key>/<tex_hash> URL for the baked OSD preview overlay.
pub fn url_for_osd_ov(game: &Game<'_>, osd_mode: i32) -> String {
    match osd_mode {
        0 => url_for_idx(game, 8),
        1 => url_for_idx(game, 9),
        2 => url_for_idx(game, 14),
        3 => url_for_idx(game, 10),
        4 => url_for_idx(game, 11),
        _ => String::new(),
    }
}

/// Returns the img://<dict_key>/<tex_hash> URL for the 655x58 About social icons strip.
pub fn url_for_about_socials(game: &Game<'_>) -> String {
    url_for_idx(game, 12)
}

/// Returns the img://<dict_key>/<tex_hash> URL for the 640x360 baked tricks combo preview overlay.
pub fn url_for_osd_tricks(game: &Game<'_>) -> String {
    url_for_idx(game, 13)
}

/// Uploads the 128x128 phone app icon once and returns `(dict_key, tex_hash)` when ready.
pub fn phone_icon_ready(game: &Game<'_>) -> Option<(u64, u32)> {
    let url = url_for_idx(game, 6);
    if url.is_empty() {
        return None;
    }
    if let Entry::Ready(tex, _) = &bank().entries[6] {
        return tex.dict(game).map(|d| (d.key(), textures::hash(NAMES[6])));
    }
    None
}

fn url_for_idx(game: &Game<'_>, idx: usize) -> String {
    let b = bank();
    let pending = match &b.entries[idx] {
        Entry::Ready(_, url) => return url.clone(),
        Entry::Failed => return String::new(),
        Entry::Pending(tex) => Some(*tex),
        Entry::Idle => None,
    };
    if let Some(tex) = pending {
        if tex.is_ready(game) {
            if let Some(dict) = tex.dict(game) {
                let name = name_of(b, idx);
                let path = textures::image_path(dict, textures::hash(&name));
                zrox::log!("leonidafpv: hero texture ready ({name}) -> {path}");
                b.entries[idx] = Entry::Ready(tex, path.clone());
                return path;
            }
        } else if tex.failed(game) {
            zrox::log!("leonidafpv: hero texture failed ({})", NAMES[idx]);
            b.entries[idx] = Entry::Failed;
        }
        return String::new();
    }

    let raw = match idx {
        0 => AVATA2_RLE,
        2 => WHOOP75_RLE,
        3 => WHOOP65_RLE,
        4 => RADIO_BOXER_RLE,
        5 => COMBO_SHEET_RLE,
        6 => PHONE_ICON_RLE,
        7 => OSD_BG_RLE,
        8 => OSD_OV_AVATA2_RLE,
        9 => OSD_OV_O4_RLE,
        10 => OSD_OV_BF_RLE,
        11 => OSD_OV_SIMPLE_RLE,
        12 => ABOUT_SOCIALS_RLE,
        13 => OSD_OV_TRICKS_RLE,
        14 => OSD_OV_A1_RLE,
        15 => ERA_RLE,
        16 => ERA_NANO_RLE,
        17 => CHUPITO_RLE,
        18 => MOJITO_RLE,
        19 => MAVIC3_RLE,
        20 => GTA_RLE,
        21 => FLUID75_RLE,
        22 => SLAYER_RLE,
        23 => NOMADE_RLE,
        _ => FIVE_RLE,
    };
    let Some((w, h, rgba)) = decode_rle(raw) else {
        b.entries[idx] = Entry::Failed;
        return String::new();
    };
    match game.create_texture(&name_of(b, idx), w, h, &rgba) {
        Ok(tex) => {
            b.entries[idx] = Entry::Pending(tex);
        }
        Err(e) => {
            zrox::log!("leonidafpv: create_texture({}) failed: {e}", NAMES[idx]);
            b.entries[idx] = Entry::Failed;
        }
    }
    String::new()
}

pub fn unload(game: &Game<'_>) {
    let b = bank();
    for entry in &mut b.entries {
        match core::mem::replace(entry, Entry::Idle) {
            Entry::Pending(tex) | Entry::Ready(tex, _) => tex.release(game),
            Entry::Idle | Entry::Failed => {}
        }
    }
}
