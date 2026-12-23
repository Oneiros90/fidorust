//! Text primitive and style flags.

use super::glyphs::{glyph_bounds, glyph_ink};
use super::Shape;
use crate::consts::{FONT_SIZE, TEXT_ANGLE};
use crate::geom::{turned, Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

pub const STYLE_BOLD: u32 = 1;
pub const STYLE_ITALIC: u32 = 2;
pub const STYLE_MIRRORED: u32 = 4;
pub const STYLE_UNDERLINE: u32 = 8;
pub const ITALIC_SHEAR: f32 = 0.22;

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub pos: Point,
    pub sy: i32,
    pub sx: i32,
    /// Degrees, counterclockwise on the screen.
    pub angle: i32,
    pub style: u32,
    pub layer: LayerId,
    pub font: String,
    pub text: String,
    /// True if this came from a `TE` line, and goes back to one.
    pub simple: bool,
    /// Ties this text to the object it names (see [`crate::labels`]).
    pub label_id: Option<u32>,
}

/// Style flag behind a property.
fn style_flag(field: PropField) -> Option<u32> {
    match field {
        PropField::Bold => Some(STYLE_BOLD),
        PropField::Italic => Some(STYLE_ITALIC),
        PropField::Mirrored => Some(STYLE_MIRRORED),
        PropField::Underlined => Some(STYLE_UNDERLINE),
        _ => None,
    }
}

impl Text {
    fn has_style(&self, flag: u32) -> bool {
        self.style & flag != 0
    }

    /// Horizontal shift of the top of a character, in cell widths.
    fn shear(&self) -> f64 {
        if self.has_style(STYLE_ITALIC) {
            f64::from(ITALIC_SHEAR)
        } else {
            0.0
        }
    }

    /// Character cell size `(advance, height)` in LU.
    fn cell(&self) -> (f64, f64) {
        (f64::from(self.sx.max(1)), f64::from(self.sy.max(1)))
    }

    /// Number of character cells: at least one, so that an empty text can still be clicked.
    fn columns(&self) -> f64 {
        self.text.chars().count().max(1) as f64
    }

    pub fn is_mirrored(&self) -> bool {
        self.has_style(STYLE_MIRRORED)
    }

    /// Where the characters go: from an offset along the text and down to one on the sheet, both
    /// from the origin of the text. As in FidoCAD, the text turns and then is mirrored.
    pub fn placement(&self) -> impl Fn(f32, f32) -> (f32, f32) {
        let angle = (self.angle as f32).to_radians().sin_cos();
        let mirrored = self.is_mirrored();
        move |along, down| {
            let (dx, dy) = turned(along, down, angle);
            (if mirrored { -dx } else { dx }, dy)
        }
    }

    /// Inverse of [`Self::placement`], from a point on the sheet.
    fn to_local(&self, x: f64, y: f64) -> (f64, f64) {
        let dx = x - f64::from(self.pos.x);
        let dy = y - f64::from(self.pos.y);
        let dx = if self.is_mirrored() { -dx } else { dx };
        let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
        (dx * cos - dy * sin, dx * sin + dy * cos)
    }

    /// Box on the sheet around the rectangle `[x0, y0, x1, y1]` of the space of
    /// [`Self::to_local`].
    fn world_aabb(&self, [x0, y0, x1, y1]: [f32; 4]) -> Aabb {
        let place = self.placement();
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
        Aabb::from_points(corners.map(|(along, down)| {
            let (dx, dy) = place(along, down);
            Point::new(
                (self.pos.x as f32 + dx).round() as i32,
                (self.pos.y as f32 + dy).round() as i32,
            )
        }))
    }

    /// Tight `[x0, y0, x1, y1]` around the drawn characters, in the space of
    /// [`Self::to_local`]. Falls back to the character cells when nothing is
    /// drawn (blank text) or no glyph metrics are installed.
    fn ink_box(&self) -> [f64; 4] {
        let (wch, h) = self.cell();
        let shear = self.shear();
        let glyphs = self.text.chars().enumerate().filter_map(|(i, ch)| {
            let [u0, v0, u1, v1] = glyph_bounds(&self.font, ch)?.map(f64::from);
            let i = i as f64;
            Some([
                (i + u0 + (1.0 - v1) * shear) * wch,
                v0 * h,
                (i + u1 + (1.0 - v0) * shear) * wch,
                v1 * h,
            ])
        });
        glyphs
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            })
            .unwrap_or_else(|| [0.0, 0.0, (self.columns() + shear) * wch, h])
    }

    /// Box on the sheet of the drawn characters, for marquee selection.
    pub fn ink_aabb(&self) -> Aabb {
        self.world_aabb(self.ink_box().map(|v| v as f32))
    }
}

impl Shape for Text {
    /// The character cells, whatever the font.
    fn aabb(&self) -> Aabb {
        let width = self.sx.max(1) as f32 * self.columns() as f32;
        let slant = if self.has_style(STYLE_ITALIC) {
            width * ITALIC_SHEAR
        } else {
            0.0
        };
        self.world_aabb([0.0, 0.0, width + slant, self.sy.max(1) as f32])
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.pos);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let (lx, ly) = self.to_local(x, y);
        // Cheap reject before measuring glyphs: ink stays within one cell of the layout box.
        let (wch, h) = self.cell();
        let min_side = tol2.sqrt();
        let (mx, my) = (wch + min_side, h + min_side);
        if lx < -mx || lx > wch * self.columns() + mx || ly < -my || ly > h + my {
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

    /// Glyph ink, not the empty part of a cell.
    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        let (lx, ly) = self.to_local(x, y);
        let (wch, h) = self.cell();
        let lx = lx - (1.0 - ly / h) * wch * self.shear();
        if lx < 0.0 {
            return false;
        }
        let column = (lx / wch).floor();
        let Some(ch) = self.text.chars().nth(column as usize) else {
            return false;
        };
        glyph_ink(&self.font, ch, (lx / wch - column) as f32, (ly / h) as f32)
    }

    fn prop_fields(&self) -> &'static [PropField] {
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

    fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
        Some(match field {
            PropField::Text => self.text.as_str().into(),
            PropField::FontFace => self.font.as_str().into(),
            PropField::FontHeight => self.sy.into(),
            PropField::FontWidth => self.sx.into(),
            PropField::RotationAngle => self.angle.into(),
            _ => self.has_style(style_flag(field)?).into(),
        })
    }

    fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::Text, PropFieldValue::String { value }) => self.text.clone_from(value),
            (PropField::FontFace, PropFieldValue::String { value }) => self.font.clone_from(value),
            (PropField::FontHeight, PropFieldValue::Int { value }) => {
                self.sy = FONT_SIZE.clamp(*value);
            }
            (PropField::FontWidth, PropFieldValue::Int { value }) => {
                self.sx = FONT_SIZE.clamp(*value);
            }
            (PropField::RotationAngle, PropFieldValue::Int { value }) => {
                self.angle = TEXT_ANGLE.clamp(*value);
            }
            (_, PropFieldValue::Bool { value }) => match (style_flag(field), value) {
                (Some(flag), true) => self.style |= flag,
                (Some(flag), false) => self.style &= !flag,
                (None, _) => return false,
            },
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::fcd::parse_primitive_line;
    use crate::primitive::Primitive;

    fn text(line: &str) -> Primitive {
        parse_primitive_line(line).unwrap()
    }

    #[test]
    fn the_box_goes_the_way_the_text_does() {
        for (angle_and_style, min, max) in [
            ("0 0", (100, 200), (150, 220)),
            ("0 4", (50, 200), (100, 220)),
            ("90 0", (100, 150), (120, 200)),
            ("180 0", (50, 180), (100, 200)),
            // `CExtendedText::GetBoundingPoly`: turned, then mirrored.
            ("90 4", (80, 150), (100, 200)),
            ("180 4", (100, 180), (150, 200)),
            ("270 4", (100, 200), (120, 250)),
        ] {
            let bb = text(&format!("TY 100 200 20 10 {angle_and_style} 0 * Hello")).aabb();
            let corners = [bb.min, bb.max].map(|p| (p.x, p.y));
            assert_eq!(corners, [min, max], "{angle_and_style}");
        }
    }

    #[test]
    fn a_vertical_text_is_hit_above_its_origin() {
        let p = text("TY 301 203 4 2 90 1 0 * Azzurro");
        assert!(p.body_hit_xy(301.0, 198.0, 0.0));
        assert!(!p.body_hit_xy(301.0, 208.0, 0.0));
    }

    #[test]
    fn a_blank_text_can_still_be_hit() {
        let p = text("TY 0 0 20 10 0 0 0 * x");
        let Primitive::Text(mut t) = p else {
            panic!("not a text");
        };
        t.text.clear();
        assert!(Primitive::Text(t).body_hit_xy(5.0, 10.0, 0.0));
    }
}
