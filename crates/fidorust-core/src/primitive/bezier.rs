//! Cubic Bézier curve.

use super::{Shape, BEZIER_SEGMENTS_HIT};
use crate::geom::{bezier_point, dist_point_xy_segment_sq, Aabb, Point};
use crate::layers::LayerId;

#[derive(Clone, Debug, PartialEq)]
pub struct Bezier {
    pub p0: Point,
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
    pub layer: LayerId,
}

impl Bezier {
    /// Points along the curve, both ends included, rounded to whole units.
    fn samples(&self) -> impl Iterator<Item = Point> + '_ {
        (0..=BEZIER_SEGMENTS_HIT).map(|i| {
            let t = i as f32 / BEZIER_SEGMENTS_HIT as f32;
            let (x, y) = bezier_point(self.p0, self.p1, self.p2, self.p3, t);
            Point::new(x.round() as i32, y.round() as i32)
        })
    }
}

impl Shape for Bezier {
    fn aabb(&self) -> Aabb {
        Aabb::from_points(self.samples())
    }

    fn control_points(&self) -> Vec<Point> {
        vec![self.p0, self.p1, self.p2, self.p3]
    }

    fn for_each_point_mut(&mut self, mut f: impl FnMut(&mut Point)) {
        f(&mut self.p0);
        f(&mut self.p1);
        f(&mut self.p2);
        f(&mut self.p3);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        self.samples()
            .zip(self.samples().skip(1))
            .any(|(a, b)| dist_point_xy_segment_sq(x, y, a, b) <= tol2)
    }

    fn paint_order(&self) -> u8 {
        1
    }
}
