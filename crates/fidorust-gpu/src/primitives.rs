//! How each primitive is drawn.

use fidorust_core::consts::{CONNECTION_RADIUS, PIN_RADIUS};
use fidorust_core::geom::bezier_point;
use fidorust_core::primitive::{BEZIER_SEGMENTS_DRAW, ITALIC_SHEAR, STYLE_ITALIC, STYLE_MIRRORED};
use fidorust_core::{
    Bezier, LayerId, LayerSet, PadStyle, PcbPad, Point, Primitive, PrimitiveDefaults, Text,
    TextLayout,
};
use lyon::tessellation::FillRule;

use crate::scene::{Paint, Scene};
use crate::shapes::{capsule, pad_half_size, pad_hole, pad_path, rect_corners, xy};
use crate::theme::{from_u8, Rgba};

/// `prims` in the colours of their layers, with default strokes. Component instances are not
/// drawn: expand them before.
pub fn tessellate_primitives(prims: &[Primitive], layers: &LayerSet) -> Scene {
    let defaults = PrimitiveDefaults::default();
    let mut scene = Scene::default();
    for layer in by_layer(prims, layers, |p| p.layer()) {
        for p in layer {
            let paint = Paint {
                color: from_u8(layers.color(p.layer())),
                stroke: defaults.stroke_width_for(p),
            };
            scene.primitive(p, paint);
        }
        scene.end_layer();
    }
    scene
}

/// What is on each layer, from the bottom one up. Nothing for the hidden ones.
pub(crate) fn by_layer<T>(
    items: impl IntoIterator<Item = T>,
    layers: &LayerSet,
    layer_of: impl Fn(&T) -> LayerId,
) -> Vec<Vec<T>> {
    let mut out: Vec<Vec<T>> = layers.iter().map(|_| Vec::new()).collect();
    for item in items {
        let id = layer_of(&item);
        if let Some(layer) = out.get_mut(id.index()).filter(|_| layers.visible(id)) {
            layer.push(item);
        }
    }
    out
}

impl Scene {
    pub(crate) fn primitive(&mut self, p: &Primitive, paint: Paint) {
        match p {
            Primitive::Line(l) => self.line(xy(l.a), xy(l.b), paint),
            Primitive::Rect(r) | Primitive::PcbBoard(r) => {
                self.polygon(&rect_corners(r.a, r.b), r.filled, paint);
            }
            Primitive::Poly(p) => self.polygon(&p.pts, p.filled, paint),
            Primitive::Ellipse(e) => self.ellipse(e.a, e.b, e.filled, paint),
            Primitive::Bezier(b) => self.bezier(b, paint),
            Primitive::Text(t) => self.label(t, paint.color),
            Primitive::Pin(p) => self.dot(p.pos, PIN_RADIUS as f32, paint.color),
            Primitive::Connection(c) => self.dot(c.pos, CONNECTION_RADIUS as f32, paint.color),
            Primitive::PcbTrack(t) => self.track(t.a, t.b, t.width, paint.color),
            Primitive::PcbPad(p) => self.pad(p, paint.color),
            Primitive::Component(_) => {}
        }
    }

    fn dot(&mut self, center: Point, r: f32, color: Rgba) {
        self.disc(xy(center), [r, r], 0.0, color);
    }

    fn bezier(&mut self, b: &Bezier, paint: Paint) {
        let mut from = xy(b.p0);
        for i in 1..=BEZIER_SEGMENTS_DRAW {
            let t = i as f32 / BEZIER_SEGMENTS_DRAW as f32;
            let to = bezier_point(b.p0, b.p1, b.p2, b.p3, t).into();
            self.line(from, to, paint);
            from = to;
        }
    }

    pub(crate) fn track(&mut self, a: Point, b: Point, width: i32, color: Rgba) {
        let width = width as f32;
        match capsule(a, b, width) {
            Some(outline) => self.fill_path(&outline, FillRule::NonZero, color),
            None => self.dot(a, width * 0.5, color),
        }
    }

    fn pad(&mut self, pad: &PcbPad, color: Rgba) {
        let hole = pad_hole(pad);
        if pad.style == PadStyle::Oval {
            let [hx, hy] = pad_half_size(pad);
            let inner = hole.map_or(0.0, |h| (h.r / hx.max(hy).max(0.001)).clamp(0.0, 0.98));
            self.disc(xy(pad.pos), [hx.max(0.5), hy.max(0.5)], inner, color);
        } else {
            self.fill_path(&pad_path(pad), FillRule::EvenOdd, color);
        }
        self.pad_holes.extend(hole);
    }

    fn label(&mut self, t: &Text, color: Rgba) {
        let (advance, height) = ((t.sx as f32).max(1.5), (t.sy as f32).max(2.0));
        let shear = if t.style & STYLE_ITALIC != 0 {
            advance * ITALIC_SHEAR
        } else {
            0.0
        };
        let mirrored = t.style & STYLE_MIRRORED != 0;
        let (sin, cos) = (t.angle as f32).to_radians().sin_cos();
        let [x0, y0] = xy(t.pos);
        self.text(&t.text, &t.font, advance, color, |x, down| {
            let x = x + (1.0 - down) * shear;
            let x = if mirrored { -x } else { x };
            let (dx, dy) = TextLayout::map_offset(x, down * height, sin, cos);
            [x0 + dx, y0 + dy]
        });
    }
}
