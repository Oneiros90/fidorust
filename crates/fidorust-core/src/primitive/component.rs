//! Component instance (FidoCAD `MC` line).

use super::{Primitive, Shape};
use crate::consts::COMPONENT_HIT_R2;
use crate::geom::{Aabb, Point, Transform};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

/// The artwork is expanded at draw and hit time.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentRef {
    pub pos: Point,
    /// Clockwise quarter turns, from 0 to 3.
    pub rotations: u8,
    pub mirrored: bool,
    pub name: String,
    pub standard: bool,
    pub layer: LayerId,
    /// When true, expanded primitives keep the layers stored in the definition
    /// (classic FidoCAD). When false, the instance is painted onto [`Self::layer`].
    pub use_component_layers: bool,
    /// Ties this instance to its label (see [`crate::labels`]).
    pub label_id: Option<u32>,
}

impl ComponentRef {
    /// An upright instance with the layers of its definition.
    pub fn new(name: impl Into<String>, pos: Point) -> Self {
        Self {
            pos,
            rotations: 0,
            mirrored: false,
            name: name.into(),
            standard: false,
            layer: LayerId(0),
            use_component_layers: true,
            label_id: None,
        }
    }

    pub fn transform(&self) -> Transform {
        Transform {
            origin: self.pos,
            rotations: self.rotations,
            mirrored: self.mirrored,
        }
    }
}

/// Geometry of the insertion point alone: the artwork needs the libraries.
impl Shape for ComponentRef {
    fn aabb(&self) -> Aabb {
        Aabb::around(self.pos, Point::new(10, 10))
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.pos);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        self.pos.dist_sq_xy(x, y) <= COMPONENT_HIT_R2.max(tol2)
    }

    fn prop_fields(&self) -> &'static [PropField] {
        &[PropField::UseComponentLayers]
    }

    fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
        (field == PropField::UseComponentLayers).then(|| self.use_component_layers.into())
    }

    fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::UseComponentLayers, PropFieldValue::Bool { value }) => {
                let before = std::mem::replace(&mut self.use_component_layers, *value);
                before != *value
            }
            _ => false,
        }
    }
}

/// Last segment of an `MC` name (`project.Rif70` → `Rif70`, `045` → `045`).
pub(crate) fn macro_code(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((_, code)) if !code.is_empty() => code,
        _ => name,
    }
}

/// Name of every component in `prims`, as written in its `MC` line.
pub fn component_names(prims: &[Primitive]) -> impl Iterator<Item = &str> {
    prims.iter().filter_map(|p| match p {
        Primitive::Component(c) => Some(c.name.as_str()),
        _ => None,
    })
}
