//! Line segment.

use super::Shape;
use crate::geom::{dist_point_xy_segment_sq, Aabb, Point};
use crate::layers::LayerId;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub a: Point,
    pub b: Point,
    pub layer: LayerId,
}

impl Shape for Line {
    fn aabb(&self) -> Aabb {
        Aabb::from_points([self.a, self.b])
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.a, self.b]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.a);
        f(&mut self.b);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        dist_point_xy_segment_sq(x, y, self.a, self.b) <= tol2
    }

    fn paint_order(&self) -> u8 {
        1
    }
}
