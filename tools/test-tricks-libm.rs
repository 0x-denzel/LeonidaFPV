//! Stand-in for the libm crate so tools/test-tricks.rs builds with plain rustc (see its header).
pub fn roundf(x: f32) -> f32 { x.round() }
pub fn hypotf(x: f32, y: f32) -> f32 { x.hypot(y) }
pub fn sqrtf(x: f32) -> f32 { x.sqrt() }
pub fn sinf(x: f32) -> f32 { x.sin() }
pub fn cosf(x: f32) -> f32 { x.cos() }
pub fn atanf(x: f32) -> f32 { x.atan() }
pub fn atan2f(y: f32, x: f32) -> f32 { y.atan2(x) }
