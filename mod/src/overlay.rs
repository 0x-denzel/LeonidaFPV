//! The overlay movie (movie/Osd.hx): the OSD (Betaflight's own, drawn with its font, or a
//! simple one), the props in view and the F8 menu. The game draws the movie every frame by
//! itself; this only sends it what changed, at most once per hook call.

use alloc::format;
use alloc::string::String;
use core::cell::UnsafeCell;
use core::fmt::Write;

use zrox::{Error, Game, Movie, MovieArg};

use crate::airframe::Airframe;
use crate::bridge::Props;
use crate::menu::View;

static MOVIE: &[u8] = include_bytes!("../movie/osd.gfx");

/// What should be on screen now.
pub struct Frame<'a> {
    /// The simple OSD: voltage, speed, altitude.
    pub simple: Option<(String, String, String)>,
    /// Betaflight's OSD: its sequence number, the cells (30 per row) and the rows shown.
    pub grid: Option<(i32, &'a [u8], usize)>,
    pub digital: bool,
    pub wide: bool,
    /// Props in view: where the drone's props, motors and arms are, and how fast each spins.
    pub props: Option<(Props, Airframe)>,
    /// The analog video look, with the link's noise 0..1.
    pub video: Option<f32>,
    /// The analog signal per line, from libfpv.
    pub signal: Option<Signal<'a>>,
    /// Live gimbal stick overlay [roll, pitch, throttle, yaw] in -1..1.
    pub sticks: Option<[f32; 4]>,
    pub crosshair: bool,
    /// Framing lines below the OSD: 0 none, 1 3x3, 2 diagonals, 3 both.
    pub guides: i32,
    pub nav: Option<String>,
    pub trick: Option<String>,
    pub osd_warn: Option<String>,
    pub menu: Option<View>,
}

/// One analog field (bridge::Bridge::signal).
pub struct Signal<'a> {
    pub seq: i32,
    pub lines: &'a [u8],
    pub count: usize,
    pub picture: usize,
    pub roll: f32,
}

struct State {
    movie: Option<Movie>,
    shown: bool,
    simple: Option<(String, String, String)>,
    grid: Option<(i32, usize)>,
    digital: Option<(bool, bool)>,
    props: Option<PropGeometry>,
    next_props_log: u64,
    props_failed: bool,
    rpm: Option<[i32; 4]>,
    sticks: Option<[i32; 4]>,
    crosshair: Option<bool>,
    guides: Option<i32>,
    nav: Option<String>,
    trick: Option<String>,
    video: i32,
    signal: i32,
    /// Where the movie last drew the rows' chips and left arrows (MenuPanel.hx, hits).
    menu_hits: String,
    menu: Option<(String, i32, String)>,
    notice_until: u64,
    notice: Option<(bool, String)>,
    logged: bool,
    grid_logs: u32,
    rpm_logs: u32,
    menu_err_logs: u32,
    props_fallback_logged: bool,
    props_err_logs: u32,
}

struct Slot(UnsafeCell<State>);
unsafe impl Sync for Slot {}
static STATE: Slot = Slot(UnsafeCell::new(State {
    movie: None,
    shown: false,
    simple: None,
    grid: None,
    digital: None,
    props: None,
    next_props_log: 0,
    props_failed: false,
    rpm: None,
    sticks: None,
    crosshair: None,
    guides: None,
    nav: None,
    trick: None,
    video: -2,
    signal: -2,
    menu_hits: String::new(),
    menu: None,
    notice_until: 0,
    notice: None,
    logged: false,
    grid_logs: 0,
    rpm_logs: 0,
    menu_err_logs: 0,
    props_fallback_logged: false,
    props_err_logs: 0,
}));

fn state() -> &'static mut State {
    // SAFETY: only used on Z-ROX's home thread.
    unsafe { &mut *STATE.0.get() }
}

/// Loads the movie (hidden) so it is ready when first needed.
pub fn load(game: &Game<'_>) {
    let s = state();
    if s.movie.is_none() {
        match game.load_movie(MOVIE) {
            Ok(m) => s.movie = Some(m),
            Err(e) => zrox::log!("leonidafpv: the overlay movie did not load: {e}"),
        }
    }
}

pub fn unsupported_los(game: &Game<'_>) {
    state().notice_until = game.now_ms().saturating_add(3200);
}

fn forget(s: &mut State) {
    s.notice = None;
    s.simple = None;
    s.grid = None;
    s.digital = None;
    s.props = None;
    s.next_props_log = 0;
    s.props_failed = false;
    s.rpm = None;
    s.sticks = None;
    s.crosshair = None;
    s.guides = None;
    s.nav = None;
    s.trick = None;
    s.video = -2;
    s.signal = -2;
    s.menu = None;
}

fn call_props(
    game: &Game<'_>,
    movie: &Movie,
    on: bool,
    arg: &str,
    fallback_logged: &mut bool,
    err_logs: &mut u32,
) -> Result<zrox::MovieValue, Error> {
    let r = movie.call(game, "root.fpv_props", &[MovieArg::Bool(on), MovieArg::Str(arg)]);
    let res = match r {
        Ok(ok) => Ok(ok),
        Err(e) => {
            if !*fallback_logged {
                zrox::log!("leonidafpv: root.fpv_props failed ({e}), falling back via root.fpv_osd");
                *fallback_logged = true;
            }
            movie.call(
                game,
                "root.fpv_osd",
                &[MovieArg::Bool(on), MovieArg::Str("__props__"), MovieArg::Str(arg), MovieArg::Str("")],
            )
        }
    };
    match &res {
        Ok(zrox::MovieValue::Str(msg)) if msg.starts_with("err") && *err_logs < 6 => {
            zrox::log!("leonidafpv: fpv_props({arg}) returned {msg}");
            *err_logs += 1;
        }
        Err(e) if *err_logs < 6 => {
            zrox::log!("leonidafpv: fpv_props({arg}) error: {e}");
            *err_logs += 1;
        }
        _ => {}
    }
    res
}

/// Where the movie drew something in a menu row, left and right edge on the 1920 wide stage, from the last
/// one back: the chips of row "s2" in the left list or "r2" in the recording panel, the left arrow of "v2".
/// Their widths depend on the language, so only the movie knows them. None before the first draw.
pub fn menu_hits(row: &str) -> Option<alloc::vec::Vec<(f32, f32)>> {
    let s = unsafe { &*STATE.0.get() };
    let (_, at) = s.menu_hits.split(' ').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == row)?;
    at.split(',').filter(|p| !p.is_empty()).map(|p| {
        let (a, b) = p.split_once('~')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    }).collect()
}

pub fn update(game: &Game<'_>, f: Frame<'_>) {
    let s = state();
    let Some(movie) = s.movie.as_mut() else { return };
    let now = game.now_ms();
    let los_notice = now < s.notice_until;
    let warn_txt = f.osd_warn.clone().unwrap_or_default();
    let notice_on = los_notice || !warn_txt.is_empty();
    let notice_msg = if !warn_txt.is_empty() { warn_txt } else { String::new() };
    let notice_key = (notice_on, notice_msg);
    let visible = notice_on || f.simple.is_some() || f.grid.is_some() || f.props.is_some() || f.video.is_some() || f.sticks.is_some() || f.crosshair || f.guides != 0 || f.nav.is_some() || f.trick.is_some() || f.menu.is_some();
    if !visible {
        if s.shown {
            let _ = movie.call(game, "root.fpv_notice", &[MovieArg::Bool(false), MovieArg::Str("")]);
            let _ = movie.call(game, "root.fpv_osd", &[MovieArg::Bool(false), MovieArg::Str(""), MovieArg::Str(""), MovieArg::Str("")]);
            let _ = movie.call(game, "root.fpv_grid", &[MovieArg::Bool(false), MovieArg::Int(16), MovieArg::Str("")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("sticks:off")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("crosshair:off")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("guides:0")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("nav:off")]);
            let _ = movie.call(game, "root.fpv_props", &[MovieArg::Bool(false), MovieArg::Str("trick:off")]);
            let _ = movie.call(game, "root.fpv_video", &[MovieArg::Bool(false), MovieArg::Num(0.0)]);
            let _ = movie.call(game, "root.fpv_signal", &[MovieArg::Int(0), MovieArg::Int(0), MovieArg::Num(0.0), MovieArg::Str("")]);
            let _ = movie.call(game, "root.fpv_menu", &[MovieArg::Bool(false), MovieArg::Str(""), MovieArg::Int(-1), MovieArg::Str("")]);
            movie.hide(game);
            s.shown = false;
        }
        return;
    }
    if !s.shown {
        match movie.show(game) {
            Ok(()) => {
                s.shown = true;
                forget(s);
            }
            Err(Error::NotReady) => return,
            Err(e) => {
                zrox::log!("leonidafpv: the overlay could not be shown: {e}");
                return;
            }
        }
    }
    let Some(movie) = s.movie.as_mut() else { return };

    if s.notice.as_ref() != Some(&notice_key)
        && movie.call(game, "root.fpv_notice", &[MovieArg::Bool(notice_key.0), MovieArg::Str(&notice_key.1)]).is_ok()
    {
        s.notice = Some(notice_key);
    }
    if s.digital != Some((f.digital, f.wide)) {
        let r = movie.call(game, "root.fpv_style", &[MovieArg::Bool(f.digital), MovieArg::Bool(f.wide)]);
        if !s.logged || r.is_err() {
            zrox::log!("leonidafpv: overlay shown, the movie's stage: {r:?}");
            s.logged = r.is_ok();
        }
        // a call the movie couldn't take yet (it starts a frame after it is shown) is sent again
        if r.is_ok() {
            s.digital = Some((f.digital, f.wide));
        }
    }

    if f.simple != s.simple {
        let (on, t) = match &f.simple {
            Some(t) => (true, t.clone()),
            None => (false, (String::new(), String::new(), String::new())),
        };
        if movie.call(game, "root.fpv_osd", &[MovieArg::Bool(on), MovieArg::Str(&t.0), MovieArg::Str(&t.1), MovieArg::Str(&t.2)]).is_ok() {
            s.simple = f.simple;
        }
    }

    let grid_key = f.grid.map(|(seq, _, rows)| (seq, rows));
    if grid_key != s.grid {
        match f.grid {
            Some((_, cells, rows)) => {
                let mut hex = String::with_capacity(cells.len() * 2);
                for c in cells {
                    let _ = write!(hex, "{c:02x}");
                }
                let r = movie.call(game, "root.fpv_grid", &[MovieArg::Bool(true), MovieArg::Int(rows as i32), MovieArg::Str(&hex)]);
                if s.grid_logs < 3 || s.grid_logs % 500 == 0 {
                    zrox::log!("leonidafpv: Betaflight OSD sent ({rows} rows): {r:?}");
                }
                s.grid_logs += 1;
                if r.is_ok() {
                    s.grid = grid_key;
                }
            }
            None => {
                if movie.call(game, "root.fpv_grid", &[MovieArg::Bool(false), MovieArg::Int(16), MovieArg::Str("")]).is_ok() {
                    s.grid = grid_key;
                }
            }
        }
    }

    // Props: where they are (rarely changes: the frame is rigid), and each one's rpm, which the
    // movie turns into spinning blades by itself every frame.
    let geometry = f.props.map(|(p, kind)| PropGeometry::new(p, kind));
    if !same_geometry(s.props.as_ref(), geometry.as_ref()) {
        let text = geometry.as_ref().map(props_text);
        let r = call_props(
            game,
            movie,
            text.is_some(),
            text.as_deref().unwrap_or(""),
            &mut s.props_fallback_logged,
            &mut s.props_err_logs,
        );
        // Logging flushes a file on the game thread. Always report the first error and recovery.
        if now >= s.next_props_log || r.is_err() != s.props_failed {
            zrox::log!("leonidafpv: props sent ({}): {r:?}", text.as_deref().unwrap_or("off"));
            s.next_props_log = now.saturating_add(5000);
        }
        s.props_failed = r.is_err();
        if r.is_ok() {
            s.props = geometry;
            s.rpm = None;
        }
    }
    if let Some((p, _)) = &f.props {
        // in steps of 20 rpm, so a hovering quad doesn't call the movie every tick for nothing
        let rpm = [0, 1, 2, 3].map(|m| (p.hubs[m * 4 + 3] / 20.0) as i32);
        if s.rpm != Some(rpm) {
            let text = format!("rpm:{},{},{},{}", rpm[0] * 20, rpm[1] * 20, rpm[2] * 20, rpm[3] * 20);
            let res = call_props(game, movie, true, &text, &mut s.props_fallback_logged, &mut s.props_err_logs);
            if s.rpm_logs < 5 || res.is_err() && s.rpm_logs % 200 == 0 {
                zrox::log!("leonidafpv: prop rpm {rpm:?} x20: {res:?}");
            }
            s.rpm_logs += 1;
            if res.is_ok() {
                s.rpm = Some(rpm);
            }
        }
    }

    let next_sticks = f.sticks.map(|ax| {
        ax.map(|v| {
            let s = (v.clamp(-1.0, 1.0) * 50.0 + if v >= 0.0 { 0.5 } else { -0.5 }) as i32;
            s.clamp(-50, 50)
        })
    });
    if next_sticks != s.sticks {
        let res = match next_sticks {
            Some(q) => {
                let text = format!("sticks:on,{:.2},{:.2},{:.2},{:.2}", q[0] as f32 / 50.0, q[1] as f32 / 50.0, q[2] as f32 / 50.0, q[3] as f32 / 50.0);
                call_props(game, movie, true, &text, &mut s.props_fallback_logged, &mut s.props_err_logs)
            }
            None => call_props(game, movie, false, "sticks:off", &mut s.props_fallback_logged, &mut s.props_err_logs),
        };
        if res.is_ok() {
            s.sticks = next_sticks;
        }
    }

    if s.crosshair != Some(f.crosshair) {
        let arg = if f.crosshair { "crosshair:on" } else { "crosshair:off" };
        if call_props(game, movie, f.crosshair, arg, &mut s.props_fallback_logged, &mut s.props_err_logs).is_ok() {
            s.crosshair = Some(f.crosshair);
        }
    }

    if s.guides != Some(f.guides) {
        let arg = alloc::format!("guides:{}", f.guides);
        if call_props(game, movie, f.guides != 0, &arg, &mut s.props_fallback_logged, &mut s.props_err_logs).is_ok() {
            s.guides = Some(f.guides);
        }
    }

    if f.nav != s.nav {
        let on = f.nav.is_some();
        let arg = f.nav.as_deref().unwrap_or("nav:off");
        if call_props(game, movie, on, arg, &mut s.props_fallback_logged, &mut s.props_err_logs).is_ok() {
            s.nav = f.nav;
        }
    }

    if f.trick != s.trick {
        let on = f.trick.is_some();
        let arg = f.trick.as_deref().unwrap_or("trick:off");
        if call_props(game, movie, on, arg, &mut s.props_fallback_logged, &mut s.props_err_logs).is_ok() {
            s.trick = f.trick;
        }
    }

    let v = match f.video {
        Some(n) => (n.clamp(0.0, 1.0) * 20.0) as i32,
        None => -1,
    };
    if v != s.video {
        if movie.call(game, "root.fpv_video", &[MovieArg::Bool(v >= 0), MovieArg::Num(v.max(0) as f64 / 20.0)]).is_ok() {
            s.video = v;
        }
    }

    // The analog field, whenever a new one came (the movie keeps drawing the last).
    let sig = f.signal.as_ref().map(|g| g.seq).unwrap_or(-1);
    if sig != s.signal {
        match &f.signal {
            Some(g) => {
                let mut hex = String::with_capacity(g.lines.len() * 2);
                for c in g.lines {
                    let _ = write!(hex, "{c:02x}");
                }
                let _ = movie.call(game, "root.fpv_signal", &[MovieArg::Int(g.count as i32), MovieArg::Int(g.picture as i32), MovieArg::Num(g.roll as f64), MovieArg::Str(&hex)]);
            }
            None => {
                let _ = movie.call(game, "root.fpv_signal", &[MovieArg::Int(0), MovieArg::Int(0), MovieArg::Num(0.0), MovieArg::Str("")]);
            }
        }
        s.signal = sig;
    }

    let menu_key = f.menu.map(|m| (m.rows, m.selected, m.footer));
    if menu_key != s.menu {
        let r = match &menu_key {
            Some((rows, sel, footer)) => {
                movie.call(game, "root.fpv_menu", &[MovieArg::Bool(true), MovieArg::Str(rows), MovieArg::Int(*sel), MovieArg::Str(footer)])
            }
            None => {
                movie.call(game, "root.fpv_menu", &[MovieArg::Bool(false), MovieArg::Str(""), MovieArg::Int(-1), MovieArg::Str("")])
            }
        };
        // Retry on the next frame if Scaleform hasn't finished initializing the movie root yet.
        match &r {
            Ok(val) => {
                if let zrox::MovieValue::Str(txt) = val {
                    s.menu_hits = txt.split_once('\t').map(|(_, h)| h.into()).unwrap_or_default();
                }
                if menu_key.is_some() && s.menu.is_none() {
                    zrox::log!("leonidafpv: menu opened: {val:?}");
                } else if menu_key.is_some() && s.menu_err_logs < 5 {
                    if let zrox::MovieValue::Str(txt) = val {
                        if txt.contains("err") {
                            s.menu_err_logs += 1;
                            zrox::log!("leonidafpv: menu render diagnostic: {txt}");
                        }
                    }
                }
                s.menu = menu_key;
            }
            Err(_) => {
                if s.menu.is_none() {
                    zrox::log!("leonidafpv: fpv_menu call failed: {r:?}");
                }
            }
        }
    }
}

// Compare the geometry as the movie sees it, including the preset-specific guard adjustment.
// The original sample still supplies RPM, physics and the game camera.
struct PropGeometry {
    p: Props,
    kind: Airframe,
    guards: Option<[f32; 4]>,
}

impl PropGeometry {
    fn new(mut p: Props, kind: Airframe) -> Self {
        let guards = kind.fpv_guards(&mut p);
        Self { p, kind, guards }
    }
}

fn same_geometry(sent: Option<&PropGeometry>, next: Option<&PropGeometry>) -> bool {
    let (Some(a), Some(b)) = (sent, next) else {
        return sent.is_none() && next.is_none();
    };
    if a.kind != b.kind || a.guards != b.guards {
        return false;
    }
    // World-space subtraction in f32 makes a rigid frame fluctuate by about 0.1 mm.
    // Compare with the last successful send so real changes accumulate. Skip the RPM slots.
    let (a, b) = (&a.p, &b.p);
    let close = |x: f32, y: f32| (x - y).abs() <= 0.000_101;
    a.tan == b.tan && a.radius == b.radius && a.blades == b.blades
        && a.ducted == b.ducted && a.broken == b.broken
        && (0..9).all(|i| (a.axes[i] - b.axes[i]).abs() <= 0.000_01)
        && (0..3).all(|i| close(a.center[i], b.center[i]))
        && (0..16).all(|i| i % 4 == 3 || close(a.hubs[i], b.hubs[i]))
}

/// The props' geometry for the movie: tan, radius, blades, ducted, broken bits, then the drone's
/// right, forward and up axes, centre, hubs and an optional native guard section.
fn props_text(geometry: &PropGeometry) -> String {
    let p = &geometry.p;
    let mut t = format!("{:.5},{:.4},{},{},{}", p.tan, p.radius, p.blades, p.ducted as i32, p.broken);
    for v in p.axes {
        let _ = write!(t, ",{v:.4}");
    }
    for v in p.center {
        let _ = write!(t, ",{v:.4}");
    }
    for m in 0..4 {
        for k in 0..3 {
            let _ = write!(t, ",{:.4}", p.hubs[m * 4 + k]);
        }
    }
    if let Some(section) = geometry.guards {
        for v in section {
            let _ = write!(t, ",{v:.5}");
        }
    }
    t
}

/// The simple OSD's three texts.
pub fn simple_text(cell_voltage: f32, speed_kmh: f32, altitude: f32) -> (String, String, String) {
    (format!("{:.2}V", cell_voltage), format!("{:.0} KM/H", speed_kmh.max(0.0)), format!("{:.0} M", altitude))
}
