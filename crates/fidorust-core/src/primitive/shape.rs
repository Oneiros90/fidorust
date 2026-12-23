//! What every primitive knows about itself: geometry, hit-testing and properties.

use crate::geom::{Aabb, Point};
use crate::properties::{PropField, PropFieldValue};

pub trait Shape {
    fn aabb(&self) -> Aabb;

    /// Points the user can drag, in the order they are written to the file.
    fn control_points(&self) -> Vec<Point>;

    /// Visit the points of [`Self::control_points`], in the same order.
    fn for_each_point_mut(&mut self, f: impl FnMut(&mut Point));

    /// True when `(x, y)` is on the primitive, or closer than the square root of `tol2`.
    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool;

    /// Drawn ink at `(x, y)`: fill, stroke, or copper; not click-slop or holes.
    fn opaque_at(&self, x: f64, y: f64, stroke_w: f64) -> bool {
        let r = (stroke_w * 0.5).max(0.0);
        self.body_hit(x, y, r * r)
    }

    /// Draw batch within a layer. Must match GPU `draw_layer`: fills (0), then line instances
    /// (1), then circle instances (2). Oval pads and junctions are circles, so they sit on top
    /// of tracks and fills on the same layer.
    fn paint_order(&self) -> u8 {
        0
    }

    /// Fields of the properties dialog, in order. The layer is common to every primitive.
    fn prop_fields(&self) -> &'static [PropField] {
        &[]
    }

    fn read_prop(&self, _field: PropField) -> Option<PropFieldValue> {
        None
    }

    /// False when the primitive has no such field, or `value` is not one for it.
    fn apply_prop(&mut self, _field: PropField, _value: &PropFieldValue) -> bool {
        false
    }
}

/// Properties of the shapes that have a fill flag and nothing else.
macro_rules! filled_props {
    () => {
        fn prop_fields(&self) -> &'static [PropField] {
            &[PropField::Filled]
        }

        fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
            (field == PropField::Filled).then(|| self.filled.into())
        }

        fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
            match (field, value) {
                (PropField::Filled, PropFieldValue::Bool { value }) => {
                    self.filled = *value;
                    true
                }
                _ => false,
            }
        }
    };
}
pub(super) use filled_props;
