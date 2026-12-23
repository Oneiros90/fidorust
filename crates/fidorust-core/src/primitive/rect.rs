//! Axis-aligned rectangle.

use super::shape::filled_props;
use super::Shape;
use crate::geom::{Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

#[derive(Clone, Debug, PartialEq)]
pub struct Rect {
    pub a: Point,
    pub b: Point,
    pub filled: bool,
    pub layer: LayerId,
}

/// PCB board outline: a rectangle that the autorouter keeps in.
pub type PcbBoard = Rect;

impl Shape for Rect {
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
        let Aabb { min, max } = self.aabb();
        let (min_x, min_y) = (f64::from(min.x), f64::from(min.y));
        let (max_x, max_y) = (f64::from(max.x), f64::from(max.y));
        let tol = tol2.sqrt();
        let inside_x = x >= min_x - tol && x <= max_x + tol;
        let inside_y = y >= min_y - tol && y <= max_y + tol;
        let on_edge = |v: f64, min: f64, max: f64| (v - min).abs() <= tol || (v - max).abs() <= tol;
        inside_x
            && inside_y
            && (self.filled || on_edge(x, min_x, max_x) || on_edge(y, min_y, max_y))
    }

    fn paint_order(&self) -> u8 {
        u8::from(!self.filled)
    }

    filled_props!();
}
