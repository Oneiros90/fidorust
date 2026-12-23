//! Geometry shared by the canvas and the SVG export, and outlines for the tessellator.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use fidorust_core::{PadStyle, PcbPad, Point};
use lyon::math::{point, vector, Point as Pt, Vector};
use lyon::path::path::Builder;
use lyon::path::Path;

use crate::scene::PadHole;

const CORNER_SEGMENTS: u32 = 12;
const CIRCLE_SEGMENTS: u32 = 24;

pub(crate) fn xy(p: Point) -> [f32; 2] {
    [p.x as f32, p.y as f32]
}

/// Centre and radii of the ellipse inscribed in the rectangle with corners `a` and `b`.
pub(crate) fn ellipse_in(a: Point, b: Point) -> ([f32; 2], [f32; 2]) {
    let radius = |a: i32, b: i32| ((a - b).abs() as f32 / 2.0).max(0.5);
    (
        [(a.x + b.x) as f32 / 2.0, (a.y + b.y) as f32 / 2.0],
        [radius(a.x, b.x), radius(a.y, b.y)],
    )
}

pub(crate) fn rect_corners(a: Point, b: Point) -> [Point; 4] {
    [a, Point::new(b.x, a.y), b, Point::new(a.x, b.y)]
}

pub(crate) fn pad_half_size(pad: &PcbPad) -> [f32; 2] {
    [pad.dx as f32 / 2.0, pad.dy as f32 / 2.0]
}

/// Corner radii of a rounded pad.
pub(crate) fn pad_corner(half_size: [f32; 2]) -> [f32; 2] {
    half_size.map(|h| h * 0.5)
}

pub(crate) fn pad_hole(pad: &PcbPad) -> Option<PadHole> {
    (pad.hole > 0).then(|| PadHole {
        center: xy(pad.pos),
        r: pad.hole as f32 / 2.0,
    })
}

/// Points of an elliptical arc after its first one.
fn arc(out: &mut Builder, center: Pt, radii: Vector, start: f32, sweep: f32, segments: u32) {
    for i in 1..=segments {
        let (sin, cos) = (start + sweep * i as f32 / segments as f32).sin_cos();
        out.line_to(center + vector(radii.x * cos, radii.y * sin));
    }
}

/// Outline of a pad that is not oval, with its hole for the even-odd rule.
pub(crate) fn pad_path(pad: &PcbPad) -> Path {
    let [cx, cy] = xy(pad.pos);
    let half = pad_half_size(pad);
    let (x0, x1) = (cx - half[0], cx + half[0]);
    let (y0, y1) = (cy - half[1], cy + half[1]);
    let mut out = Path::builder();
    if pad.style == PadStyle::RoundedRect {
        let [rx, ry] = pad_corner(half);
        out.begin(point(x0 + rx, y0));
        for (side_end, center, start) in [
            ((x1 - rx, y0), (x1 - rx, y0 + ry), -FRAC_PI_2),
            ((x1, y1 - ry), (x1 - rx, y1 - ry), 0.0),
            ((x0 + rx, y1), (x0 + rx, y1 - ry), FRAC_PI_2),
            ((x0, y0 + ry), (x0 + rx, y0 + ry), PI),
        ] {
            out.line_to(side_end.into());
            let radii = vector(rx, ry);
            arc(
                &mut out,
                center.into(),
                radii,
                start,
                FRAC_PI_2,
                CORNER_SEGMENTS,
            );
        }
    } else {
        out.begin(point(x0, y0));
        for corner in [(x1, y0), (x1, y1), (x0, y1)] {
            out.line_to(corner.into());
        }
    }
    out.close();
    if let Some(hole) = pad_hole(pad) {
        out.begin(point(cx + hole.r, cy));
        let radii = vector(hole.r, hole.r);
        arc(&mut out, point(cx, cy), radii, 0.0, -TAU, CIRCLE_SEGMENTS);
        out.close();
    }
    out.build()
}

/// Outline of a stroke with round caps. `None` when it is as long as it is wide: a circle.
pub(crate) fn capsule(a: Point, b: Point, width: f32) -> Option<Path> {
    let (a, b): (Pt, Pt) = (xy(a).into(), xy(b).into());
    let length = (b - a).length();
    if length < 0.001 {
        return None;
    }
    let along = (b - a) / length;
    let across = vector(-along.y, along.x);
    let r = width * 0.5;
    let mut out = Path::builder();
    out.begin(a + across * r);
    for (end, across, along) in [(b, across, along), (a, -across, -along)] {
        out.line_to(end + across * r);
        for i in 1..=CIRCLE_SEGMENTS {
            let (sin, cos) = (PI * i as f32 / CIRCLE_SEGMENTS as f32).sin_cos();
            out.line_to(end + across * r * cos + along * r * sin);
        }
    }
    out.close();
    Some(out.build())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fidorust_core::{Aabb, LayerId, PadAccess};

    fn bounds(path: &Path) -> Aabb {
        let points = path.iter().map(|e| e.from());
        Aabb::from_points(points.map(|p| Point::new(p.x.round() as i32, p.y.round() as i32)))
    }

    fn pad(style: PadStyle, hole: i32) -> PcbPad {
        PcbPad {
            pos: Point::new(100, 50),
            dx: 40,
            dy: 20,
            hole,
            style,
            layer: LayerId(0),
            access: PadAccess::Both,
            label_id: None,
        }
    }

    #[test]
    fn pad_outlines_are_as_big_as_the_pad() {
        for style in [PadStyle::Rectangular, PadStyle::RoundedRect] {
            let b = bounds(&pad_path(&pad(style, 0)));
            assert_eq!((b.min, b.max), (Point::new(80, 40), Point::new(120, 60)));
        }
    }

    #[test]
    fn only_pads_with_a_hole_have_one_in_the_outline() {
        let outlines = |hole| {
            let path = pad_path(&pad(PadStyle::Rectangular, hole));
            path.iter()
                .filter(|e| matches!(e, lyon::path::Event::Begin { .. }))
                .count()
        };
        assert_eq!((outlines(0), outlines(8)), (1, 2));
        assert_eq!(pad_hole(&pad(PadStyle::Oval, 0)), None);
        assert_eq!(pad_hole(&pad(PadStyle::Oval, 9)).unwrap().r, 4.5);
    }

    #[test]
    fn a_capsule_extends_past_both_ends() {
        let b = bounds(&capsule(Point::new(0, 0), Point::new(100, 0), 20.0).unwrap());
        assert_eq!((b.min, b.max), (Point::new(-10, -10), Point::new(110, 10)));
        assert!(capsule(Point::new(5, 5), Point::new(5, 5), 20.0).is_none());
    }

    #[test]
    fn ellipses_never_vanish() {
        let p = Point::new(10, 10);
        assert_eq!(
            ellipse_in(p, Point::new(20, 10)),
            ([15.0, 10.0], [5.0, 0.5])
        );
    }
}
