//! Stand-in for the libm crate so tools/test-tricks.rs builds with plain rustc (see its header).
pub fn roundf(x: f32) -> f32 { x.round() }
pub fn hypotf(x: f32, y: f32) -> f32 { x.hypot(y) }
