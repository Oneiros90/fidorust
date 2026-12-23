//! Electrical junction / connection dot.

use super::Shape;
use crate::consts::CONNECTION_RADIUS;
use crate::geom::{Aabb, Point};
use crate::layers::LayerId;

#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    pub pos: Point,
    pub layer: LayerId,
}

impl Shape for Connection {
    fn aabb(&self) -> Aabb {
        Aabb::around(self.pos, Point::new(2, 2))
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.pos]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.pos);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        let r = CONNECTION_RADIUS + tol2.sqrt();
        self.pos.dist_sq_xy(x, y) <= r * r
    }

    fn opaque_at(&self, x: f64, y: f64, _stroke_w: f64) -> bool {
        self.body_hit(x, y, 0.0)
    }

    fn paint_order(&self) -> u8 {
        2
    }
}
