//! What is being drawn, before its last click.

use fidorust_core::{Editor, Point, Primitive, Tool};

use crate::scene::{Paint, Scene};
use crate::shapes::xy;
use crate::theme::Rgba;

/// First and last point of the draft; the pointer stands for a last point still to come.
pub(crate) fn draft_span(ed: &Editor) -> Option<(Point, Point)> {
    let (&first, rest) = ed.draft_points().split_first()?;
    let last = rest.last().copied().or(ed.hover())?;
    (first != last).then_some((first, last))
}

pub(crate) fn add_draft(scene: &mut Scene, ed: &Editor, color: Rgba) {
    let defaults = &ed.doc().defaults;
    let paint_as = |hundredths: i32| Paint {
        color,
        stroke: hundredths as f32 / 100.0,
    };
    match ed.draft_tool() {
        // Drawn above the sheet with the other rulers.
        None | Some(Tool::Ruler) => {}
        Some(Tool::Poly) => {
            add_open_shape(scene, ed, paint_as(defaults.poly.stroke_hundredths));
        }
        Some(Tool::Bezier) => {
            add_open_shape(scene, ed, paint_as(defaults.bezier_stroke_hundredths));
        }
        Some(tool) => {
            let Some((a, b)) = draft_span(ed) else {
                return;
            };
            let (filled, layer) = (ed.filled(), ed.layer());
            let p = match tool {
                Tool::Ellipse => Primitive::ellipse(a, b, filled, layer),
                Tool::Rect => Primitive::rect(a, b, filled, layer),
                Tool::PcbBoard => Primitive::pcb_board(a, b, filled, layer),
                _ => Primitive::line(a, b, layer),
            };
            let stroke = defaults.stroke_width_for(&p);
            scene.primitive(&p, Paint { color, stroke });
        }
    }
}

/// The points so far, and a segment to the pointer.
fn add_open_shape(scene: &mut Scene, ed: &Editor, paint: Paint) {
    let points = ed.draft_points();
    scene.open_polyline(points, paint);
    if let (Some(&last), Some(pointer)) = (points.last(), ed.hover()) {
        if last != pointer {
            scene.line(xy(last), xy(pointer), paint);
        }
    }
}
