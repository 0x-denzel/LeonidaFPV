#![windows_subsystem = "windows"]

mod installer;

use std::cell::RefCell;
use std::ffi::OsString;
use std::mem;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use installer::{
    check_for_updates, detect_runners, detect_running_processes, install_to_target,
    is_mod_installed, uninstall_from_target, RunnerTarget, UpdateCheck, PAYLOAD_FILES, VERSION,
};
use windows_sys::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse,
    EndPaint, FillRect, GetTextExtentPoint32W, InvalidateRect, LineTo, MoveToEx,
    RemoveFontMemResourceEx, RoundRect, SelectObject, SetBkMode, SetPixelV, SetTextColor,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER,
    DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FF_SWISS,
    FW_BOLD, FW_NORMAL, HBITMAP, HDC, HFONT, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY,
    TRANSPARENT,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, ShellExecuteW, BIF_NEWDIALOGSTYLE,
    BIF_RETURNONLYFSDIRS, BROWSEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetMessageW, GetSystemMetrics, LoadCursorW, LoadIconW, MessageBoxW,
    PeekMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, ShowWindow,
    TranslateMessage, ICON_BIG, ICON_SMALL, IDC_ARROW, IDC_HAND, IDRETRY, IDYES,
    MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_RETRYCANCEL, MB_YESNO, MINMAXINFO, MSG,
    PM_REMOVE, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WM_CREATE, WM_DESTROY, WM_ERASEBKGND,
    WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_SETCURSOR,
    WM_SETICON, WM_SIZE, WNDCLASSW, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_THICKFRAME, WS_VISIBLE,
};

// Embedded Saira & Saira Condensed fonts from mod/movie/
const FONT_SC_BOLD: &[u8] = include_bytes!(env!("FONT_SAIRA_COND_BOLD"));
const FONT_SC_SEMI: &[u8] = include_bytes!(env!("FONT_SAIRA_COND_SEMI"));
const FONT_SAIRA_REG: &[u8] = include_bytes!(env!("FONT_SAIRA_REG"));
const FONT_SAIRA_SEMI: &[u8] = include_bytes!(env!("FONT_SAIRA_SEMI"));

// Baked 16x16 alpha masks from DeraFPV social icon set
const ICON_IG_ALPHA: &[u8] = include_bytes!("../assets/ig_16.alpha");
const ICON_TIKTOK_ALPHA: &[u8] = include_bytes!("../assets/tiktok_16.alpha");
const ICON_YT_ALPHA: &[u8] = include_bytes!("../assets/yt_16.alpha");

// LeonidaFPV Menu Palette (matches design/menu-prototype/index.html)
const COL_BG_TOP: (u8, u8, u8) = (0x2B, 0x22, 0x33);
const COL_BG_BOT: (u8, u8, u8) = (0x0D, 0x09, 0x11);
const COL_GLASS: COLORREF = rgb(0x1C, 0x16, 0x1E);
const COL_TAB_BG: COLORREF = rgb(0x18, 0x12, 0x1B);
const COL_ROW: COLORREF = rgb(0x14, 0x10, 0x16);
const COL_ROW_HOVER: COLORREF = rgb(0x28, 0x21, 0x2C);
const COL_LINE: COLORREF = rgb(0x3E, 0x36, 0x44);
const COL_TEXT: COLORREF = rgb(0xFF, 0xFF, 0xFF);
const COL_MUTED: COLORREF = rgb(0xAD, 0xA4, 0xB4);
const COL_PINK: COLORREF = rgb(0xFF, 0x3D, 0x8B);
const COL_ORANGE: COLORREF = rgb(0xFF, 0x8A, 0x3D);
const COL_TEAL: COLORREF = rgb(0x4F, 0xD1, 0xC5);
const COL_CYAN: COLORREF = rgb(0x38, 0xD9, 0xF5);
const COL_GREEN: COLORREF = rgb(0x3D, 0xDC, 0x84);
const COL_RED: COLORREF = rgb(0xFF, 0x5A, 0x5A);
const COL_BTN_DANGER: COLORREF = rgb(0x2E, 0x16, 0x20);
const COL_BTN_DANGER_HOVER: COLORREF = rgb(0x42, 0x1D, 0x2C);

const DEFAULT_W: i32 = 960;
const DEFAULT_H: i32 = 600;
const MIN_W: i32 = 820;
const MIN_H: i32 = 550;
const MAX_VISIBLE_ROWS: usize = 5;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), num: i32, den: i32) -> COLORREF {
    if den <= 0 {
        return rgb(a.0, a.1, a.2);
    }
    let r = a.0 as i32 + ((b.0 as i32 - a.0 as i32) * num) / den;
    let g = a.1 as i32 + ((b.1 as i32 - a.1 as i32) * num) / den;
    let bl = a.2 as i32 + ((b.2 as i32 - a.2 as i32) * num) / den;
    rgb(r as u8, g as u8, bl as u8)
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Tab {
    Install,
    Contents,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum HitId {
    TabInstall,
    TabContents,
    CheckUpdates,
    OpenFolder,
    Row(usize),
    CustomRow,
    BrowseBtn,
    InstallBtn,
    UninstallBtn,
    CloseBtn,
    IgIcon,
    TikTokIcon,
    YtIcon,
    SocialHandle,
    LicensesLink,
    SourceLink,
}

struct Layout {
    w: i32,
    h: i32,
    pad: i32,
    panel_top: i32,
    panel_bot: i32,
    left_x: i32,
    left_r: i32,
    div_x: i32,
    right_x: i32,
    right_r: i32,
}

impl Layout {
    fn from_client(w: i32, h: i32) -> Self {
        let pad = 28;
        let footer_h = 34;
        let panel_top = 128;
        let panel_bot = (h - footer_h - 10).max(panel_top + 320);
        let inner_w = (w - pad * 2).max(600);
        let div_x = pad + (inner_w * 54) / 100;
        Self {
            w,
            h,
            pad,
            panel_top,
            panel_bot,
            left_x: pad + 24,
            left_r: div_x - 22,
            div_x,
            right_x: div_x + 24,
            right_r: w - pad - 24,
        }
    }

    fn open_folder(&self) -> RECT {
        RECT {
            left: self.w - self.pad - 132,
            top: 26,
            right: self.w - self.pad,
            bottom: 64,
        }
    }

    fn check_updates(&self) -> RECT {
        let of = self.open_folder();
        RECT {
            left: of.left - 166,
            top: 26,
            right: of.left - 10,
            bottom: 64,
        }
    }

    fn tab_install(&self) -> RECT {
        RECT {
            left: self.pad,
            top: 82,
            right: self.pad + 148,
            bottom: self.panel_top,
        }
    }

    fn tab_contents(&self) -> RECT {
        RECT {
            left: self.pad + 148,
            top: 82,
            right: self.pad + 308,
            bottom: self.panel_top,
        }
    }

    fn row(&self, idx: usize) -> RECT {
        let avail_h = (self.panel_bot - self.panel_top - 64).max(260);
        let step = (avail_h / (MAX_VISIBLE_ROWS as i32 + 1)).clamp(50, 66);
        let row_h = step - 8;
        let top = self.panel_top + 50 + (idx as i32) * step;
        RECT {
            left: self.left_x,
            top,
            right: self.left_r,
            bottom: top + row_h,
        }
    }

    fn custom_row(&self, visible_count: usize) -> RECT {
        let mut r = self.row(visible_count);
        r.right -= 110;
        r
    }

    fn browse_btn(&self, visible_count: usize) -> RECT {
        let r = self.row(visible_count);
        RECT {
            left: r.right - 102,
            top: r.top + 4,
            right: r.right,
            bottom: r.bottom - 4,
        }
    }

    fn install_btn(&self) -> RECT {
        RECT {
            left: self.right_x,
            top: self.panel_bot - 60,
            right: self.right_r,
            bottom: self.panel_bot - 18,
        }
    }

    fn uninstall_btn(&self) -> RECT {
        let mid = (self.right_x + self.right_r) / 2 - 5;
        RECT {
            left: self.right_x,
            top: self.panel_bot - 106,
            right: mid,
            bottom: self.panel_bot - 68,
        }
    }

    fn close_btn(&self) -> RECT {
        let mid = (self.right_x + self.right_r) / 2 + 5;
        RECT {
            left: mid,
            top: self.panel_bot - 106,
            right: self.right_r,
            bottom: self.panel_bot - 68,
        }
    }

    fn social_ig(&self) -> RECT {
        let cy = (self.panel_bot + self.h) / 2;
        RECT {
            left: self.pad,
            top: cy - 8,
            right: self.pad + 16,
            bottom: cy + 8,
        }
    }

    fn social_tiktok(&self) -> RECT {
        let cy = (self.panel_bot + self.h) / 2;
        RECT {
            left: self.pad + 22,
            top: cy - 8,
            right: self.pad + 38,
            bottom: cy + 8,
        }
    }

    fn social_yt(&self) -> RECT {
        let cy = (self.panel_bot + self.h) / 2;
        RECT {
            left: self.pad + 44,
            top: cy - 8,
            right: self.pad + 60,
            bottom: cy + 8,
        }
    }

    // Footer links, right-aligned: ... CREDITS  LICENSES  SOURCE CODE
    fn footer_source(&self) -> RECT {
        let cy = (self.panel_bot + self.h) / 2;
        RECT {
            left: self.w - self.pad - 104,
            top: cy - 12,
            right: self.w - self.pad,
            bottom: cy + 12,
        }
    }

    fn footer_licenses(&self) -> RECT {
        let src = self.footer_source();
        RECT {
            left: src.left - 18 - 76,
            top: src.top,
            right: src.left - 18,
            bottom: src.bottom,
        }
    }

    fn social_handle(&self, w: i32) -> RECT {
        let cy = (self.panel_bot + self.h) / 2;
        RECT {
            left: self.pad + 68,
            top: cy - 12,
            right: self.pad + 68 + w,
            bottom: cy + 12,
        }
    }
}

struct AppState {
    hwnd: HWND,
    client_w: i32,
    client_h: i32,
    tab: Tab,
    targets: Vec<RunnerTarget>,
    custom_path: Option<PathBuf>,
    custom_selected: bool,
    hover: Option<HitId>,
    pressed: Option<HitId>,
    handle_rect: RECT,
    progress_pct: usize,
    status_text: String,
    is_busy: bool,
    install_done: bool,
    has_error: bool,
    font_handles: Vec<HANDLE>,
    // GDI fonts using exact Win32 family names
    f_wordmark: HFONT,
    f_tab: HFONT,
    f_head: HFONT,
    f_row: HFONT,
    f_val: HFONT,
    f_body: HFONT,
    f_small: HFONT,
    f_link_under: HFONT,
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn create_font(height: i32, weight: i32, underline: bool, face: &str) -> HFONT {
    let wide = to_wide(face);
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            if underline { 1 } else { 0 },
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            wide.as_ptr(),
        )
    }
}

fn register_embedded_font(bytes: &[u8]) -> Option<HANDLE> {
    let mut count: u32 = 0;
    let h = unsafe { AddFontMemResourceEx(bytes.as_ptr() as *const _, bytes.len() as u32, null(), &mut count) };
    if h.is_null() {
        None
    } else {
        Some(h)
    }
}

unsafe fn measure_text_w(hdc: HDC, font: HFONT, text: &str) -> i32 {
    let old = SelectObject(hdc, font);
    let wide: Vec<u16> = text.encode_utf16().collect();
    let mut sz: SIZE = mem::zeroed();
    if !wide.is_empty() {
        GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
    }
    SelectObject(hdc, old);
    sz.cx
}

fn pt_in(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn hit_test(st: &AppState, x: i32, y: i32) -> Option<HitId> {
    let lay = Layout::from_client(st.client_w, st.client_h);
    if pt_in(&lay.open_folder(), x, y) {
        return Some(HitId::OpenFolder);
    }
    if pt_in(&lay.check_updates(), x, y) {
        return Some(HitId::CheckUpdates);
    }
    if pt_in(&lay.tab_install(), x, y) {
        return Some(HitId::TabInstall);
    }
    if pt_in(&lay.tab_contents(), x, y) {
        return Some(HitId::TabContents);
    }
    if st.tab == Tab::Install {
        let visible = st.targets.len().min(MAX_VISIBLE_ROWS);
        for i in 0..visible {
            if pt_in(&lay.row(i), x, y) {
                return Some(HitId::Row(i));
            }
        }
        if pt_in(&lay.custom_row(visible), x, y) {
            return Some(HitId::CustomRow);
        }
        if pt_in(&lay.browse_btn(visible), x, y) {
            return Some(HitId::BrowseBtn);
        }
    }
    if pt_in(&lay.install_btn(), x, y) {
        return Some(HitId::InstallBtn);
    }
    if pt_in(&lay.uninstall_btn(), x, y) {
        return Some(HitId::UninstallBtn);
    }
    if pt_in(&lay.close_btn(), x, y) {
        return Some(HitId::CloseBtn);
    }
    if pt_in(&lay.social_ig(), x, y) {
        return Some(HitId::IgIcon);
    }
    if pt_in(&lay.social_tiktok(), x, y) {
        return Some(HitId::TikTokIcon);
    }
    if pt_in(&lay.social_yt(), x, y) {
        return Some(HitId::YtIcon);
    }
    if pt_in(&st.handle_rect, x, y) {
        return Some(HitId::SocialHandle);
    }
    if pt_in(&lay.footer_licenses(), x, y) {
        return Some(HitId::LicensesLink);
    }
    if pt_in(&lay.footer_source(), x, y) {
        return Some(HitId::SourceLink);
    }
    None
}

fn collect_selected_targets(st: &AppState) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for t in &st.targets {
        if t.selected {
            out.push((t.name.clone(), t.mods_dir.clone()));
        }
    }
    if st.custom_selected {
        if let Some(ref p) = st.custom_path {
            if !out.iter().any(|(_, existing)| existing == p) {
                out.push(("Custom".to_string(), p.clone()));
            }
        }
    }
    out
}

fn can_install(st: &AppState) -> bool {
    !st.is_busy && !collect_selected_targets(st).is_empty()
}

fn can_uninstall(st: &AppState) -> bool {
    !st.is_busy
        && collect_selected_targets(st)
            .iter()
            .any(|(_, p)| is_mod_installed(p))
}

fn set_status(pct: usize, msg: &str, is_err: bool) {
    let hwnd = STATE.with(|cell| {
        if let Ok(mut borrow) = cell.try_borrow_mut() {
            if let Some(st) = borrow.as_mut() {
                st.progress_pct = pct.min(100);
                st.status_text = msg.to_string();
                st.has_error = is_err;
                return Some(st.hwnd);
            }
        }
        None
    });
    if let Some(hwnd) = hwnd {
        unsafe {
            InvalidateRect(hwnd, null(), 0);
            let mut m: MSG = mem::zeroed();
            while PeekMessageW(&mut m, hwnd, WM_PAINT, WM_PAINT, PM_REMOVE) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}

fn ensure_game_closed(hwnd: HWND) -> bool {
    loop {
        let running = detect_running_processes();
        if running.is_empty() {
            return true;
        }
        let msg = format!(
            "The following game/runner process(es) are currently running:\n\n  {}\n\nPlease close them before updating mod files, then click Retry.",
            running.join(", ")
        );
        let wmsg = to_wide(&msg);
        let wtitle = to_wide("LeonidaFPV Installer - Game Running");
        let res = unsafe {
            MessageBoxW(
                hwnd,
                wmsg.as_ptr(),
                wtitle.as_ptr(),
                MB_RETRYCANCEL | MB_ICONWARNING,
            )
        };
        if res != IDRETRY {
            return false;
        }
    }
}

fn run_install() {
    let info = STATE.with(|cell| {
        let Ok(st) = cell.try_borrow() else {
            return None;
        };
        let st = st.as_ref()?;
        Some((st.hwnd, collect_selected_targets(st)))
    });
    let Some((hwnd, selected)) = info else {
        return;
    };

    if selected.is_empty() || !ensure_game_closed(hwnd) {
        return;
    }

    STATE.with(|cell| {
        if let Ok(mut st) = cell.try_borrow_mut() {
            if let Some(st) = st.as_mut() {
                st.is_busy = true;
                st.install_done = false;
                st.has_error = false;
            }
        }
    });

    let total_targets = selected.len();
    let mut all_ok = true;
    let mut any_preserved = false;
    let mut files_total = 0usize;

    for (t_idx, (name, dir)) in selected.iter().enumerate() {
        let res = install_to_target(dir, |step, total, msg| {
            let base = t_idx * 100 / total_targets;
            let span = 100 / total_targets;
            let pct = base + (step * span / total.max(1));
            set_status(pct, &format!("[{name}] {msg}"), false);
        });

        match res {
            Ok(report) => {
                files_total += report.files_written;
                if report.preserved_config {
                    any_preserved = true;
                }
            }
            Err(err) => {
                all_ok = false;
                set_status(0, &err, true);
                unsafe {
                    MessageBoxW(
                        hwnd,
                        to_wide(&err).as_ptr(),
                        to_wide("LeonidaFPV Installer - Error").as_ptr(),
                        MB_OK | MB_ICONWARNING,
                    );
                }
                break;
            }
        }
    }

    STATE.with(|cell| {
        if let Ok(mut st) = cell.try_borrow_mut() {
            if let Some(st) = st.as_mut() {
                st.is_busy = false;
                for t in &mut st.targets {
                    t.installed = is_mod_installed(&t.mods_dir);
                }
                if all_ok {
                    st.progress_pct = 100;
                    st.install_done = true;
                    let suffix = if any_preserved {
                        " (settings preserved)"
                    } else {
                        ""
                    };
                    st.status_text = format!(
                        "Installed v{VERSION} ({files_total} files to {total_targets} target(s)){suffix}."
                    );
                }
            }
        }
    });
    unsafe { InvalidateRect(hwnd, null(), 0) };
}

fn run_uninstall() {
    let info = STATE.with(|cell| {
        let Ok(st) = cell.try_borrow() else {
            return None;
        };
        let st = st.as_ref()?;
        let list: Vec<(String, PathBuf)> = collect_selected_targets(st)
            .into_iter()
            .filter(|(_, p)| is_mod_installed(p))
            .collect();
        Some((st.hwnd, list))
    });
    let Some((hwnd, selected)) = info else {
        return;
    };

    if selected.is_empty() {
        return;
    }

    let confirm_msg = format!(
        "Remove LeonidaFPV mod files from {} selected location(s)?\n\nYour settings (leonidafpv.ini, spots.txt, and %APPDATA%\\libfpv) will be preserved.",
        selected.len()
    );
    let res = unsafe {
        MessageBoxW(
            hwnd,
            to_wide(&confirm_msg).as_ptr(),
            to_wide("LeonidaFPV Installer - Uninstall").as_ptr(),
            MB_YESNO | MB_ICONINFORMATION,
        )
    };
    if res != IDYES || !ensure_game_closed(hwnd) {
        return;
    }

    STATE.with(|cell| {
        if let Ok(mut st) = cell.try_borrow_mut() {
            if let Some(st) = st.as_mut() {
                st.is_busy = true;
                st.install_done = false;
                st.has_error = false;
            }
        }
    });

    let total_targets = selected.len();
    let mut removed_total = 0usize;
    let mut any_preserved = false;
    let mut all_ok = true;

    for (t_idx, (name, dir)) in selected.iter().enumerate() {
        let res = uninstall_from_target(dir, |step, total, msg| {
            let base = t_idx * 100 / total_targets;
            let span = 100 / total_targets;
            let pct = base + (step * span / total.max(1));
            set_status(pct, &format!("[{name}] {msg}"), false);
        });

        match res {
            Ok(report) => {
                removed_total += report.files_removed;
                if report.preserved_config {
                    any_preserved = true;
                }
            }
            Err(err) => {
                all_ok = false;
                set_status(0, &err, true);
                unsafe {
                    MessageBoxW(
                        hwnd,
                        to_wide(&err).as_ptr(),
                        to_wide("LeonidaFPV Installer - Uninstall Failed").as_ptr(),
                        MB_OK | MB_ICONWARNING,
                    );
                }
                break;
            }
        }
    }

    STATE.with(|cell| {
        if let Ok(mut st) = cell.try_borrow_mut() {
            if let Some(st) = st.as_mut() {
                st.is_busy = false;
                for t in &mut st.targets {
                    t.installed = is_mod_installed(&t.mods_dir);
                }
                if all_ok {
                    st.progress_pct = 100;
                    let suffix = if any_preserved {
                        "; settings preserved"
                    } else {
                        ""
                    };
                    st.status_text = format!("Uninstalled ({removed_total} file(s) removed{suffix}).");
                }
            }
        }
    });
    unsafe { InvalidateRect(hwnd, null(), 0) };
}

fn browse_custom_folder(hwnd: HWND) {
    let title = to_wide("Select your Larp or Vodka 'mods' folder (or runner folder)");
    let mut display_buf = [0u16; 260];
    let bi = BROWSEINFOW {
        hwndOwner: hwnd,
        pidlRoot: null_mut(),
        pszDisplayName: display_buf.as_mut_ptr(),
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        lpfn: None,
        lParam: 0,
        iImage: 0,
    };

    unsafe {
        let pidl = SHBrowseForFolderW(&bi);
        if !pidl.is_null() {
            let mut path_buf = [0u16; 520];
            if SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0 {
                let len = path_buf.iter().position(|&c| c == 0).unwrap_or(path_buf.len());
                let raw = OsString::from_wide(&path_buf[..len]);
                let mut picked = PathBuf::from(raw);
                let is_mods_folder = picked
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("mods"));
                if !is_mods_folder {
                    picked = picked.join("mods");
                }
                STATE.with(|cell| {
                    if let Ok(mut st) = cell.try_borrow_mut() {
                        if let Some(st) = st.as_mut() {
                            st.custom_path = Some(picked);
                            st.custom_selected = true;
                            let count = collect_selected_targets(st).len();
                            st.status_text = format!("Ready - {count} target(s) selected.");
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
            }
            CoTaskMemFree(pidl as *const _);
        }
    }
}

fn open_first_selected_folder() {
    let target = STATE.with(|cell| {
        let Ok(st) = cell.try_borrow() else {
            return None;
        };
        let st = st.as_ref()?;
        collect_selected_targets(st)
            .into_iter()
            .next()
            .map(|(_, p)| p)
            .or_else(|| st.targets.first().map(|t| t.mods_dir.clone()))
    });
    if let Some(dir) = target {
        let open_dir = if dir.exists() {
            dir
        } else {
            dir.parent().map(PathBuf::from).unwrap_or(dir)
        };
        let wide_verb = to_wide("open");
        let wide_path: Vec<u16> = open_dir
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            ShellExecuteW(
                null_mut(),
                wide_verb.as_ptr(),
                wide_path.as_ptr(),
                null(),
                null(),
                SW_SHOW,
            );
        }
    }
}

fn open_url(url_str: &str) {
    let verb = to_wide("open");
    let url = to_wide(url_str);
    unsafe {
        ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOW);
    }
}

const SOURCE_URL: &str = "https://github.com/0x-denzel/LeonidaFPV";
const NOTICE_URL: &str = "https://github.com/0x-denzel/LeonidaFPV/blob/main/NOTICE.md";

/// Opens the installed licences folder of the first selected target, or NOTICE.md online
/// when the mod isn't installed yet.
fn open_licenses() {
    let dir = STATE.with(|cell| {
        let Ok(st) = cell.try_borrow() else {
            return None;
        };
        let st = st.as_ref()?;
        collect_selected_targets(st)
            .into_iter()
            .map(|(_, p)| p)
            .chain(st.targets.iter().map(|t| t.mods_dir.clone()))
            .map(|p| p.join("LeonidaFPV").join("licenses"))
            .find(|p| p.is_dir())
    });
    match dir {
        Some(dir) => {
            let verb = to_wide("open");
            let path: Vec<u16> = dir.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
            unsafe {
                ShellExecuteW(null_mut(), verb.as_ptr(), path.as_ptr(), null(), null(), SW_SHOW);
            }
        }
        None => open_url(NOTICE_URL),
    }
}

fn open_instagram() {
    open_url("https://www.instagram.com/derafpv/");
}

fn open_tiktok() {
    open_url("https://www.tiktok.com/@derafpv");
}

fn open_youtube() {
    open_url("https://www.youtube.com/@derafpv");
}

fn run_check_updates() {
    let hwnd = STATE.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|b| b.as_ref().map(|st| st.hwnd))
    });
    let Some(hwnd) = hwnd else {
        return;
    };

    set_status(35, "Checking GitHub for LeonidaFPV updates...", false);
    match check_for_updates() {
        Ok(UpdateCheck::Available { latest, url }) => {
            set_status(100, &format!("Update available: {latest} (current: v{VERSION})."), false);
            let msg = format!(
                "A newer version of LeonidaFPV is available!\n\n  Installed/Bundled: v{VERSION}\n  Latest release: {latest}\n\nOpen the GitHub release page to download it?"
            );
            let res = unsafe {
                MessageBoxW(
                    hwnd,
                    to_wide(&msg).as_ptr(),
                    to_wide("LeonidaFPV - Update Available").as_ptr(),
                    MB_YESNO | MB_ICONINFORMATION,
                )
            };
            if res == IDYES {
                open_url(&url);
            }
        }
        Ok(UpdateCheck::UpToDate(tag)) => {
            set_status(100, &format!("You are up to date ({tag})."), false);
        }
        Ok(UpdateCheck::NoReleasesYet) => {
            set_status(0, &format!("No published releases yet on GitHub (current: v{VERSION})."), false);
        }
        Err(err) => {
            set_status(0, &format!("Update check failed: {err}"), true);
        }
    }
}

// GDI Drawing Helpers
unsafe fn fill_solid(hdc: HDC, r: &RECT, col: COLORREF) {
    let br = CreateSolidBrush(col);
    FillRect(hdc, r, br);
    DeleteObject(br);
}

unsafe fn draw_v_gradient(hdc: HDC, r: &RECT, top: (u8, u8, u8), bot: (u8, u8, u8)) {
    let h = (r.bottom - r.top).max(1);
    let step = 4;
    let mut y = r.top;
    while y < r.bottom {
        let band = RECT {
            left: r.left,
            top: y,
            right: r.right,
            bottom: (y + step).min(r.bottom),
        };
        fill_solid(hdc, &band, lerp_rgb(top, bot, y - r.top, h));
        y += step;
    }
}

unsafe fn draw_h_gradient(hdc: HDC, r: &RECT, left_c: (u8, u8, u8), right_c: (u8, u8, u8)) {
    let w = (r.right - r.left).max(1);
    let step = 3;
    let mut x = r.left;
    while x < r.right {
        let band = RECT {
            left: x,
            top: r.top,
            right: (x + step).min(r.right),
            bottom: r.bottom,
        };
        fill_solid(hdc, &band, lerp_rgb(left_c, right_c, x - r.left, w));
        x += step;
    }
}

unsafe fn draw_round_rect(hdc: HDC, r: &RECT, fill: COLORREF, border: COLORREF, radius: i32) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID as i32, 1, border);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(br);
    DeleteObject(pen);
}

unsafe fn draw_text(
    hdc: HDC,
    text: &str,
    r: &RECT,
    color: COLORREF,
    font: HFONT,
    flags: u32,
) {
    let old_f = SelectObject(hdc, font);
    SetTextColor(hdc, color);
    let mut rect = *r;
    let wide = to_wide(text);
    DrawTextW(hdc, wide.as_ptr(), -1, &mut rect, flags);
    SelectObject(hdc, old_f);
}

unsafe fn draw_dot(hdc: HDC, cx: i32, cy: i32, radius: i32, col: COLORREF) {
    let br = CreateSolidBrush(col);
    let pen = CreatePen(PS_SOLID as i32, 1, col);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    Ellipse(hdc, cx - radius, cy - radius, cx + radius, cy + radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(br);
    DeleteObject(pen);
}

unsafe fn draw_toggle(hdc: HDC, right: i32, cy: i32, on: bool) {
    let track = RECT {
        left: right - 44,
        top: cy - 12,
        right,
        bottom: cy + 12,
    };
    let track_col = if on { COL_TEAL } else { rgb(0x3B, 0x33, 0x42) };
    draw_round_rect(hdc, &track, track_col, track_col, 24);
    let knob_x = if on { track.right - 12 } else { track.left + 12 };
    draw_dot(hdc, knob_x, cy, 8, COL_TEXT);
}

unsafe fn blend_pixel(hdc: HDC, x: i32, y: i32, fg: (u8, u8, u8), bg: (u8, u8, u8), alpha: f32) {
    if alpha <= 0.02 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let r = (bg.0 as f32 * (1.0 - a) + fg.0 as f32 * a).round() as u8;
    let g = (bg.1 as f32 * (1.0 - a) + fg.1 as f32 * a).round() as u8;
    let b = (bg.2 as f32 * (1.0 - a) + fg.2 as f32 * a).round() as u8;
    SetPixelV(hdc, x, y, rgb(r, g, b));
}

unsafe fn draw_aa_shape<F>(hdc: HDC, cx: i32, cy: i32, half: i32, fg: (u8, u8, u8), bg: (u8, u8, u8), sdf: F)
where
    F: Fn(f32, f32) -> f32,
{
    for py in (cy - half)..=(cy + half) {
        for px in (cx - half)..=(cx + half) {
            let mut hits = 0.0f32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = (px - cx) as f32 + (sx as f32 + 0.5) / 4.0 - 0.5;
                    let fy = (py - cy) as f32 + (sy as f32 + 0.5) / 4.0 - 0.5;
                    if sdf(fx, fy) <= 0.0 {
                        hits += 1.0;
                    }
                }
            }
            blend_pixel(hdc, px, py, fg, bg, hits / 16.0);
        }
    }
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}

unsafe fn draw_update_icon(hdc: HDC, cx: i32, cy: i32, bg: (u8, u8, u8)) {
    draw_aa_shape(hdc, cx, cy, 9, (0x38, 0xD9, 0xF5), bg, |x, y| {
        let r = (x * x + y * y).sqrt();
        let ang = y.atan2(x);
        let in_gap = ang > -0.55 && ang < 0.28;
        let ring = if in_gap { 10.0 } else { (r - 5.6).abs() - 1.15 };
        let tip_x = 4.6f32;
        let tip_y = -3.4f32;
        let a1 = sd_segment(x, y, tip_x, tip_y, tip_x - 3.6, tip_y - 0.6) - 0.95;
        let a2 = sd_segment(x, y, tip_x, tip_y, tip_x - 0.8, tip_y - 3.5) - 0.95;
        ring.min(a1).min(a2)
    });
}

unsafe fn draw_alpha_icon_16(hdc: HDC, left: i32, top: i32, alpha_map: &[u8], fg: (u8, u8, u8), bg: (u8, u8, u8)) {
    for y in 0..16 {
        for x in 0..16 {
            let a = alpha_map[y * 16 + x] as f32 / 255.0;
            blend_pixel(hdc, left + x as i32, top + y as i32, fg, bg, a);
        }
    }
}

unsafe fn paint_window(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = mem::zeroed();
    let hdc_screen = BeginPaint(hwnd, &mut ps);

    let mut client: RECT = mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let w = (client.right - client.left).max(1);
    let h = (client.bottom - client.top).max(1);

    let hdc = CreateCompatibleDC(hdc_screen);
    let bmp: HBITMAP = CreateCompatibleBitmap(hdc_screen, w, h);
    let old_bmp = SelectObject(hdc, bmp);
    SetBkMode(hdc, TRANSPARENT as i32);

    draw_v_gradient(hdc, &client, COL_BG_TOP, COL_BG_BOT);

    STATE.with(|cell| {
        let Ok(st_ref) = cell.try_borrow() else {
            return;
        };
        let Some(st) = st_ref.as_ref() else {
            return;
        };
        let lay = Layout::from_client(w, h);

        // 1. Brand header: measured LEONIDAFPV + pink/orange V0.1.0 pill + LOCALAPPDATA INSTALLER
        let wm_w = measure_text_w(hdc, st.f_wordmark, "LEONIDAFPV");
        let wm_r = RECT {
            left: lay.pad,
            top: 20,
            right: lay.pad + wm_w + 8,
            bottom: 66,
        };
        draw_text(
            hdc,
            "LEONIDAFPV",
            &wm_r,
            COL_TEXT,
            st.f_wordmark,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let pill_x = wm_r.right + 12;
        let ver_str = format!("V{VERSION}");
        let pill_w = measure_text_w(hdc, st.f_small, &ver_str).max(48) + 18;
        let pill_r = RECT {
            left: pill_x,
            top: 24,
            right: pill_x + pill_w,
            bottom: 44,
        };
        draw_h_gradient(hdc, &pill_r, (0xFF, 0x3D, 0x8B), (0xFF, 0x8A, 0x3D));
        draw_text(
            hdc,
            &ver_str,
            &pill_r,
            COL_TEXT,
            st.f_small,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        let sub_r = RECT {
            left: pill_x,
            top: 46,
            right: lay.check_updates().left - 12,
            bottom: 64,
        };
        draw_text(
            hdc,
            "LOCALAPPDATA INSTALLER",
            &sub_r,
            COL_MUTED,
            st.f_small,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // Top-right Check for Updates button (with smooth anti-aliased refresh icon)
        let cu_r = lay.check_updates();
        let cu_hover = st.hover == Some(HitId::CheckUpdates);
        draw_round_rect(
            hdc,
            &cu_r,
            if cu_hover { COL_ROW_HOVER } else { COL_GLASS },
            if cu_hover { COL_CYAN } else { COL_LINE },
            8,
        );
        let cu_bg = if cu_hover { (0x28, 0x21, 0x2C) } else { (0x1C, 0x16, 0x1E) };
        draw_update_icon(hdc, cu_r.left + 20, (cu_r.top + cu_r.bottom) / 2, cu_bg);
        let cu_txt_r = RECT {
            left: cu_r.left + 30,
            top: cu_r.top,
            right: cu_r.right - 8,
            bottom: cu_r.bottom,
        };
        draw_text(
            hdc,
            "CHECK UPDATES",
            &cu_txt_r,
            COL_TEXT,
            st.f_val,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // Top-right Open Folder button
        let of_r = lay.open_folder();
        let of_hover = st.hover == Some(HitId::OpenFolder);
        draw_round_rect(
            hdc,
            &of_r,
            if of_hover { COL_ROW_HOVER } else { COL_GLASS },
            if of_hover { COL_MUTED } else { COL_LINE },
            8,
        );
        draw_text(
            hdc,
            "OPEN FOLDER",
            &of_r,
            COL_TEXT,
            st.f_val,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // 2. Tabs strip
        let tabs_bg = RECT {
            left: lay.pad,
            top: 82,
            right: lay.pad + 308,
            bottom: lay.panel_top + 6,
        };
        draw_round_rect(hdc, &tabs_bg, COL_TAB_BG, COL_LINE, 12);

        let t1 = lay.tab_install();
        let t2 = lay.tab_contents();
        let draw_tab = |r: &RECT, label: &str, active: bool, hovered: bool| {
            if active {
                let wash = RECT {
                    left: r.left + 2,
                    top: r.top + 4,
                    right: r.right - 2,
                    bottom: r.bottom - 4,
                };
                draw_v_gradient(hdc, &wash, (0x24, 0x18, 0x26), (0x54, 0x1E, 0x3D));
                let bar = RECT {
                    left: r.left + 2,
                    top: r.bottom - 4,
                    right: r.right - 2,
                    bottom: r.bottom,
                };
                draw_h_gradient(hdc, &bar, (0xFF, 0x3D, 0x8B), (0xFF, 0x8A, 0x3D));
            }
            let col = if active || hovered {
                COL_TEXT
            } else {
                COL_MUTED
            };
            draw_text(
                hdc,
                label,
                r,
                col,
                st.f_tab,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        };
        draw_tab(
            &t1,
            "INSTALL",
            st.tab == Tab::Install,
            st.hover == Some(HitId::TabInstall),
        );
        draw_tab(
            &t2,
            "CONTENTS",
            st.tab == Tab::Contents,
            st.hover == Some(HitId::TabContents),
        );

        // 3. Main Frosted Glass Panel
        let panel_r = RECT {
            left: lay.pad,
            top: lay.panel_top,
            right: lay.w - lay.pad,
            bottom: lay.panel_bot,
        };
        draw_round_rect(hdc, &panel_r, COL_GLASS, COL_LINE, 12);

        let div_pen = CreatePen(PS_SOLID as i32, 1, COL_LINE);
        let old_p = SelectObject(hdc, div_pen);
        MoveToEx(hdc, lay.div_x, lay.panel_top + 22, null_mut());
        LineTo(hdc, lay.div_x, lay.panel_bot - 22);
        SelectObject(hdc, old_p);
        DeleteObject(div_pen);

        // 4. Left Column
        if st.tab == Tab::Install {
            let lh_r = RECT {
                left: lay.left_x,
                top: lay.panel_top + 16,
                right: lay.left_r,
                bottom: lay.panel_top + 42,
            };
            draw_text(
                hdc,
                "TARGET RUNNERS (%LOCALAPPDATA%)",
                &lh_r,
                COL_MUTED,
                st.f_val,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );

            let visible = st.targets.len().min(MAX_VISIBLE_ROWS);
            for (i, t) in st.targets.iter().take(visible).enumerate() {
                let r = lay.row(i);
                let hovered = st.hover == Some(HitId::Row(i));
                let bg = if hovered { COL_ROW_HOVER } else { COL_ROW };
                let border = if t.selected { COL_PINK } else { COL_LINE };
                draw_round_rect(hdc, &r, bg, border, 9);

                if t.selected {
                    let bar = RECT {
                        left: r.left + 1,
                        top: r.top + 6,
                        right: r.left + 5,
                        bottom: r.bottom - 6,
                    };
                    draw_v_gradient(hdc, &bar, (0xFF, 0x3D, 0x8B), (0xFF, 0x8A, 0x3D));
                }

                let (st_txt, st_col) = if t.installed {
                    ("INSTALLED", COL_GREEN)
                } else if t.runner_exists {
                    ("DETECTED", COL_CYAN)
                } else {
                    ("NEW", COL_MUTED)
                };
                let badge_w = measure_text_w(hdc, st.f_small, st_txt);
                let toggle_left = r.right - 58;
                let badge_left = toggle_left - badge_w - 14;

                let name_r = RECT {
                    left: r.left + 16,
                    top: r.top + 5,
                    right: badge_left - 8,
                    bottom: r.top + 28,
                };
                draw_text(
                    hdc,
                    &t.name.to_ascii_uppercase(),
                    &name_r,
                    COL_TEXT,
                    st.f_row,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );

                let path_r = RECT {
                    left: r.left + 16,
                    top: r.top + 26,
                    right: badge_left - 8,
                    bottom: r.bottom - 5,
                };
                draw_text(
                    hdc,
                    &t.mods_dir.to_string_lossy(),
                    &path_r,
                    COL_MUTED,
                    st.f_small,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );

                let badge_r = RECT {
                    left: badge_left,
                    top: r.top,
                    right: toggle_left - 8,
                    bottom: r.bottom,
                };
                draw_text(
                    hdc,
                    st_txt,
                    &badge_r,
                    st_col,
                    st.f_small,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
                );

                draw_toggle(hdc, r.right - 14, (r.top + r.bottom) / 2, t.selected);
            }

            // Custom folder row + Browse button
            let cr = lay.custom_row(visible);
            let c_checked = st.custom_selected && st.custom_path.is_some();
            let c_hover = st.hover == Some(HitId::CustomRow);
            draw_round_rect(
                hdc,
                &cr,
                if c_hover { COL_ROW_HOVER } else { COL_ROW },
                if c_checked { COL_PINK } else { COL_LINE },
                9,
            );
            if c_checked {
                let bar = RECT {
                    left: cr.left + 1,
                    top: cr.top + 6,
                    right: cr.left + 5,
                    bottom: cr.bottom - 6,
                };
                draw_v_gradient(hdc, &bar, (0xFF, 0x3D, 0x8B), (0xFF, 0x8A, 0x3D));
            }
            let cn_r = RECT {
                left: cr.left + 16,
                top: cr.top + 5,
                right: cr.right - 64,
                bottom: cr.top + 28,
            };
            draw_text(
                hdc,
                "CUSTOM MODS FOLDER",
                &cn_r,
                COL_TEXT,
                st.f_row,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            let cp_str = st
                .custom_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Pick another Larp or Vodka folder...".to_string());
            let cp_r = RECT {
                left: cr.left + 16,
                top: cr.top + 26,
                right: cr.right - 64,
                bottom: cr.bottom - 5,
            };
            draw_text(
                hdc,
                &cp_str,
                &cp_r,
                COL_MUTED,
                st.f_small,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            draw_toggle(hdc, cr.right - 14, (cr.top + cr.bottom) / 2, c_checked);

            let br_r = lay.browse_btn(visible);
            let br_hover = st.hover == Some(HitId::BrowseBtn);
            draw_round_rect(
                hdc,
                &br_r,
                if br_hover { COL_ROW_HOVER } else { COL_ROW },
                if br_hover { COL_MUTED } else { COL_LINE },
                8,
            );
            draw_text(
                hdc,
                "BROWSE...",
                &br_r,
                COL_TEXT,
                st.f_val,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        } else {
            // CONTENTS tab: explanation card + 6 embedded files
            let ch_r = RECT {
                left: lay.left_x,
                top: lay.panel_top + 14,
                right: lay.left_r,
                bottom: lay.panel_top + 38,
            };
            draw_text(
                hdc,
                "WHAT THIS INSTALLER DOES",
                &ch_r,
                COL_MUTED,
                st.f_val,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );

            let desc_r = RECT {
                left: lay.left_x,
                top: lay.panel_top + 42,
                right: lay.left_r,
                bottom: lay.panel_top + 114,
            };
            draw_round_rect(hdc, &desc_r, COL_ROW, COL_LINE, 9);
            let desc_txt_r = RECT {
                left: desc_r.left + 14,
                top: desc_r.top + 12,
                right: desc_r.right - 14,
                bottom: desc_r.bottom - 10,
            };
            draw_text(
                hdc,
                "Installs LeonidaFPV into your LocalAppData mods folder without touching your game saves or existing calibration settings.",
                &desc_txt_r,
                COL_TEXT,
                st.f_body,
                DT_LEFT | DT_WORDBREAK,
            );

            let files_hdr = RECT {
                left: lay.left_x,
                top: lay.panel_top + 126,
                right: lay.left_r,
                bottom: lay.panel_top + 148,
            };
            draw_text(
                hdc,
                "EMBEDDED MOD FILES (6)",
                &files_hdr,
                COL_MUTED,
                st.f_small,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );

            let list_top = lay.panel_top + 152;
            let avail_list_h = (lay.panel_bot - 16 - list_top).max(160);
            let row_step = (avail_list_h / 6).clamp(26, 36);
            for (i, pf) in PAYLOAD_FILES.iter().enumerate() {
                let top = list_top + (i as i32) * row_step;
                let r = RECT {
                    left: lay.left_x,
                    top,
                    right: lay.left_r,
                    bottom: top + row_step - 5,
                };
                draw_round_rect(hdc, &r, COL_ROW, COL_LINE, 7);
                let tx = RECT {
                    left: r.left + 12,
                    top: r.top,
                    right: r.right - 12,
                    bottom: r.bottom,
                };
                draw_text(
                    hdc,
                    pf.rel_path,
                    &tx,
                    COL_TEXT,
                    st.f_small,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
        }

        // 5. Right Column
        let rh_r = RECT {
            left: lay.right_x,
            top: lay.panel_top + 14,
            right: lay.right_r,
            bottom: lay.panel_top + 44,
        };
        draw_text(
            hdc,
            "LOCALAPPDATA SETUP",
            &rh_r,
            COL_TEXT,
            st.f_head,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let selected_count = collect_selected_targets(st).len();
        let any_installed = collect_selected_targets(st)
            .iter()
            .any(|(_, p)| is_mod_installed(p));
        let running_procs = detect_running_processes();

        let sum_rows: [(&str, String, Option<COLORREF>); 3] = [
            ("SELECTED TARGETS", format!("{selected_count} FOLDER(S)"), None),
            ("USER SETTINGS", "PRESERVED".to_string(), Some(COL_GREEN)),
            (
                "GAME / RUNNER",
                if running_procs.is_empty() {
                    "CLOSED".to_string()
                } else {
                    "RUNNING".to_string()
                },
                Some(if running_procs.is_empty() { COL_GREEN } else { COL_RED }),
            ),
        ];

        for (i, (lbl, val, dot_col)) in sum_rows.iter().enumerate() {
            let y = lay.panel_top + 56 + (i as i32) * 36;
            let val_w = measure_text_w(hdc, st.f_val, val);
            let lr = RECT {
                left: lay.right_x,
                top: y,
                right: lay.right_r - val_w - 28,
                bottom: y + 26,
            };
            draw_text(
                hdc,
                lbl,
                &lr,
                COL_MUTED,
                st.f_val,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            let vr = RECT {
                left: lay.right_r - val_w - 8,
                top: y,
                right: lay.right_r,
                bottom: y + 26,
            };
            draw_text(
                hdc,
                val,
                &vr,
                COL_TEXT,
                st.f_val,
                DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
            );
            if let Some(dc) = dot_col {
                let dot_x = lay.right_r - val_w - 12;
                draw_dot(hdc, dot_x, y + 13, 4, *dc);
            }
            let line_pen = CreatePen(PS_SOLID as i32, 1, COL_LINE);
            let op = SelectObject(hdc, line_pen);
            MoveToEx(hdc, lay.right_x, y + 30, null_mut());
            LineTo(hdc, lay.right_r, y + 30);
            SelectObject(hdc, op);
            DeleteObject(line_pen);
        }

        // 3 Left-bordered .stat blocks
        let stat_y = lay.panel_top + 178;
        let stat_w = (lay.right_r - lay.right_x) / 3;
        let state_label = if st.has_error {
            "ERROR"
        } else if st.is_busy {
            "INSTALLING"
        } else if st.install_done {
            "COMPLETE"
        } else if any_installed {
            "INSTALLED"
        } else {
            "READY"
        };
        let stats: [(&str, &str, COLORREF); 3] = [
            ("VERSION", VERSION, COL_ORANGE),
            ("PAYLOAD", "10 FILES", COL_PINK),
            ("STATUS", state_label, COL_TEAL),
        ];
        for (i, (lbl, val, accent)) in stats.iter().enumerate() {
            let sx = lay.right_x + (i as i32) * stat_w;
            let bar = RECT {
                left: sx,
                top: stat_y,
                right: sx + 3,
                bottom: stat_y + 44,
            };
            fill_solid(hdc, &bar, *accent);
            let sl = RECT {
                left: sx + 10,
                top: stat_y - 2,
                right: sx + stat_w - 4,
                bottom: stat_y + 18,
            };
            draw_text(
                hdc,
                lbl,
                &sl,
                COL_MUTED,
                st.f_small,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            let sv = RECT {
                left: sx + 10,
                top: stat_y + 18,
                right: sx + stat_w - 4,
                bottom: stat_y + 46,
            };
            draw_text(
                hdc,
                val,
                &sv,
                COL_TEXT,
                st.f_row,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        // Progress bar
        let prog_y = lay.panel_bot - 146;
        let track_r = RECT {
            left: lay.right_x,
            top: prog_y,
            right: lay.right_r,
            bottom: prog_y + 10,
        };
        draw_round_rect(hdc, &track_r, COL_ROW, COL_LINE, 10);
        if st.progress_pct > 0 {
            let fill_w = ((track_r.right - track_r.left) * (st.progress_pct as i32)) / 100;
            let fill_r = RECT {
                left: track_r.left + 1,
                top: track_r.top + 1,
                right: (track_r.left + fill_w.max(10)).min(track_r.right - 1),
                bottom: track_r.bottom - 1,
            };
            draw_h_gradient(hdc, &fill_r, (0x38, 0xD9, 0xF5), (0xFF, 0x3D, 0x8B));
        }

        let st_r = RECT {
            left: lay.right_x,
            top: prog_y + 14,
            right: lay.right_r,
            bottom: prog_y + 34,
        };
        draw_text(
            hdc,
            &st.status_text,
            &st_r,
            if st.has_error { COL_RED } else { COL_MUTED },
            st.f_small,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // Action buttons
        let un_r = lay.uninstall_btn();
        let un_en = can_uninstall(st);
        let un_hov = un_en && st.hover == Some(HitId::UninstallBtn);
        draw_round_rect(
            hdc,
            &un_r,
            if un_hov {
                COL_BTN_DANGER_HOVER
            } else if un_en {
                COL_BTN_DANGER
            } else {
                COL_ROW
            },
            if un_en { COL_PINK } else { COL_LINE },
            8,
        );
        draw_text(
            hdc,
            "UNINSTALL",
            &un_r,
            if un_en { COL_PINK } else { COL_MUTED },
            st.f_val,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        let cl_r = lay.close_btn();
        let cl_hov = st.hover == Some(HitId::CloseBtn);
        draw_round_rect(
            hdc,
            &cl_r,
            if cl_hov { COL_ROW_HOVER } else { COL_ROW },
            if cl_hov { COL_MUTED } else { COL_LINE },
            8,
        );
        draw_text(
            hdc,
            if st.install_done { "DONE" } else { "CLOSE" },
            &cl_r,
            COL_TEXT,
            st.f_val,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        let in_r = lay.install_btn();
        let in_en = can_install(st);
        let in_hov = in_en && st.hover == Some(HitId::InstallBtn);
        if in_en {
            let left_c = if in_hov { (0xFF, 0x55, 0x9B) } else { (0xFF, 0x3D, 0x8B) };
            let right_c = if in_hov { (0xFF, 0x9C, 0x55) } else { (0xFF, 0x8A, 0x3D) };
            draw_h_gradient(hdc, &in_r, left_c, right_c);
        } else {
            draw_round_rect(hdc, &in_r, COL_ROW, COL_LINE, 8);
        }
        draw_text(
            hdc,
            if any_installed {
                "UPDATE MOD"
            } else {
                "INSTALL MOD"
            },
            &in_r,
            if in_en { COL_TEXT } else { COL_MUTED },
            st.f_head,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // 6. Footer: DeraFPV white Instagram, TikTok, YouTube icons + @DERAFPV link
        let foot_bg = COL_BG_BOT;
        let ig_r = lay.social_ig();
        let tt_r = lay.social_tiktok();
        let yt_r = lay.social_yt();

        let ig_fg = if st.hover == Some(HitId::IgIcon) { (0xFF, 0xFF, 0xFF) } else { (0xCC, 0xC6, 0xD2) };
        let tt_fg = if st.hover == Some(HitId::TikTokIcon) { (0xFF, 0xFF, 0xFF) } else { (0xCC, 0xC6, 0xD2) };
        let yt_fg = if st.hover == Some(HitId::YtIcon) { (0xFF, 0xFF, 0xFF) } else { (0xCC, 0xC6, 0xD2) };

        draw_alpha_icon_16(hdc, ig_r.left, ig_r.top, ICON_IG_ALPHA, ig_fg, foot_bg);
        draw_alpha_icon_16(hdc, tt_r.left, tt_r.top, ICON_TIKTOK_ALPHA, tt_fg, foot_bg);
        draw_alpha_icon_16(hdc, yt_r.left, yt_r.top, ICON_YT_ALPHA, yt_fg, foot_bg);

        let handle_w = measure_text_w(hdc, st.f_val, "@DERAFPV") + 6;
        let handle_r = lay.social_handle(handle_w);
        let h_hov = st.hover == Some(HitId::SocialHandle);
        draw_text(
            hdc,
            "@DERAFPV",
            &handle_r,
            if h_hov { COL_CYAN } else { COL_TEXT },
            st.f_val,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let src_r = lay.footer_source();
        let lic_r = lay.footer_licenses();
        draw_text(
            hdc,
            "SOURCE CODE",
            &src_r,
            if st.hover == Some(HitId::SourceLink) { COL_CYAN } else { COL_TEXT },
            st.f_val,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text(
            hdc,
            "LICENSES",
            &lic_r,
            if st.hover == Some(HitId::LicensesLink) { COL_CYAN } else { COL_TEXT },
            st.f_val,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );

        let foot_cy = (lay.panel_bot + lay.h) / 2;
        let foot_right = RECT {
            left: handle_r.right + 16,
            top: foot_cy - 12,
            right: lic_r.left - 18,
            bottom: foot_cy + 12,
        };
        draw_text(
            hdc,
            "CREDITS: DERAFPV  •  LIBFPV  •  Z-ROX  •  GPL-3.0",
            &foot_right,
            COL_MUTED,
            st.f_val,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    });

    BitBlt(hdc_screen, 0, 0, w, h, hdc, 0, 0, SRCCOPY);
    SelectObject(hdc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(hdc);
    EndPaint(hwnd, &ps);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let dark: i32 = 1;
            let _ = DwmSetWindowAttribute(hwnd, 20, &dark as *const _ as *const _, 4);

            let mut font_handles = Vec::new();
            for bytes in [FONT_SC_BOLD, FONT_SC_SEMI, FONT_SAIRA_REG, FONT_SAIRA_SEMI] {
                if let Some(h) = register_embedded_font(bytes) {
                    font_handles.push(h);
                }
            }

            let targets = detect_runners();
            let selected_count = targets.iter().filter(|t| t.selected).count();
            let mut client: RECT = mem::zeroed();
            GetClientRect(hwnd, &mut client);

            let st = AppState {
                hwnd,
                client_w: (client.right - client.left).max(DEFAULT_W),
                client_h: (client.bottom - client.top).max(DEFAULT_H),
                tab: Tab::Install,
                targets,
                custom_path: None,
                custom_selected: false,
                hover: None,
                pressed: None,
                handle_rect: Layout::from_client(DEFAULT_W, DEFAULT_H).social_handle(72),
                progress_pct: 0,
                status_text: format!("Ready - {selected_count} target(s) selected."),
                is_busy: false,
                install_done: false,
                has_error: false,
                font_handles,
                // Exact Win32 Name ID 1 family names from the TTF files:
                f_wordmark: create_font(-42, FW_BOLD as i32, false, "Saira Condensed Condensed"),
                f_tab: create_font(-23, FW_BOLD as i32, false, "Saira Condensed Condensed"),
                f_head: create_font(-23, FW_BOLD as i32, false, "Saira Condensed Condensed"),
                f_row: create_font(-21, FW_NORMAL as i32, false, "Saira Condensed SemiBold"),
                f_val: create_font(-17, FW_NORMAL as i32, false, "Saira Condensed SemiBold"),
                f_body: create_font(-14, FW_NORMAL as i32, false, "Saira"),
                f_small: create_font(-13, FW_NORMAL as i32, false, "Saira SemiBold"),
                f_link_under: create_font(-13, FW_NORMAL as i32, true, "Saira SemiBold"),
            };
            STATE.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    *b = Some(st);
                }
            });
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = MIN_W;
            mmi.ptMinTrackSize.y = MIN_H;
            0
        }
        WM_SIZE => {
            let nw = (lparam & 0xFFFF) as i16 as i32;
            let nh = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if nw > 0 && nh > 0 {
                STATE.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(st) = b.as_mut() {
                            st.client_w = nw;
                            st.client_h = nh;
                            let lay = Layout::from_client(nw, nh);
                            st.handle_rect = lay.social_handle(72);
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            let on_link = STATE.with(|cell| {
                cell.try_borrow()
                    .ok()
                    .and_then(|b| b.as_ref().map(|st| st.hover.is_some()))
                    .unwrap_or(false)
            });
            if (lparam & 0xFFFF) as u32 == 1 && on_link {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let changed = STATE.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(st) = b.as_mut() {
                        let hit = hit_test(st, x, y);
                        if st.hover != hit {
                            st.hover = hit;
                            return true;
                        }
                    }
                }
                false
            });
            if changed {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            STATE.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(st) = b.as_mut() {
                        st.pressed = hit_test(st, x, y);
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let action = STATE.with(|cell| {
                let Ok(mut b) = cell.try_borrow_mut() else {
                    return None;
                };
                let st = b.as_mut()?;
                let hit = hit_test(st, x, y);
                let pressed = st.pressed.take();
                if st.is_busy || hit.is_none() || hit != pressed {
                    return None;
                }
                match hit? {
                    HitId::TabInstall => {
                        st.tab = Tab::Install;
                        InvalidateRect(hwnd, null(), 0);
                        None
                    }
                    HitId::TabContents => {
                        st.tab = Tab::Contents;
                        InvalidateRect(hwnd, null(), 0);
                        None
                    }
                    HitId::Row(i) => {
                        if let Some(t) = st.targets.get_mut(i) {
                            t.selected = !t.selected;
                            st.install_done = false;
                            let c = collect_selected_targets(st).len();
                            st.status_text = format!("Ready - {c} target(s) selected.");
                            InvalidateRect(hwnd, null(), 0);
                        }
                        None
                    }
                    HitId::CustomRow => {
                        if st.custom_path.is_none() {
                            Some(HitId::BrowseBtn)
                        } else {
                            st.custom_selected = !st.custom_selected;
                            st.install_done = false;
                            let c = collect_selected_targets(st).len();
                            st.status_text = format!("Ready - {c} target(s) selected.");
                            InvalidateRect(hwnd, null(), 0);
                            None
                        }
                    }
                    other => Some(other),
                }
            });

            if let Some(act) = action {
                match act {
                    HitId::BrowseBtn => browse_custom_folder(hwnd),
                    HitId::CheckUpdates => run_check_updates(),
                    HitId::OpenFolder => open_first_selected_folder(),
                    HitId::InstallBtn => run_install(),
                    HitId::UninstallBtn => run_uninstall(),
                    HitId::IgIcon | HitId::SocialHandle => open_instagram(),
                    HitId::TikTokIcon => open_tiktok(),
                    HitId::YtIcon => open_youtube(),
                    HitId::LicensesLink => open_licenses(),
                    HitId::SourceLink => open_url(SOURCE_URL),
                    HitId::CloseBtn => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_PAINT => {
            paint_window(hwnd);
            0
        }
        WM_DESTROY => {
            STATE.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(st) = b.take() {
                        DeleteObject(st.f_wordmark);
                        DeleteObject(st.f_tab);
                        DeleteObject(st.f_head);
                        DeleteObject(st.f_row);
                        DeleteObject(st.f_val);
                        DeleteObject(st.f_body);
                        DeleteObject(st.f_small);
                        DeleteObject(st.f_link_under);
                        for h in st.font_handles {
                            RemoveFontMemResourceEx(h);
                        }
                    }
                }
            });
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let hinst = GetModuleHandleW(null());
        let class_name = to_wide("LeonidaFPVSetupWindow");
        let app_icon = LoadIconW(hinst, 1 as _);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: app_icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: CreateSolidBrush(rgb(0x14, 0x10, 0x16)),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let style = (WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_VISIBLE) as u32;
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: DEFAULT_W,
            bottom: DEFAULT_H,
        };
        AdjustWindowRectEx(&mut wr, style, 0, 0);
        let outer_w = wr.right - wr.left;
        let outer_h = wr.bottom - wr.top;

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let x = ((screen_w - outer_w) / 2).max(40);
        let y = ((screen_h - outer_h) / 2).max(40);

        let title = to_wide(&format!("LeonidaFPV v{VERSION} Installer"));
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            outer_w,
            outer_h,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            CoUninitialize();
            return;
        }
        if !app_icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, app_icon as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, app_icon as isize);
        }
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
}
