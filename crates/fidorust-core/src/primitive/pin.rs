//! Pin: a small dot that marks a point.

use super::Shape;
use crate::consts::PIN_RADIUS;
use crate::geom::{Aabb, Point};
use crate::layers::LayerId;

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub pos: Point,
    pub layer: LayerId,
    /// Ties this pin to its label (see [`crate::labels`]).
    pub label_id: Option<u32>,
}

impl Shape for Pin {
    fn aabb(&self) -> Aabb {
        Aabb::around(self.pos, Point::new(1, 1))
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.pos);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let r = PIN_RADIUS + tol2.sqrt();
        self.pos.dist_sq_xy(x, y) <= r * r
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.body_hit(x, y, 0.0)
    }

    fn paint_order(&self) -> u8 {
        2
    }
}
