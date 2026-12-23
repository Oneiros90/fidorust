//! PCB copper track.

use super::Shape;
use crate::consts::TRACK_WIDTH;
use crate::geom::{dist_point_xy_segment_sq, Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

#[derive(Clone, Debug, PartialEq)]
pub struct PcbTrack {
    pub a: Point,
    pub b: Point,
    pub width: i32,
    pub layer: LayerId,
}

impl Shape for PcbTrack {
    fn aabb(&self) -> Aabb {
        Aabb::from_points([self.a, self.b]).expand((self.width / 2).max(1))
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.a, self.b]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.a);
        f(&mut self.b);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let r = (f64::from(self.width) / 2.0).max(0.0) + tol2.sqrt();
        dist_point_xy_segment_sq(x, y, self.a, self.b) <= r * r
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.body_hit(x, y, 0.0)
    }

    fn prop_fields(&self) -> &'static [PropField] {
        &[PropField::Thickness]
    }

    fn read_prop(&self, field: PropField) -> Option<PropFieldValue> {
        (field == PropField::Thickness).then(|| self.width.into())
    }

    fn apply_prop(&mut self, field: PropField, value: &PropFieldValue) -> bool {
        match (field, value) {
            (PropField::Thickness, PropFieldValue::Int { value }) => {
                self.width = TRACK_WIDTH.clamp(*value);
                true
            }
            _ => false,
        }
    }
}
