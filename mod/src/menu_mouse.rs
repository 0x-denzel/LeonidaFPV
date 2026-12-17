//! Non-blocking OS cursor polling for the F12 menu.
//! Mouse capture window ownership lives exclusively on `fpvhost/ui.c`'s dedicated Win32
//! thread (`cmd == 18`) so GTA VI's script thread never calls cross-thread `CreateWindowExW`
//! or `SetForegroundWindow` (which caused a 30 s watchdog deadlock).

use crate::bridge::Bridge;

#[derive(Clone, Copy)]
pub struct MouseSample {
    pub sx: f32,
    pub sy: f32,
    pub moved: bool,
    pub clicked: bool,
    pub rclicked: bool,
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod imp {
    use super::MouseSample;
    use crate::bridge::Bridge;
    use core::cell::UnsafeCell;
    use zrox_rt::win32::{focused_window, resolve_proc, Hwnd};

    const VK_LBUTTON: i32 = 0x01;
    const VK_RBUTTON: i32 = 0x02;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    struct User32QueryApi {
        get_client_rect: unsafe extern "system" fn(Hwnd, *mut Rect) -> i32,
        screen_to_client: unsafe extern "system" fn(Hwnd, *mut Point) -> i32,
        get_cursor_pos: unsafe extern "system" fn(*mut Point) -> i32,
    }

    struct State {
        api_state: u8, // 0 uninit, 1 ok, 2 failed
        api: Option<User32QueryApi>,
        active: bool,
        last_sx: f32,
        last_sy: f32,
        btn_was: bool,
        rbtn_was: bool,
    }

    struct Slot(UnsafeCell<State>);
    unsafe impl Sync for Slot {}

    static STATE: Slot = Slot(UnsafeCell::new(State {
        api_state: 0,
        api: None,
        active: false,
        last_sx: -1.0,
        last_sy: -1.0,
        btn_was: false,
        rbtn_was: false,
    }));

    fn state() -> &'static mut State {
        // SAFETY: home thread only.
        unsafe { &mut *STATE.0.get() }
    }

    unsafe fn resolve_api() -> Option<User32QueryApi> {
        Some(User32QueryApi {
            get_client_rect: core::mem::transmute(resolve_proc("user32.dll", "GetClientRect")?),
            screen_to_client: core::mem::transmute(resolve_proc("user32.dll", "ScreenToClient")?),
            get_cursor_pos: core::mem::transmute(resolve_proc("user32.dll", "GetCursorPos")?),
        })
    }

    fn get_api(s: &mut State) -> Option<&User32QueryApi> {
        if s.api_state == 0 {
            s.api = unsafe { resolve_api() };
            s.api_state = if s.api.is_some() { 1 } else { 2 };
        }
        s.api.as_ref()
    }

    pub fn set_open(open: bool, bridge: Option<&Bridge>) {
        let s = state();
        if open == s.active {
            return;
        }
        s.active = open;
        if open {
            s.last_sx = -1.0;
            s.last_sy = -1.0;
            s.btn_was = crate::poll_vk(VK_LBUTTON).0;
            s.rbtn_was = crate::poll_vk(VK_RBUTTON).0;
        } else {
            s.btn_was = false;
            s.rbtn_was = false;
        }
        if let Some(b) = bridge {
            b.send_host_cmd_args(18, if open { 1 } else { 0 }, 0, 0, 0, [0.0; 4]);
        }
    }

    pub fn poll(menu_open: bool, bridge: Option<&Bridge>) -> Option<MouseSample> {
        let s = state();
        if !menu_open {
            if s.active {
                set_open(false, bridge);
            }
            return None;
        }
        if !s.active {
            set_open(true, bridge);
        }
        let fg = focused_window()?;
        let last_sx = s.last_sx;
        let last_sy = s.last_sy;
        let btn_was = s.btn_was;
        let rbtn_was = s.rbtn_was;

        let (cw, ch, cur) = {
            let api = get_api(s)?;
            unsafe {
                let mut r = Rect::default();
                if (api.get_client_rect)(fg, &mut r) == 0 {
                    return None;
                }
                let w = r.right - r.left;
                let h = r.bottom - r.top;
                if w <= 10 || h <= 10 {
                    return None;
                }
                let mut cur = Point::default();
                if (api.get_cursor_pos)(&mut cur) == 0 {
                    return None;
                }
                (api.screen_to_client)(fg, &mut cur);
                (w as f32, h as f32, cur)
            }
        };

        // Exact inverse of MenuPanel.hx stage scaling.
        let ref_w = if (cw / ch.max(1.0)) < 1.55 { 1600.0 } else { 1920.0 };
        let scale = (cw / ref_w).min(ch / 1080.0);
        if scale <= 0.01 {
            return None;
        }
        let ox = (cw - 1920.0 * scale) * 0.5;
        let oy = (ch - 1080.0 * scale) * 0.5;
        let sx = (cur.x as f32 - ox) / scale;
        let sy = (cur.y as f32 - oy) / scale;

        let moved = (sx - last_sx).abs() > 2.5 || (sy - last_sy).abs() > 2.5;
        s.last_sx = sx;
        s.last_sy = sy;

        let (l_held, l_tap) = crate::poll_vk(VK_LBUTTON);
        let clicked = (l_held && !btn_was) || (!l_held && !btn_was && l_tap);
        s.btn_was = l_held;

        let (r_held, r_tap) = crate::poll_vk(VK_RBUTTON);
        let rclicked = (r_held && !rbtn_was) || (!r_held && !rbtn_was && r_tap);
        s.rbtn_was = r_held;

        Some(MouseSample {
            sx,
            sy,
            moved,
            clicked,
            rclicked,
        })
    }

    pub fn unload(bridge: Option<&Bridge>) {
        set_open(false, bridge);
    }
}

#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
mod imp {
    use super::MouseSample;
    use crate::bridge::Bridge;
    pub fn set_open(_open: bool, _bridge: Option<&Bridge>) {}
    pub fn poll(_menu_open: bool, _bridge: Option<&Bridge>) -> Option<MouseSample> {
        None
    }
    pub fn unload(_bridge: Option<&Bridge>) {}
}

pub use imp::{poll, set_open, unload};
