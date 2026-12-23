//! Integer logical coordinates. One unit (LU) is 127 µm (200 dpi), matching FidoCAD 0.96.

/// 0.96 `DEFAULT_MICRON_PER_LU`.
pub const MICRON_PER_LU: i32 = 127;

pub fn lu_to_mm(lu: i32) -> f64 {
    f64::from(lu) * f64::from(MICRON_PER_LU) / 1000.0
}

/// The y axis points down, as on the screen. Points sort by column, then from the top.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const ZERO: Self = Self::new(0, 0);

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Quarter turn around `origin`, counterclockwise on the screen.
    pub fn rotated_ccw(self, origin: Self) -> Self {
        let d = self - origin;
        Self::new(origin.x + d.y, origin.y - d.x)
    }

    /// Mirror across the vertical line at `axis_x` (original `Swap`).
    pub fn mirrored(self, axis_x: i32) -> Self {
        Self::new(2 * axis_x - self.x, self.y)
    }

    pub fn dist_sq(self, other: Self) -> i64 {
        let dx = i64::from(self.x - other.x);
        let dy = i64::from(self.y - other.y);
        dx * dx + dy * dy
    }

    pub fn dist_sq_xy(self, x: f64, y: f64) -> f64 {
        let dx = f64::from(self.x) - x;
        let dy = f64::from(self.y) - y;
        dx * dx + dy * dy
    }
}

/// Position on the sheet, unrounded: hit-testing needs the fractions of a unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPos {
    pub x: f64,
    pub y: f64,
}

impl WorldPos {
    /// Nearest point.
    pub fn rounded(self) -> Point {
        Point::new(self.x.round() as i32, self.y.round() as i32)
    }
}

impl From<Point> for WorldPos {
    fn from(p: Point) -> Self {
        Self {
            x: f64::from(p.x),
            y: f64::from(p.y),
        }
    }
}

impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aabb {
    pub min: Point,
    pub max: Point,
}

impl Aabb {
    pub fn empty() -> Self {
        Self {
            min: Point::new(i32::MAX, i32::MAX),
            max: Point::new(i32::MIN, i32::MIN),
        }
    }

    pub fn from_points(pts: impl IntoIterator<Item = Point>) -> Self {
        let mut bb = Self::empty();
        for p in pts {
            bb.include(p);
        }
        bb
    }

    /// `half` units around `center`.
    pub fn around(center: Point, half: Point) -> Self {
        Self {
            min: center - half,
            max: center + half,
        }
    }

    pub fn include(&mut self, p: Point) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    pub fn include_aabb(&mut self, other: &Aabb) {
        if !other.is_empty() {
            self.include(other.min);
            self.include(other.max);
        }
    }

    pub fn expand(&self, pad: i32) -> Self {
        Self {
            min: Point::new(self.min.x - pad, self.min.y - pad),
            max: Point::new(self.max.x + pad, self.max.y + pad),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y
    }

    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
    }

    pub fn contains(&self, other: &Aabb) -> bool {
        self.min.x <= other.min.x
            && self.min.y <= other.min.y
            && self.max.x >= other.max.x
            && self.max.y >= other.max.y
    }

    pub fn width(&self) -> i32 {
        (self.max.x - self.min.x).max(0)
    }

    pub fn height(&self) -> i32 {
        (self.max.y - self.min.y).max(0)
    }

    /// Middle point, rounded towards the origin.
    pub fn center(&self) -> Point {
        Point::new((self.min.x + self.max.x) / 2, (self.min.y + self.max.y) / 2)
    }
}

/// Where the artwork of a component goes: clockwise quarter turns, then the mirror, then `origin`.
/// The mirror comes last: what is already mirrored turns the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transform {
    pub origin: Point,
    pub rotations: u8,
    pub mirrored: bool,
}

impl Transform {
    pub fn at(origin: Point) -> Self {
        Self {
            origin,
            rotations: 0,
            mirrored: false,
        }
    }

    /// `component_origin` is the point of the artwork that ends up at `origin`.
    pub fn apply(&self, p: Point, component_origin: Point) -> Point {
        let x = i64::from(p.x) - i64::from(component_origin.x);
        let y = i64::from(p.y) - i64::from(component_origin.y);
        let (x, y) = match self.rotations % 4 {
            0 => (x, y),
            1 => (-y, x),
            2 => (-x, -y),
            _ => (y, -x),
        };
        let x = if self.mirrored { -x } else { x };
        let place = |origin: i32, offset: i64| {
            let v = i64::from(origin) + offset;
            v.clamp(i32::MIN.into(), i32::MAX.into()) as i32
        };
        Point::new(place(self.origin.x, x), place(self.origin.y, y))
    }
}

/// An offset turned by an angle, given by its sine and cosine: counterclockwise on the screen.
pub fn turned(x: f32, y: f32, (sin, cos): (f32, f32)) -> (f32, f32) {
    (x * cos + y * sin, -x * sin + y * cos)
}

/// Nearest multiple of `pitch`. Halfway values go away from zero.
pub fn snap(value: i32, pitch: i32) -> i32 {
    if pitch <= 0 {
        return value;
    }
    let (value, pitch) = (i64::from(value), i64::from(pitch));
    let half = pitch / 2 * value.signum();
    ((value + half) / pitch * pitch) as i32
}

pub fn dist_point_segment_sq(p: Point, a: Point, b: Point) -> f64 {
    dist_point_xy_segment_sq(f64::from(p.x), f64::from(p.y), a, b)
}

pub fn dist_point_xy_segment_sq(px: f64, py: f64, a: Point, b: Point) -> f64 {
    let (ax, ay) = (f64::from(a.x), f64::from(a.y));
    let (dx, dy) = (f64::from(b.x) - ax, f64::from(b.y) - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 < 1e-9 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    };
    let (ex, ey) = (px - (ax + t * dx), py - (ay + t * dy));
    ex * ex + ey * ey
}

/// Cubic Bézier sample (original FidoCAD formula).
pub fn bezier_point(p0: Point, p1: Point, p2: Point, p3: Point, t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let b03 = u * u * u;
    let b13 = 3.0 * t * u * u;
    let b23 = 3.0 * t * t * u;
    let b33 = t * t * t;
    let blend = |a: i32, b: i32, c: i32, d: i32| {
        a as f32 * b03 + b as f32 * b13 + c as f32 * b23 + d as f32 * b33
    };
    (blend(p0.x, p1.x, p2.x, p3.x), blend(p0.y, p1.y, p2.y, p3.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_goes_to_the_nearest_multiple() {
        let snapped = [-8, -7, -3, -2, 0, 2, 3, 7, 8].map(|v| snap(v, 5));
        assert_eq!(snapped, [-10, -5, -5, 0, 0, 0, 5, 5, 10]);
        assert_eq!([-1, 1].map(|v| snap(v, 2)), [-2, 2]);
        assert_eq!(snap(7, 0), 7);
        assert_eq!(snap(i32::MAX, 1), i32::MAX);
    }

    #[test]
    fn transform_turns_then_mirrors() {
        let place = |rotations, mirrored| {
            let origin = Point::new(10, 20);
            let xf = Transform {
                origin,
                rotations,
                mirrored,
            };
            let p = xf.apply(Point::new(103, 101), Point::new(100, 100)) - origin;
            (p.x, p.y)
        };
        let plain = [0, 1, 2, 3].map(|r| place(r, false));
        assert_eq!(plain, [(3, 1), (-1, 3), (-3, -1), (1, -3)]);
        let mirrored = [0, 1, 2, 3].map(|r| place(r, true));
        assert_eq!(mirrored, [(-3, 1), (1, 3), (3, -1), (-1, -3)]);
    }

    #[test]
    fn transform_saturates() {
        let p = Transform::at(Point::new(i32::MAX, 0));
        let p = p.apply(Point::new(i32::MAX, i32::MIN), Point::new(0, 100));
        assert_eq!(p, Point::new(i32::MAX, i32::MIN));
    }

    #[test]
    fn distance_from_a_segment() {
        let (a, b) = (Point::new(0, 0), Point::new(10, 0));
        assert_eq!(dist_point_segment_sq(Point::new(5, 3), a, b), 9.0);
        assert_eq!(dist_point_segment_sq(Point::new(13, 4), a, b), 25.0);
        assert_eq!(dist_point_segment_sq(Point::new(3, 4), a, a), 25.0);
    }

    #[test]
    fn boxes() {
        let mut bb = Aabb::empty();
        assert!(bb.is_empty());
        bb.include_aabb(&Aabb::empty());
        assert!(bb.is_empty());
        bb.include_aabb(&Aabb::around(Point::new(5, 5), Point::new(2, 1)));
        assert_eq!((bb.width(), bb.height()), (4, 2));
        assert_eq!(bb.center(), Point::new(5, 5));
        assert!(bb.expand(1).contains(&bb) && !bb.contains(&bb.expand(1)));
        assert!(bb.intersects(&bb.expand(-1)));
    }
}
