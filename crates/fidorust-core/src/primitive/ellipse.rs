//! Axis-aligned ellipse.

use super::shape::filled_props;
use super::Shape;
use crate::geom::{Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

/// The ellipse inscribed in the rectangle from `a` to `b`.
#[derive(Clone, Debug, PartialEq)]
pub struct Ellipse {
    pub a: Point,
    pub b: Point,
    pub filled: bool,
    pub layer: LayerId,
}

impl Shape for Ellipse {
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
        let cx = f64::from(self.a.x + self.b.x) / 2.0;
        let cy = f64::from(self.a.y + self.b.y) / 2.0;
        let rx = (f64::from((self.a.x - self.b.x).abs()) / 2.0).max(1.0);
        let ry = (f64::from((self.a.y - self.b.y).abs()) / 2.0).max(1.0);
        let nx = (x - cx) / rx;
        let ny = (y - cy) / ry;
        let d = nx * nx + ny * ny;
        let tol = tol2.sqrt() / rx.min(ry);
        let inner = (1.0 - tol).max(0.0);
        d <= (1.0 + tol) * (1.0 + tol) && (self.filled || d >= inner * inner)
    }

    fn paint_order(&self) -> u8 {
        2
    }

    filled_props!();
}
