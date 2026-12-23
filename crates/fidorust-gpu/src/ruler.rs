//! Rulers: segments with a tick at each end and their length. Not saved.

use fidorust_core::geom::turned;
use fidorust_core::geom::MICRON_PER_LU;
use fidorust_core::{Editor, Point, Tool, DEFAULT_FONT};

use crate::draft::draft_span;
use crate::scene::{Paint, Scene};
use crate::shapes::xy;
use crate::theme::Rgba;

const TICK_PX: f32 = 8.0;
const STROKE_PX: f32 = 1.5;
const LABEL_HEIGHT_PX: f32 = 13.0;
const LABEL_ADVANCE_PX: f32 = 8.0;
const LABEL_GAP_PX: f32 = 4.0;

/// Rulers are drawn on the pane in focus only.
pub(crate) fn add_rulers(scene: &mut Scene, ed: &Editor, pane: usize, color: Rgba) {
    if pane != ed.active_pane() {
        return;
    }
    let zoom = ed.zoom().max(0.01);
    let stroke = ed.doc().defaults.line_stroke_width();
    let rulers = Rulers {
        zoom,
        paint: Paint {
            color,
            stroke: stroke.max(STROKE_PX / zoom),
        },
    };
    let being_drawn = draft_span(ed).filter(|_| ed.draft_tool() == Some(Tool::Ruler));
    for (a, b) in ed.ruler_segments().iter().copied().chain(being_drawn) {
        rulers.add(scene, a, b);
    }
}

struct Rulers {
    zoom: f32,
    paint: Paint,
}

impl Rulers {
    fn add(&self, scene: &mut Scene, a: Point, b: Point) {
        let ([ax, ay], [bx, by]) = (xy(a), xy(b));
        let (dx, dy) = (bx - ax, by - ay);
        let length = (dx * dx + dy * dy).sqrt();
        if length < 0.001 {
            return;
        }
        let along = (dx / length, dy / length);
        scene.line([ax, ay], [bx, by], self.paint);
        let half_tick = TICK_PX / self.zoom * 0.5;
        let (tx, ty) = (-along.1 * half_tick, along.0 * half_tick);
        for (x, y) in [(ax, ay), (bx, by)] {
            scene.line([x + tx, y + ty], [x - tx, y - ty], self.paint);
        }
        let middle = ((ax + bx) * 0.5, (ay + by) * 0.5);
        self.add_label(scene, &length_label(a, b), middle, along);
    }

    /// Centred above the ruler, never upside down.
    fn add_label(&self, scene: &mut Scene, label: &str, middle: (f32, f32), along: (f32, f32)) {
        let (ux, uy) = along;
        let leftwards = ux < 0.0 || (ux.abs() <= 1e-6 && uy < 0.0);
        let (cos, sin) = if leftwards { (-ux, uy) } else { (ux, -uy) };
        let advance = LABEL_ADVANCE_PX / self.zoom;
        let height = LABEL_HEIGHT_PX / self.zoom;
        let left = -advance * label.chars().count() as f32 * 0.5;
        let top = -height - LABEL_GAP_PX / self.zoom;
        scene.text(label, DEFAULT_FONT, advance, self.paint.color, |x, down| {
            let (dx, dy) = turned(x + left, down * height + top, (sin, cos));
            [middle.0 + dx, middle.1 + dy]
        });
    }
}

/// Length in LU and in millimetres.
fn length_label(a: Point, b: Point) -> String {
    let lu = f64::from(a.x - b.x).hypot(f64::from(a.y - b.y));
    let mm = lu * f64::from(MICRON_PER_LU) / 1000.0;
    format!("{} ({} mm)", two_decimals(lu), two_decimals(mm))
}

/// At most two decimals.
fn two_decimals(v: f64) -> String {
    let text = format!("{v:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_have_no_useless_decimals() {
        let label = |x, y| length_label(Point::ZERO, Point::new(x, y));
        assert_eq!(label(100, 0), "100 (12.7 mm)");
        assert_eq!(label(3, 4), "5 (0.64 mm)");
        assert_eq!(label(1, 1), "1.41 (0.18 mm)");
        assert_eq!(label(1000, 0), "1000 (127 mm)");
    }
}
