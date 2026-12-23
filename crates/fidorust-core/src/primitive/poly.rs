//! Polyline / filled polygon.

use super::shape::filled_props;
use super::Shape;
use crate::geom::{dist_point_xy_segment_sq, Aabb, Point};
use crate::layers::LayerId;
use crate::properties::{PropField, PropFieldValue};

#[derive(Clone, Debug, PartialEq)]
pub struct Poly {
    pub pts: Vec<Point>,
    pub filled: bool,
    pub layer: LayerId,
}

impl Poly {
    /// Each side with its two ends, the closing one included.
    fn sides(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        let next = self.pts.iter().cycle().skip(1);
        self.pts.iter().copied().zip(next.copied())
    }

    /// Even-odd rule.
    fn contains(&self, x: f64, y: f64) -> bool {
        let crossings = self.sides().filter(|&(q, p)| {
            let (px, py) = (f64::from(p.x), f64::from(p.y));
            let (qx, qy) = (f64::from(q.x), f64::from(q.y));
            ((py > y) != (qy > y)) && (x < (qx - px) * (y - py) / (qy - py) + px)
        });
        crossings.count() % 2 == 1
    }
}

impl Shape for Poly {
    fn aabb(&self) -> Aabb {
        Aabb::from_points(self.pts.iter().copied())
    }

    fn control_points(&self) -> Vec<Point> {
        self.pts.clone()
    }

    fn for_each_point_mut(&mut self, f: impl FnMut(&mut Point)) {
        self.pts.iter_mut().for_each(f);
    }

    fn body_hit(&self, x: f64, y: f64, tol2: f64) -> bool {
        if self.pts.len() < 2 {
            false
        } else if self.filled {
            self.contains(x, y)
        } else {
            self.sides()
                .any(|(a, b)| dist_point_xy_segment_sq(x, y, a, b) <= tol2)
        }
    }

    fn paint_order(&self) -> u8 {
        u8::from(!self.filled)
    }

    filled_props!();
}
