//! Glyph metrics. Fonts live in the GPU crate, which installs these hooks; without them, text is
//! measured by its character cells and has no ink.

use std::sync::OnceLock;

/// `(font, char, u, v) -> ink there`, with `u` and `v` in the unit cell.
type InkFn = fn(&str, char, f32, f32) -> bool;
/// `(font, char) -> [u0, v0, u1, v1]` in the unit cell, `None` for blanks.
type BoundsFn = fn(&str, char) -> Option<[f32; 4]>;

static INK: OnceLock<InkFn> = OnceLock::new();
static BOUNDS: OnceLock<BoundsFn> = OnceLock::new();

/// First caller wins; later calls are ignored.
pub fn install_glyph_hooks(ink: InkFn, bounds: BoundsFn) {
    let _ = INK.set(ink);
    let _ = BOUNDS.set(bounds);
}

pub(super) fn glyph_bounds(font: &str, ch: char) -> Option<[f32; 4]> {
    BOUNDS.get().and_then(|bounds| bounds(font, ch))
}

pub(super) fn glyph_ink(font: &str, ch: char, u: f32, v: f32) -> bool {
    INK.get().is_some_and(|ink| ink(font, ch, u, v))
}
