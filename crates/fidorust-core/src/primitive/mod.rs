//! Graphic primitives of FidoCAD 0.96.

mod bezier;
mod component;
mod connection;
mod ellipse;
mod glyphs;
mod line;
mod pcb_pad;
mod pcb_track;
mod pin;
mod poly;
mod rect;
mod shape;
mod text;

pub use bezier::Bezier;
pub(crate) use component::macro_code;
pub use component::{component_names, ComponentRef};
pub use connection::Connection;
pub use ellipse::Ellipse;
pub use glyphs::install_glyph_hooks;
pub use line::Line;
pub use pcb_pad::{PadAccess, PadStyle, PcbPad};
pub use pcb_track::PcbTrack;
pub use pin::Pin;
pub use poly::Poly;
pub use rect::{PcbBoard, Rect};
pub use shape::Shape;
pub use text::{Text, ITALIC_SHEAR, STYLE_BOLD, STYLE_ITALIC, STYLE_MIRRORED, STYLE_UNDERLINE};

use crate::geom::{Aabb, Point, Transform};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};
use crate::COMPONENT_ORIGIN;

pub const BEZIER_SEGMENTS_HIT: u32 = 16;
pub const BEZIER_SEGMENTS_DRAW: u32 = 48;
/// FidoCAD `*` token and FidoRust canvas default (bundled Courier Prime).
pub const DEFAULT_FONT: &str = "Courier Prime";

#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    Line(Line),
    Rect(Rect),
    Poly(Poly),
    Ellipse(Ellipse),
    Bezier(Bezier),
    Text(Text),
    Pin(Pin),
    Connection(Connection),
    PcbTrack(PcbTrack),
    PcbPad(PcbPad),
    PcbBoard(PcbBoard),
    Component(ComponentRef),
}

/// Evaluate `body` with `p` bound to what is inside the primitive, whatever its type.
#[macro_export]
macro_rules! dispatch_primitive {
    ($self:expr, |$p:ident| $body:expr) => {
        match $self {
            $crate::primitive::Primitive::Line($p) => $body,
            $crate::primitive::Primitive::Rect($p) => $body,
            $crate::primitive::Primitive::Poly($p) => $body,
            $crate::primitive::Primitive::Ellipse($p) => $body,
            $crate::primitive::Primitive::Bezier($p) => $body,
            $crate::primitive::Primitive::Text($p) => $body,
            $crate::primitive::Primitive::Pin($p) => $body,
            $crate::primitive::Primitive::Connection($p) => $body,
            $crate::primitive::Primitive::PcbTrack($p) => $body,
            $crate::primitive::Primitive::PcbPad($p) => $body,
            $crate::primitive::Primitive::PcbBoard($p) => $body,
            $crate::primitive::Primitive::Component($p) => $body,
        }
    };
}

impl Primitive {
    pub fn line(a: Point, b: Point, layer: LayerId) -> Self {
        Self::Line(Line { a, b, layer })
    }

    pub fn rect(a: Point, b: Point, filled: bool, layer: LayerId) -> Self {
        Self::Rect(Rect {
            a,
            b,
            filled,
            layer,
        })
    }

    pub fn ellipse(a: Point, b: Point, filled: bool, layer: LayerId) -> Self {
        Self::Ellipse(Ellipse {
            a,
            b,
            filled,
            layer,
        })
    }

    pub fn poly(pts: Vec<Point>, filled: bool, layer: LayerId) -> Self {
        Self::Poly(Poly { pts, filled, layer })
    }

    pub fn bezier(p0: Point, p1: Point, p2: Point, p3: Point, layer: LayerId) -> Self {
        Self::Bezier(Bezier {
            p0,
            p1,
            p2,
            p3,
            layer,
        })
    }

    pub fn pin(pos: Point, layer: LayerId) -> Self {
        Self::Pin(Pin {
            pos,
            layer,
            label_id: None,
        })
    }

    pub fn connection(pos: Point, layer: LayerId) -> Self {
        Self::Connection(Connection { pos, layer })
    }

    pub fn pcb_track(a: Point, b: Point, width: i32, layer: LayerId) -> Self {
        Self::PcbTrack(PcbTrack { a, b, width, layer })
    }

    pub fn pcb_board(a: Point, b: Point, filled: bool, layer: LayerId) -> Self {
        Self::PcbBoard(PcbBoard {
            a,
            b,
            filled,
            layer,
        })
    }

    /// Stable id of the primitive's type, for the UI ("line", "pad", …).
    pub fn kind_id(&self) -> &'static str {
        match self {
            Self::Line(_) => "line",
            Self::Rect(_) => "rect",
            Self::Poly(_) => "poly",
            Self::Ellipse(_) => "ellipse",
            Self::Bezier(_) => "bezier",
            Self::Text(_) => "text",
            Self::Pin(_) => "pin",
            Self::Connection(_) => "connection",
            Self::PcbTrack(_) => "track",
            Self::PcbPad(_) => "pad",
            Self::PcbBoard(_) => "board",
            Self::Component(_) => "component",
        }
    }

    /// FidoCAD opcode (`PA`, `PL`, `LI`, …).
    pub fn opcode(&self) -> &'static str {
        let filled_or = |filled: bool, solid, hollow| if filled { solid } else { hollow };
        match self {
            Self::Line(_) => "LI",
            Self::Rect(r) => filled_or(r.filled, "RP", "RV"),
            Self::Poly(p) => filled_or(p.filled, "PP", "PV"),
            Self::Ellipse(e) => filled_or(e.filled, "EP", "EV"),
            Self::Bezier(_) => "BE",
            Self::Text(t) if t.simple => "TE",
            Self::Text(_) => "TY",
            Self::Pin(_) => "PN",
            Self::Connection(_) => "SA",
            Self::PcbTrack(_) => "PL",
            Self::PcbPad(_) => "PA",
            Self::PcbBoard(b) => filled_or(b.filled, "BP", "BV"),
            Self::Component(_) => "MC",
        }
    }

    /// Status-bar label: opcode, plus the macro code of components (`MC 050`).
    pub fn hover_label(&self) -> String {
        match self {
            Self::Component(c) => format!("MC {}", macro_code(&c.name)),
            other => other.opcode().to_string(),
        }
    }

    pub fn is_component(&self) -> bool {
        matches!(self, Self::Component(_))
    }

    /// Classic FidoCAD instance: expanded primitives keep definition layers.
    pub fn uses_component_layers(&self) -> bool {
        matches!(self, Self::Component(c) if c.use_component_layers)
    }

    pub fn layer(&self) -> LayerId {
        dispatch_primitive!(self, |p| p.layer)
    }

    pub fn set_layer(&mut self, layer: LayerId) {
        dispatch_primitive!(self, |p| p.layer = layer);
    }

    /// Layer this object belongs to for assign/delete/count, if any.
    pub fn assigned_layer(&self) -> Option<LayerId> {
        (!self.uses_component_layers()).then(|| self.layer())
    }

    /// Component instances, pads and pins can have a label that names them.
    pub fn is_nameable(&self) -> bool {
        matches!(self, Self::Component(_) | Self::PcbPad(_) | Self::Pin(_))
    }

    /// Id shared by a label and the object it names (see [`crate::labels`]).
    pub fn label_id(&self) -> Option<u32> {
        match self {
            Self::Component(c) => c.label_id,
            Self::PcbPad(p) => p.label_id,
            Self::Pin(p) => p.label_id,
            Self::Text(t) => t.label_id,
            _ => None,
        }
    }

    /// Returns `false` for primitives that can be neither a label nor a named object.
    pub fn set_label_id(&mut self, id: Option<u32>) -> bool {
        let slot = match self {
            Self::Component(c) => &mut c.label_id,
            Self::PcbPad(p) => &mut p.label_id,
            Self::Pin(p) => &mut p.label_id,
            Self::Text(t) => &mut t.label_id,
            _ => return false,
        };
        *slot = id;
        true
    }

    pub fn aabb(&self) -> Aabb {
        dispatch_primitive!(self, |p| p.aabb())
    }

    /// Box a marquee must enclose: like [`Self::aabb`], but tight on text.
    pub fn selection_aabb(&self) -> Aabb {
        match self {
            Self::Text(t) => t.ink_aabb(),
            _ => self.aabb(),
        }
    }

    pub fn control_points(&self) -> Vec<Point> {
        dispatch_primitive!(self, |p| p.control_points())
    }

    pub fn set_control_point(&mut self, index: usize, to: Point) {
        let mut i = 0;
        self.for_each_point_mut(|p| {
            if i == index {
                *p = to;
            }
            i += 1;
        });
    }

    /// Replace every control point `p` with `f(p)`.
    pub fn transform(&mut self, f: impl Fn(Point) -> Point) {
        self.for_each_point_mut(|p| *p = f(*p));
    }

    fn for_each_point_mut(&mut self, f: impl FnMut(&mut Point)) {
        dispatch_primitive!(self, |p| p.for_each_point_mut(f));
    }

    /// Place a primitive of a component definition where `xf` puts the component.
    pub fn apply_transform(&mut self, xf: Transform) {
        self.transform(|p| xf.apply(p, COMPONENT_ORIGIN));
        self.turn(xf.rotations);
        if xf.mirrored {
            self.flip();
        }
    }

    /// Quarter turn around `pivot`, counterclockwise on the screen.
    pub(crate) fn rotate_ccw(&mut self, pivot: Point) {
        self.transform(|p| p.rotated_ccw(pivot));
        self.turn(3);
    }

    /// Mirror across the vertical line at `axis_x`.
    pub(crate) fn mirror(&mut self, axis_x: i32) {
        self.transform(|p| p.mirrored(axis_x));
        self.flip();
    }

    /// The part of clockwise quarter turns that is not in the control points. Components and texts
    /// turn first and are mirrored last, so the mirrored ones count the turns the other way.
    fn turn(&mut self, clockwise: u8) {
        let turns = i32::from(clockwise);
        match self {
            Self::Component(c) => {
                let turns = if c.mirrored { -turns } else { turns };
                c.rotations = (i32::from(c.rotations) + turns).rem_euclid(4) as u8;
            }
            Self::Text(t) => {
                // Angles are counterclockwise.
                let turns = if t.is_mirrored() { turns } else { -turns };
                t.angle = (t.angle + 90 * turns).rem_euclid(360);
            }
            // Pads stay axis-aligned.
            Self::PcbPad(pad) if clockwise % 2 == 1 => std::mem::swap(&mut pad.dx, &mut pad.dy),
            _ => {}
        }
    }

    /// The part of a mirror that is not in the control points.
    fn flip(&mut self) {
        match self {
            Self::Component(c) => c.mirrored ^= true,
            Self::Text(t) => t.style ^= STYLE_MIRRORED,
            _ => {}
        }
    }

    pub fn body_hit_xy(&self, x: f64, y: f64, tol2: f64) -> bool {
        dispatch_primitive!(self, |p| p.body_hit(x, y, tol2))
    }

    pub fn opaque_at_xy(&self, x: f64, y: f64, stroke_w: f64) -> bool {
        dispatch_primitive!(self, |p| p.opaque_at(x, y, stroke_w))
    }

    pub fn paint_order(&self) -> u8 {
        dispatch_primitive!(self, |p| p.paint_order())
    }

    /// Fields of the properties dialog, without the layer.
    pub(crate) fn prop_fields(&self) -> &'static [PropField] {
        dispatch_primitive!(self, |p| p.prop_fields())
    }

    pub(crate) fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
        dispatch_primitive!(self, |p| p.read_prop(field))
    }

    pub(crate) fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        dispatch_primitive!(self, |p| p.apply_prop(field, value))
    }
}

pub(crate) fn translate(prims: &mut [Primitive], delta: Point) {
    for p in prims {
        p.transform(|q| q + delta);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::{parse_primitive_line, serialize_primitive};

    fn parse(line: &str) -> Primitive {
        parse_primitive_line(line).unwrap()
    }

    #[test]
    fn only_components_without_a_layer_keep_those_of_the_definition() {
        for (line, layer) in [
            ("MC 10 20 0 0 080", None),
            ("MC 10 20 0 0 080 0", Some(0)),
            ("MC 10 20 0 0 080 2", Some(2)),
            ("LI 1 2 3 4", Some(0)),
            ("LI 1 2 3 4 7", Some(7)),
        ] {
            assert_eq!(parse(line).assigned_layer(), layer.map(LayerId), "{line}");
        }
    }

    #[test]
    fn status_bar_labels() {
        for (line, label) in [
            ("MC 10 20 0 0 080", "MC 080"),
            ("MC 10 20 0 0 project.C01", "MC C01"),
            ("RP 0 0 10 10", "RP"),
            ("TE 0 0 hello", "TE"),
        ] {
            assert_eq!(parse(line).hover_label(), label);
        }
    }

    /// Placed by a component turned clockwise, or mirrored.
    #[test]
    fn parts_turn_with_their_component() {
        let place = |line: &str, rotations, mirrored| {
            let mut p = parse(line);
            p.apply_transform(Transform {
                rotations,
                mirrored,
                ..Transform::at(COMPONENT_ORIGIN)
            });
            serialize_primitive(&p).trim_end().to_string()
        };
        let text = "TY 110 100 4 2 180 1 1 * +";
        assert_eq!(place(text, 1, false), "TY 100 110 4 2 90 1 1 * +");
        assert_eq!(place(text, 3, false), "TY 100 90 4 2 270 1 1 * +");
        assert_eq!(place(text, 0, true), "TY 90 100 4 2 180 5 1 * +");
        let mirrored = "TY 110 100 4 2 180 4 1 * +";
        assert_eq!(place(mirrored, 1, false), "TY 100 110 4 2 270 4 1 * +");
        let pad = "PA 110 100 18 12 8 0 1";
        assert_eq!(place(pad, 1, false), "PA 100 110 12 18 8 0 1");
        assert_eq!(place(pad, 2, false), "PA 90 100 18 12 8 0 1");
        let nested = "MC 110 100 3 0 080";
        assert_eq!(place(nested, 2, true), "MC 110 100 1 1 080");
        let mirrored = "MC 110 100 3 1 080";
        assert_eq!(place(mirrored, 1, false), "MC 100 110 2 1 080");
        assert_eq!(place(mirrored, 1, true), "MC 100 110 2 0 080");
    }
}
