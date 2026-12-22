//! Non-serialized overlay: dashed lines from objects to the labels that name them.

use fidorust_core::geom::Aabb;
use fidorust_core::LabelLine;

use crate::scene::Scene;
use crate::theme::Rgb;

const STROKE_PX: f32 = 2.0;
const DASH_PX: f32 = 8.0;
const GAP_PX: f32 = 6.0;

pub(crate) fn add_label_lines(
    scene: &mut Scene,
    lines: &[LabelLine],
    zoom: f32,
    view: Option<&Aabb>,
) {
    let z = zoom.max(0.01);
    for line in lines {
        add_dashed(scene, line, z, view);
    }
}

fn add_dashed(scene: &mut Scene, line: &LabelLine, zoom: f32, view: Option<&Aabb>) {
    let (ax, ay) = line.object;
    let (dx, dy) = (line.label.0 - ax, line.label.1 - ay);
    let len = dx.hypot(dy);
    if len < 0.001 {
        return;
    }
    let (dash, step) = (DASH_PX / zoom, (DASH_PX + GAP_PX) / zoom);
    let Some((from, to)) = visible_part((ax, ay), (dx, dy), view) else {
        return;
    };
    let rgb = Rgb::LABEL_LINE.rgba(1.0);
    // Dashes are counted from the object, so they stay still while the view moves.
    let first = (from * len / step).floor() as u32;
    let last = (to * len / step).ceil() as u32;
    for i in first..last {
        let start = i as f32 * step;
        let (t0, t1) = (start / len, ((start + dash) / len).min(1.0));
        if t0 >= t1 {
            break;
        }
        scene.push_line_f(
            ax + dx * t0,
            ay + dy * t0,
            ax + dx * t1,
            ay + dy * t1,
            STROKE_PX / zoom,
            rgb,
            false,
        );
    }
}

/// Part of the segment `a` + t·`d` inside `view`, as a range of t.
fn visible_part(a: (f32, f32), d: (f32, f32), view: Option<&Aabb>) -> Option<(f32, f32)> {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    if let Some(v) = view {
        for (a, d, min, max) in [
            (a.0, d.0, v.min.x as f32, v.max.x as f32),
            (a.1, d.1, v.min.y as f32, v.max.y as f32),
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
