//! PCB pad (FidoCAD `PA`).

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::Shape;
use crate::consts::PAD_SIZE;
use crate::geom::{Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

/// Shape of the copper. The number is the one written to the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PadStyle {
    Oval = 0,
    Rectangular = 1,
    RoundedRect = 2,
}

impl PadStyle {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Rectangular,
            2 => Self::RoundedRect,
            _ => Self::Oval,
        }
    }
}

/// Name in the properties dialog.
impl fmt::Display for PadStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Oval => "Round",
            Self::Rectangular => "Square",
            Self::RoundedRect => "SquareRounded",
        })
    }
}

impl FromStr for PadStyle {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [Self::Oval, Self::Rectangular, Self::RoundedRect]
            .into_iter()
            .find(|style| style.to_string() == s)
            .ok_or(())
    }
}

/// Which board faces may bring a track to a pad. `Both` is the default, so classic files stay
/// solder-side routes. The number is the one written to the file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PadAccess {
    #[default]
    Both = 0,
    Solder = 1,
    Component = 2,
}

impl PadAccess {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Solder,
            2 => Self::Component,
            _ => Self::Both,
        }
    }

    /// `0` is the solder face, `1` the component face.
    pub fn allows(self, face: u8) -> bool {
        match self {
            Self::Both => true,
            Self::Solder => face == 0,
            Self::Component => face == 1,
        }
    }
}

/// Name in the properties dialog.
impl fmt::Display for PadAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Both => "Both",
            Self::Solder => "Solder",
            Self::Component => "Component",
        })
    }
}

impl FromStr for PadAccess {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [Self::Both, Self::Solder, Self::Component]
            .into_iter()
            .find(|access| access.to_string() == s)
            .ok_or(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PcbPad {
    pub pos: Point,
    pub dx: i32,
    pub dy: i32,
    pub hole: i32,
    pub style: PadStyle,
    pub layer: LayerId,
    pub access: PadAccess,
    /// Ties this pad to its label (see [`crate::labels`]).
    pub label_id: Option<u32>,
}

impl PcbPad {
    fn in_copper(&self, x: f64, y: f64, tol: f64) -> bool {
        let dx = x - f64::from(self.pos.x);
        let dy = y - f64::from(self.pos.y);
        let hx = f64::from(self.dx) / 2.0 + tol;
        let hy = f64::from(self.dy) / 2.0 + tol;
        match self.style {
            PadStyle::Oval => {
                let nx = dx / hx.max(0.5);
                let ny = dy / hy.max(0.5);
                nx * nx + ny * ny <= 1.0
            }
            PadStyle::Rectangular | PadStyle::RoundedRect => dx.abs() <= hx && dy.abs() <= hy,
        }
    }

    fn in_hole(&self, x: f64, y: f64) -> bool {
        let r = f64::from(self.hole) / 2.0;
        r > 0.0 && self.pos.dist_sq_xy(x, y) <= r * r
    }
}

impl Shape for PcbPad {
    fn aabb(&self) -> Aabb {
        Aabb::around(self.pos, Point::new(self.dx / 2, self.dy / 2))
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.pos);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        self.in_copper(x, y, tol2.sqrt())
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.in_copper(x, y, 0.0) && !self.in_hole(x, y)
    }

    fn paint_order(&self) -> u8 {
        match self.style {
            PadStyle::Oval => 2,
            PadStyle::Rectangular | PadStyle::RoundedRect => 0,
        }
    }

    fn prop_fields(&self) -> &'static [PropField] {
        &[
            PropField::SizeX,
            PropField::SizeY,
            PropField::IntDiam,
            PropField::PadStyle,
            PropField::PadReach,
        ]
    }

    fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
        Some(match field {
            PropField::SizeX => self.dx.into(),
            PropField::SizeY => self.dy.into(),
            PropField::IntDiam => self.hole.into(),
            PropField::PadStyle => PropFieldValue::PadStyle {
                value: self.style.to_string(),
            },
            PropField::PadReach => PropFieldValue::PadReach {
                value: self.access.to_string(),
            },
            _ => return None,
        })
    }

    fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::SizeX, PropFieldValue::Int { value }) => self.dx = PAD_SIZE.clamp(*value),
            (PropField::SizeY, PropFieldValue::Int { value }) => self.dy = PAD_SIZE.clamp(*value),
            (PropField::IntDiam, PropFieldValue::Int { value }) => {
                self.hole = PAD_SIZE.clamp(*value);
            }
            (PropField::PadStyle, PropFieldValue::PadStyle { value }) => match value.parse() {
                Ok(style) => self.style = style,
                Err(()) => return false,
            },
            (PropField::PadReach, PropFieldValue::PadReach { value }) => match value.parse() {
                Ok(access) => self.access = access,
                Err(()) => return false,
            },
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_numbers_roundtrip() {
        for style in [PadStyle::Oval, PadStyle::Rectangular, PadStyle::RoundedRect] {
            assert_eq!(PadStyle::from_i32(style as i32), style);
            assert_eq!(style.to_string().parse(), Ok(style));
        }
        for access in [PadAccess::Both, PadAccess::Solder, PadAccess::Component] {
            assert_eq!(PadAccess::from_i32(access as i32), access);
            assert_eq!(access.to_string().parse(), Ok(access));
        }
        assert!("Triangle".parse::<PadStyle>().is_err());
        assert!("Nowhere".parse::<PadAccess>().is_err());
    }
}
