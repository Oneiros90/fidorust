//! What is drawn for a file, on the canvas and as SVG.

mod interaction;
mod labels;
mod overlay;
mod primitives;
#[path = "../../../fidorust-core/tests/common/snapshot.rs"]
mod snapshot;
mod snapshots;
mod svg;
mod text;

use fidorust_core::fcd::builtin_libraries;
use fidorust_core::{Editor, Point};
use fidorust_gpu::{tessellate_pane, Scene};

/// Editor with the given lines in it. One LU is one pixel and the origin is in the corner.
fn open(lines: &str) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(&format!("[FIDOCAD]\n{lines}")).unwrap();
    ed.set_pane_view(0, 1.0, (0.0, 0.0));
    ed.set_snap(1, 1);
    ed
}

fn draw(ed: &Editor) -> Scene {
    tessellate_pane(ed, ed.active_pane(), None)
}

fn is_blank(scene: &Scene) -> bool {
    scene.lines.is_empty() && scene.fills.is_empty() && scene.circles.is_empty()
}

fn press(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_down(Point::new(x, y), (x as f32, y as f32), false, false);
}

fn move_to(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_move(Point::new(x, y), (x as f32, y as f32));
}
