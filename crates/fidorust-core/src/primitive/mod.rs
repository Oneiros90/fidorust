//! Graphic primitives of FidoCAD 0.96.

mod bezier;
mod component;
mod connection;
mod ellipse;
mod instance_name;
mod line;
mod pad;
mod pcb_board;
mod pcb_pad;
mod pcb_track;
mod pin;
mod poly;
mod rect;
mod text;
mod traits;

pub use bezier::Bezier;
pub use component::ComponentRef;
pub use connection::Connection;
pub use ellipse::Ellipse;
pub use instance_name::clean_instance_name;
pub use line::Line;
pub use pad::{PadAccess, PadStyle};
pub use pcb_board::PcbBoard;
pub use pcb_pad::PcbPad;
pub use pcb_track::PcbTrack;
pub use pin::Pin;
pub use poly::Poly;
pub use rect::Rect;
pub use text::{
    set_glyph_bounds, set_glyph_ink, Text, TextLayout, TextStyle, ITALIC_SHEAR, STYLE_BOLD,
    STYLE_ITALIC, STYLE_MIRRORED, STYLE_UNDERLINE,
};
pub use traits::{Geometry, HitTest};

use crate::geom::{Point, Transform};
use crate::layers::LayerId;
use crate::COMPONENT_ORIGIN;
use serde::{Deserialize, Serialize};

pub const MAX_POLY_VERTICES: usize = 10;
pub const BEZIER_SEGMENTS_HIT: u32 = 16;
pub const BEZIER_SEGMENTS_DRAW: u32 = 48;
/// FidoCAD `*` token and FidoRust canvas default (bundled Courier Prime).
pub const DEFAULT_FONT: &str = "Courier Prime";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

impl Primitive {
    /// Stable id of the primitive's type, for the UI ("line", "pad", …).
    pub fn kind_id(&self) -> &'static str {
        match self {
            Primitive::Line(_) => "line",
            Primitive::Rect(_) => "rect",
            Primitive::Poly(_) => "poly",
            Primitive::Ellipse(_) => "ellipse",
            Primitive::Bezier(_) => "bezier",
            Primitive::Text(_) => "text",
            Primitive::Pin(_) => "pin",
            Primitive::Connection(_) => "connection",
            Primitive::PcbTrack(_) => "track",
            Primitive::PcbPad(_) => "pad",
            Primitive::PcbBoard(_) => "board",
            Primitive::Component(_) => "component",
        }
    }
}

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
    pub fn text(t: Text) -> Self {
        Self::Text(t)
    }
    pub fn pin(pos: Point, layer: LayerId) -> Self {
        Self::Pin(Pin {
            pos,
            layer,
            instance_name: String::new(),
        })
    }
    pub fn connection(pos: Point, layer: LayerId) -> Self {
        Self::Connection(Connection { pos, layer })
    }
    pub fn pcb_track(a: Point, b: Point, width: i32, layer: LayerId) -> Self {
        Self::PcbTrack(PcbTrack { a, b, width, layer })
    }
    pub fn pcb_pad(pad: PcbPad) -> Self {
        Self::PcbPad(pad)
    }
    pub fn pcb_board(a: Point, b: Point, filled: bool, layer: LayerId) -> Self {
        Self::PcbBoard(PcbBoard {
            a,
            b,
            filled,
            layer,
        })
    }
    pub fn component_ref(m: ComponentRef) -> Self {
        Self::Component(m)
    }

    pub fn is_component(&self) -> bool {
        matches!(self, Self::Component(_))
    }

    /// Classic FidoCAD instance: expanded primitives keep definition layers.
    pub fn uses_component_layers(&self) -> bool {
        matches!(self, Self::Component(c) if c.use_component_layers)
    }

    /// Layer this object belongs to for assign/delete/count, if any.
    pub fn assigned_layer(&self) -> Option<LayerId> {
        if self.uses_component_layers() {
            None
        } else {
            Some(self.layer())
        }
    }

    pub fn layer(&self) -> LayerId {
        dispatch_primitive!(self, |p| p.layer())
    }

    pub fn set_layer(&mut self, l: LayerId) {
        dispatch_primitive!(self, |p| p.set_layer(l));
    }

    pub fn transform(&mut self, f: impl Fn(Point) -> Point + Copy) {
        dispatch_primitive!(self, |p| p.transform_points(f));
    }

    pub fn apply_transform(&mut self, xf: Transform) {
        self.transform(|p| xf.apply(p, COMPONENT_ORIGIN));
        if let Self::Component(m) = self {
            m.rotations = (m.rotations + xf.rotations) % 4;
            if xf.mirrored {
                m.mirrored = !m.mirrored;
            }
        }
        if let Self::Text(t) = self {
            // MapCoordinates `rotations` is clockwise 90° steps. `rotate_at` is
            // CCW (`rotate90_cw`) and adds +90° to `Text.angle`; one CW step is
            // three CCW steps, so subtract 90° per stored rotation.
            t.angle = (t.angle - 90 * i32::from(xf.rotations)).rem_euclid(360);
            if xf.mirrored {
                t.style ^= STYLE_MIRRORED;
            }
        }
        if let Self::PcbPad(pad) = self {
            if xf.rotations % 2 == 1 {
                std::mem::swap(&mut pad.dx, &mut pad.dy);
            }
        }
    }

    pub fn aabb(&self) -> crate::geom::Aabb {
        dispatch_primitive!(self, |p| p.aabb())
    }

    /// Box a marquee must enclose: like [`Self::aabb`], but tight on text.
    pub fn selection_aabb(&self) -> crate::geom::Aabb {
        match self {
            Self::Text(t) => t.ink_aabb(),
            _ => self.aabb(),
        }
    }

    pub fn control_points(&self) -> Vec<Point> {
        dispatch_primitive!(self, |p| p.control_points())
    }

    pub fn set_control_point(&mut self, index: usize, p: Point) {
        dispatch_primitive!(self, |s| s.set_control_point(index, p));
    }

    pub fn body_hit(&self, pt: Point, tol2: f64) -> bool {
        self.body_hit_xy(pt.x as f64, pt.y as f64, tol2)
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

    /// Last segment of an MC name (`project.Rif70` → `Rif70`, `045` → `045`).
    pub(crate) fn mc_id(name: &str) -> &str {
        name.rsplit_once('.')
            .map(|(_, rest)| rest)
            .filter(|s| !s.is_empty())
            .unwrap_or(name)
    }

    /// FidoCAD opcode (`PA`, `PL`, `LI`, …).
    pub fn opcode(&self) -> &'static str {
        match self {
            Primitive::Line(_) => "LI",
            Primitive::Rect(r) => {
                if r.filled {
                    "RP"
                } else {
                    "RV"
                }
            }
            Primitive::Poly(p) => {
                if p.filled {
                    "PP"
                } else {
                    "PV"
                }
            }
            Primitive::Ellipse(e) => {
                if e.filled {
                    "EP"
                } else {
                    "EV"
                }
            }
            Primitive::Bezier(_) => "BE",
            Primitive::Text(t) => {
                if t.simple {
                    "TE"
                } else {
                    "TY"
                }
            }
            Primitive::Pin(_) => "PN",
            Primitive::Connection(_) => "SA",
            Primitive::PcbTrack(_) => "PL",
            Primitive::PcbPad(_) => "PA",
            Primitive::PcbBoard(b) => {
                if b.filled {
                    "BP"
                } else {
                    "BV"
                }
            }
            Primitive::Component(_) => "MC",
        }
    }

    /// Component instances, pads and pins can have a name.
    pub fn is_nameable(&self) -> bool {
        matches!(
            self,
            Primitive::Component(_) | Primitive::PcbPad(_) | Primitive::Pin(_)
        )
    }

    /// Name the user gave this object: only component instances, pads and pins have one.
    pub fn instance_name(&self) -> Option<&str> {
        match self {
            Primitive::Component(c) => Some(&c.instance_name),
            Primitive::PcbPad(p) => Some(&p.instance_name),
            Primitive::Pin(p) => Some(&p.instance_name),
            _ => None,
        }
        .map(String::as_str)
        .filter(|s| !s.is_empty())
    }

    /// Returns `false` for objects that cannot be named.
    pub fn set_instance_name(&mut self, name: &str) -> bool {
        let slot = match self {
            Primitive::Component(c) => &mut c.instance_name,
            Primitive::PcbPad(p) => &mut p.instance_name,
            Primitive::Pin(p) => &mut p.instance_name,
            _ => return false,
        };
        *slot = clean_instance_name(name);
        true
    }

    /// Status-bar label: opcode, plus the MC id for components (`MC 050`).
    pub fn hover_label(&self) -> String {
        match self {
            Primitive::Component(c) => format!("MC {}", Self::mc_id(&c.name)),
            other => other.opcode().to_string(),
        }
    }
}
