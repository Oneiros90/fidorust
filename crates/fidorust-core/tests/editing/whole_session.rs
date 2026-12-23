//! A session with most of the commands, compared with a snapshot.

use fidorust_core::fcd::serialize_clipboard;
use fidorust_core::{Editor, LayerId, Point, Primitive, Tool};

use crate::snapshot::assert_snapshot;
use crate::support::{drag, open, press, release, saved};

/// Press and release at each point, without moving the pointer in between.
fn press_at(ed: &mut Editor, tool: Tool, points: &[(i32, i32)]) {
    ed.set_tool(tool);
    for &(x, y) in points {
        press(ed, x, y);
        release(ed, x, y);
    }
}

fn draw_one_of_each(ed: &mut Editor) {
    for (tool, from, to) in [
        (Tool::Line, (0, 0), (10, 0)),
        (Tool::Rect, (0, 10), (8, 18)),
        (Tool::Ellipse, (20, 0), (30, 10)),
    ] {
        ed.set_tool(tool);
        ed.doc_mut().defaults.rect.filled = tool == Tool::Rect;
        drag(ed, from, to);
    }
    press_at(ed, Tool::Connection, &[(5, 5)]);
    ed.set_tool(Tool::PcbTrack);
    drag(ed, (0, 30), (20, 30));
    press_at(ed, Tool::PcbPad, &[(40, 40)]);
    ed.set_pending_text("HI".into());
    press_at(ed, Tool::Text, &[(50, 0)]);
    press_at(ed, Tool::Poly, &[(60, 0), (70, 0), (70, 10)]);
    ed.finish_poly();
    press_at(ed, Tool::Bezier, &[(80, 0), (85, 5), (90, 5), (95, 0)]);
    ed.drop_component("080", Point::new(100, 20));
}

#[test]
fn a_session_with_most_of_the_commands() {
    let mut ed = open("PS 5 5 1 5");
    draw_one_of_each(&mut ed);
    ed.select_all();
    let copied: Vec<Primitive> = ed.selected_primitives().cloned().collect();

    ed.rotate_selected();
    ed.mirror_selected();
    ed.split_selected_components();
    ed.undo();
    ed.redo();
    ed.set_selected(vec![0]);
    ed.set_selected_layer(LayerId(1));
    ed.add_layer().unwrap();
    ed.reorder_layer(0, 1);
    ed.set_layer_name(0, "Renamed".into());
    ed.set_layer_show(0, false);
    ed.set_layer_color(1, [9, 8, 7, 255]);

    let dump = format!(
        "{}\n---clipboard---\n{}\n---meta---\nundo={} redo={} sel={:?} layer={}\n",
        saved(&ed),
        serialize_clipboard(&copied),
        ed.can_undo(),
        ed.can_redo(),
        ed.selected(),
        ed.layer().0
    );
    assert_snapshot("editor_script.fcd", &dump);
}
