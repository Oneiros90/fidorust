//! Character cells of a text, before any font is involved.

use super::text::{ITALIC_SHEAR, STYLE_ITALIC, STYLE_MIRRORED};

/// Raw glyph-box metrics. Consumers apply their own clamps (AABB vs hit vs tessellate).
pub struct TextLayout {
    pub w: f32,
    pub h: f32,
    pub pad: f32,
    pub x0: f32,
    pub x1: f32,
    pub sin: f32,
    pub cos: f32,
}

impl TextLayout {
    pub fn from_params(sx: i32, sy: i32, angle: i32, style: u32, text: &str) -> Self {
        let n = text.chars().count().max(1) as f32;
        let w = sx.max(1) as f32 * n;
        let h = sy.max(1) as f32;
        let pad = if style & STYLE_ITALIC != 0 {
            w * ITALIC_SHEAR
        } else {
            0.0
        };
        let (x0, x1) = if style & STYLE_MIRRORED != 0 {
            (-w - pad, 0.0)
        } else {
            (0.0, w + pad)
        };
        let (sin, cos) = (angle as f32).to_radians().sin_cos();
        Self {
            w,
            h,
            pad,
            x0,
            x1,
            sin,
            cos,
        }
    }

    /// Local text offsets (x right, y down) → world delta. Positive angle is CCW on Y-down.
    pub fn map_offset(lx: f32, ly: f32, sin: f32, cos: f32) -> (f32, f32) {
        (lx * cos + ly * sin, -lx * sin + ly * cos)
    }

    pub fn map(&self, lx: f32, ly: f32) -> (f32, f32) {
        Self::map_offset(lx, ly, self.sin, self.cos)
    }

    /// Inverse of [`Self::map_offset`].
    pub(super) fn unmap_offset(dx: f64, dy: f64, sin: f64, cos: f64) -> (f64, f64) {
        (dx * cos - dy * sin, dx * sin + dy * cos)
    }
}
