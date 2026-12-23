//! Dashed lines from objects to the labels that name them. Not saved.
//!
//! Dashes are fills, not line instances: the line shader keeps a minimum width in drawing
//! units and extends both caps by it, which closes the gaps when zoomed in.

use fidorust_core::{Aabb, LabelLine};

use crate::scene::Scene;
use crate::theme::LABEL_LINE;

const STROKE_PX: f32 = 2.5;
const DASH_PX: f32 = 9.0;
const GAP_PX: f32 = 5.0;

pub(crate) fn add_label_lines(
    scene: &mut Scene,
    lines: &[LabelLine],
    zoom: f32,
    area: Option<&Aabb>,
) {
    let zoom = zoom.max(0.01);
    for line in lines {
        add_dashed(scene, line, zoom, area);
    }
}

fn add_dashed(scene: &mut Scene, line: &LabelLine, zoom: f32, area: Option<&Aabb>) {
    let (ax, ay) = line.object;
    let (dx, dy) = (line.label.0 - ax, line.label.1 - ay);
    let len = dx.hypot(dy);
    if len < 0.001 {
        return;
    }
    let Some((from, to)) = visible_part((ax, ay), (dx, dy), area) else {
        return;
    };
    let (dash, step) = (DASH_PX / zoom, (DASH_PX + GAP_PX) / zoom);
    let half = STROKE_PX * 0.5 / zoom;
    let (nx, ny) = (-dy / len * half, dx / len * half);
    // Dashes are counted from the object, so they stay still while the view moves.
    let first = (from * len / step).floor() as u32;
    let last = (to * len / step).ceil() as u32;
    for i in first..last {
        let start = i as f32 * step;
        let (t0, t1) = (start / len, ((start + dash) / len).min(1.0));
        if t0 >= t1 {
            break;
        }
        let (x0, y0) = (ax + dx * t0, ay + dy * t0);
        let (x1, y1) = (ax + dx * t1, ay + dy * t1);
        let corners = [
            [x0 + nx, y0 + ny],
            [x1 + nx, y1 + ny],
            [x1 - nx, y1 - ny],
            [x0 - nx, y0 - ny],
        ];
        scene.fill_quad(corners, LABEL_LINE);
    }
}

/// Part of the segment `a` + t·`d` inside `area`, as a range of t.
fn visible_part(a: (f32, f32), d: (f32, f32), area: Option<&Aabb>) -> Option<(f32, f32)> {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    if let Some(area) = area {
        for (a, d, min, max) in [
            (a.0, d.0, area.min.x as f32, area.max.x as f32),
            (a.1, d.1, area.min.y as f32, area.max.y as f32),
        ] {
            if d == 0.0 {
                if a < min || a > max {
                    return None;
                }
                continue;
            }
            let (t0, t1) = ((min - a) / d, (max - a) / d);
            from = from.max(t0.min(t1));
            to = to.min(t0.max(t1));
        }
    }
    (from < to).then_some((from, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fidorust_core::Point;

    #[test]
    fn only_the_part_in_view_is_drawn() {
        let area = Aabb {
            min: Point::new(0, 0),
            max: Point::new(10, 10),
        };
        let part = |a, d| visible_part(a, d, Some(&area));
        assert_eq!(part((-10.0, 5.0), (40.0, 0.0)), Some((0.25, 0.5)));
        assert_eq!(part((2.0, 2.0), (4.0, 4.0)), Some((0.0, 1.0)));
        assert_eq!(part((5.0, 20.0), (5.0, 0.0)), None);
        assert_eq!(part((20.0, 0.0), (0.0, 5.0)), None);
        assert_eq!(
            visible_part((20.0, 0.0), (0.0, 5.0), None),
            Some((0.0, 1.0))
        );
    }
}
