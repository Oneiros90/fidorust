//! Text primitive and style flags.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::geom::{Aabb, Point};
use crate::layers::LayerId;

use super::traits::{set_pos, Geometry, HitTest};
use crate::properties::{apply_layer, read_layer, PropField, PropFieldValue, PropSource};

pub const STYLE_BOLD: u32 = 1;
pub const STYLE_ITALIC: u32 = 2;
pub const STYLE_MIRRORED: u32 = 4;
pub const STYLE_UNDERLINE: u32 = 8;
pub const ITALIC_SHEAR: f32 = 0.22;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TextStyle(pub u32);

impl TextStyle {
    pub fn is_bold(self) -> bool {
        self.0 & STYLE_BOLD != 0
    }
    pub fn is_italic(self) -> bool {
        self.0 & STYLE_ITALIC != 0
    }
    pub fn is_mirrored(self) -> bool {
        self.0 & STYLE_MIRRORED != 0
    }
    pub fn is_underlined(self) -> bool {
        self.0 & STYLE_UNDERLINE != 0
    }
    pub fn set(&mut self, mask: u32, on: bool) {
        if on {
            self.0 |= mask;
        } else {
            self.0 &= !mask;
        }
    }
}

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
        let rad = (angle as f32).to_radians();
        let (sin, cos) = rad.sin_cos();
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
    pub fn unmap_offset(dx: f64, dy: f64, sin: f64, cos: f64) -> (f64, f64) {
        (dx * cos - dy * sin, dx * sin + dy * cos)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub pos: Point,
    pub sy: i32,
    pub sx: i32,
    pub angle: i32,
    pub style: u32,
    pub layer: LayerId,
    pub font: String,
    pub text: String,
    /// True if this came from a `TE` command (round-trip as TE if desired).
    pub simple: bool,
    /// Ties this text to the object it names (see [`crate::labels`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_id: Option<u32>,
}

impl Geometry for Text {
    fn layer(&self) -> LayerId {
        self.layer
    }
    fn set_layer(&mut self, layer: LayerId) {
        self.layer = layer;
    }
    fn aabb(&self) -> Aabb {
        let layout = TextLayout::from_params(self.sx, self.sy, self.angle, self.style, &self.text);
        let mut bb = Aabb::empty();
        for (lx, ly) in [
            (layout.x0, 0.0),
            (layout.x1, 0.0),
            (layout.x0, layout.h),
            (layout.x1, layout.h),
        ] {
            let (dx, dy) = layout.map(lx, ly);
            bb.include(Point::new(
                (self.pos.x as f32 + dx).round() as i32,
                (self.pos.y as f32 + dy).round() as i32,
            ));
        }
        bb
    }
    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }
    fn set_control_point(&mut self, index: usize, p: Point) {
        set_pos(&mut self.pos, index, p);
    }
    fn transform_points(&mut self, f: impl Fn(Point) -> Point) {
        self.pos = f(self.pos);
    }
}

impl HitTest for Text {
    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let (lx, ly) = self.to_local(x, y);
        // Cheap reject before measuring glyphs: ink stays within one cell of the layout box.
        let (wch, h) = self.cell();
        let w = wch * self.text.chars().count().max(1) as f64;
        let min_side = tol2.sqrt();
        let (mx, my) = (wch + min_side, h + min_side);
        if lx < -mx || lx > w + mx || ly < -my || ly > h + my {
            return false;
        }
        // Rounding slack, so that a point exactly on the edge counts.
        const EDGE: f64 = 1e-6;
        // No click slop: the box hugs the characters. Only a side thinner than the
        // tolerance (a lone `-`, or a label zoomed far out) grows to stay clickable.
        let [x0, y0, x1, y1] = self.ink_box();
        let px = ((min_side - (x1 - x0)) * 0.5).max(EDGE);
        let py = ((min_side - (y1 - y0)) * 0.5).max(EDGE);
        lx >= x0 - px && lx <= x1 + px && ly >= y0 - py && ly <= y1 + py
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.glyph_ink_at(x, y)
    }
}

impl PropSource for Text {
    fn fields() -> &'static [PropField] {
        &[
            PropField::Text,
            PropField::FontFace,
            PropField::FontHeight,
            PropField::FontWidth,
            PropField::RotationAngle,
            PropField::Bold,
            PropField::Italic,
            PropField::Mirrored,
            PropField::Underlined,
        ]
    }
    fn read(&self, field: PropField) -> Option<PropFieldValue> {
        match field {
            PropField::Text => Some(PropFieldValue::String {
                value: self.text.clone(),
            }),
            PropField::FontFace => Some(PropFieldValue::String {
                value: self.font.clone(),
            }),
            PropField::FontHeight => Some(PropFieldValue::Int { value: self.sy }),
            PropField::FontWidth => Some(PropFieldValue::Int { value: self.sx }),
            PropField::RotationAngle => Some(PropFieldValue::Int { value: self.angle }),
            PropField::Bold => Some(PropFieldValue::Bool {
                value: self.style & STYLE_BOLD != 0,
            }),
            PropField::Italic => Some(PropFieldValue::Bool {
                value: self.style & STYLE_ITALIC != 0,
            }),
            PropField::Mirrored => Some(PropFieldValue::Bool {
                value: self.style & STYLE_MIRRORED != 0,
            }),
            PropField::Underlined => Some(PropFieldValue::Bool {
                value: self.style & STYLE_UNDERLINE != 0,
            }),
            _ => read_layer(self.layer, field),
        }
    }
    fn apply(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::Text, PropFieldValue::String { value: v }) => {
                self.text = v.clone();
                true
            }
            (PropField::FontFace, PropFieldValue::String { value: v }) => {
                self.font = v.clone();
                true
            }
            (PropField::FontHeight, PropFieldValue::Int { value: v }) => {
                self.sy = (*v).clamp(2, 100);
                true
            }
            (PropField::FontWidth, PropFieldValue::Int { value: v }) => {
                self.sx = (*v).clamp(2, 100);
                true
            }
            (PropField::RotationAngle, PropFieldValue::Int { value: v }) => {
                self.angle = (*v).clamp(0, 359);
                true
            }
            (PropField::Bold, PropFieldValue::Bool { value: v }) => {
                set_style_bit(&mut self.style, STYLE_BOLD, *v);
                true
            }
            (PropField::Italic, PropFieldValue::Bool { value: v }) => {
                set_style_bit(&mut self.style, STYLE_ITALIC, *v);
                true
            }
            (PropField::Mirrored, PropFieldValue::Bool { value: v }) => {
                set_style_bit(&mut self.style, STYLE_MIRRORED, *v);
                true
            }
            (PropField::Underlined, PropFieldValue::Bool { value: v }) => {
                set_style_bit(&mut self.style, STYLE_UNDERLINE, *v);
                true
            }
            _ => apply_layer(&mut self.layer, field, value),
        }
    }
}

fn set_style_bit(style: &mut u32, mask: u32, on: bool) {
    if on {
        *style |= mask;
    } else {
        *style &= !mask;
    }
}

impl Text {
    /// Character cell size `(advance, height)` in LU.
    fn cell(&self) -> (f64, f64) {
        (self.sx.max(1) as f64, self.sy.max(1) as f64)
    }

    /// World point → unmirrored local text space (x along the text, y down).
    fn to_local(&self, x: f64, y: f64) -> (f64, f64) {
        let dx = x - self.pos.x as f64;
        let dy = y - self.pos.y as f64;
        let rad = (self.angle as f64).to_radians();
        let (sin, cos) = (rad.sin(), rad.cos());
        let (mut lx, ly) = TextLayout::unmap_offset(dx, dy, sin, cos);
        if self.style & STYLE_MIRRORED != 0 {
            lx = -lx;
        }
        (lx, ly)
    }

    /// Tight `[x0, y0, x1, y1]` around the drawn characters, in the space of
    /// [`Self::to_local`]. Falls back to the character cells when nothing is
    /// drawn (blank text) or no glyph metrics are installed.
    fn ink_box(&self) -> [f64; 4] {
        let (wch, h) = self.cell();
        let shear = if self.style & STYLE_ITALIC != 0 {
            ITALIC_SHEAR as f64
        } else {
            0.0
        };
        let mut ink: Option<[f64; 4]> = None;
        for (i, ch) in self.text.chars().enumerate() {
            let Some(b) = glyph_bounds(&self.font, ch) else {
                continue;
            };
            let [u0, v0, u1, v1] = b.map(f64::from);
            let i = i as f64;
            let g = [
                (i + u0 + (1.0 - v1) * shear) * wch,
                v0 * h,
                (i + u1 + (1.0 - v0) * shear) * wch,
                v1 * h,
            ];
            ink = Some(match ink {
                None => g,
                Some(a) => [
                    a[0].min(g[0]),
                    a[1].min(g[1]),
                    a[2].max(g[2]),
                    a[3].max(g[3]),
                ],
            });
        }
        ink.unwrap_or_else(|| {
            let n = self.text.chars().count().max(1) as f64;
            [0.0, 0.0, (n + shear) * wch, h]
        })
    }

    /// World AABB of the drawn characters, for marquee selection.
    pub fn ink_aabb(&self) -> Aabb {
        let [x0, y0, x1, y1] = self.ink_box();
        let (sin, cos) = (self.angle as f32).to_radians().sin_cos();
        let mut bb = Aabb::empty();
        for (lx, ly) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
            let lx = if self.style & STYLE_MIRRORED != 0 {
                -lx
            } else {
                lx
            };
            let (dx, dy) = TextLayout::map_offset(lx as f32, ly as f32, sin, cos);
            bb.include(Point::new(
                (self.pos.x as f32 + dx).round() as i32,
                (self.pos.y as f32 + dy).round() as i32,
            ));
        }
        bb
    }

    /// True when `(x, y)` lands on tessellated glyph ink (not the empty cell).
    fn glyph_ink_at(&self, x: f64, y: f64) -> bool {
        let (mut lx, ly) = self.to_local(x, y);
        let (wch, h) = self.cell();
        if self.style & STYLE_ITALIC != 0 {
            lx -= (1.0 - ly / h) * wch * ITALIC_SHEAR as f64;
        }
        if lx < 0.0 {
            return false;
        }
        let i = (lx / wch).floor();
        if i < 0.0 {
            return false;
        }
        let i = i as usize;
        let Some(ch) = self.text.chars().nth(i) else {
            return false;
        };
        let u = (lx / wch - i as f64) as f32;
        let v = (ly / h) as f32;
        glyph_ink(&self.font, ch, u, v)
    }
}

type GlyphInkFn = fn(&str, char, f32, f32) -> bool;

static GLYPH_INK: OnceLock<GlyphInkFn> = OnceLock::new();

/// GPU installs real Courier-Prime coverage; without it, glyph cells are hollow.
pub fn set_glyph_ink(hit: GlyphInkFn) {
    let _ = GLYPH_INK.set(hit);
}

type GlyphBoundsFn = fn(&str, char) -> Option<[f32; 4]>;

static GLYPH_BOUNDS: OnceLock<GlyphBoundsFn> = OnceLock::new();

/// GPU installs outline extents `[u0, v0, u1, v1]` in the unit cell (`None` for
/// blanks); without it, text is measured by its character cells.
pub fn set_glyph_bounds(bounds: GlyphBoundsFn) {
    let _ = GLYPH_BOUNDS.set(bounds);
}

fn glyph_bounds(font: &str, ch: char) -> Option<[f32; 4]> {
    GLYPH_BOUNDS.get().and_then(|f| f(font, ch))
}

fn glyph_ink(font: &str, ch: char, u: f32, v: f32) -> bool {
    GLYPH_INK.get().is_some_and(|f| f(font, ch, u, v))
}
