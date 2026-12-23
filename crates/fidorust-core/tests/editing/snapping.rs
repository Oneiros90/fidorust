//! The snap pitch, and Alt (`set_snap_bypass`), which makes it 1 wherever the editor snaps.

use fidorust_core::{Editor, Point, Tool};

use crate::support::{click, drag, drawn, move_to, open, press, release};

const LINE: &str = "LI 0 0 40 0";

fn with_tool(tool: Tool) -> Editor {
    let mut ed = open("");
    ed.set_tool(tool);
    ed
}

#[test]
fn the_pitch_can_differ_by_axis_and_be_off() {
    let mut ed = open("PS 5 5 10 5");
    assert_eq!(ed.snap_pt(Point::new(14, 8)), Point::new(10, 10));
    ed.set_snap_enable(false);
    assert_eq!(ed.snap_pt(Point::new(14, 8)), Point::new(14, 8));
}

#[test]
fn bypass_leaves_the_sheet_settings_alone() {
    let mut ed = open("");
    ed.set_snap_bypass(true);
    assert!(ed.snap_enable());
    assert_eq!((ed.doc().snap, ed.doc().snap_y), (5, 5));
    assert!(!ed.can_undo());
}

#[test]
fn tools_draw_off_the_grid() {
    for (tool, line) in [
        (Tool::Line, "LI 11 12 33 24"),
        (Tool::Rect, "RV 11 12 33 24"),
        (Tool::Ellipse, "EV 11 12 33 24"),
        (Tool::PcbTrack, "PL 11 12 33 24 4"),
        (Tool::PcbBoard, "BV 11 12 33 24"),
    ] {
        let mut ed = with_tool(tool);
        ed.set_snap_bypass(true);
        drag(&mut ed, (11, 12), (33, 24));
        assert_eq!(drawn(&ed), [line]);
    }
    for tool in [Tool::Pin, Tool::Connection, Tool::PcbPad, Tool::Text] {
        let mut ed = with_tool(tool);
        ed.set_snap_bypass(true);
        click(&mut ed, 13, 17);
        let placed = ed.doc().primitives[0].control_points();
        assert_eq!(placed, [Point::new(13, 17)], "{tool:?}");
    }
    let mut ed = with_tool(Tool::Ruler);
    ed.set_snap_bypass(true);
    drag(&mut ed, (11, 12), (33, 24));
    let measured = (Point::new(11, 12), Point::new(33, 24));
    assert_eq!(ed.ruler_segments(), [measured]);
}

#[test]
fn a_draft_follows_the_change_of_pitch() {
    let mut ed = with_tool(Tool::Rect);
    press(&mut ed, 11, 12);
    move_to(&mut ed, 33, 24);
    let on_grid = [Point::new(10, 10), Point::new(35, 25)];
    assert_eq!(ed.draft_points(), on_grid);
    assert!(ed.set_snap_bypass(true));
    assert_eq!(ed.draft_points(), [Point::new(10, 10), Point::new(33, 24)]);
    assert!(!ed.set_snap_bypass(true), "no change");
    ed.set_snap_bypass(false);
    assert_eq!(ed.draft_points(), on_grid);
}

#[test]
fn each_vertex_of_a_poly_has_its_own_pitch() {
    let mut ed = with_tool(Tool::Poly);
    click(&mut ed, 10, 10);
    move_to(&mut ed, 23, 11);
    assert_eq!(ed.hover(), Some(Point::new(25, 10)));
    ed.set_snap_bypass(true);
    assert_eq!(ed.hover(), Some(Point::new(23, 11)));
    click(&mut ed, 23, 11);
    ed.set_snap_bypass(false);
    click(&mut ed, 38, 32);
    ed.finish_poly();
    let mut vertices = ed.doc().primitives[0].control_points();
    vertices.dedup();
    assert_eq!(
        vertices,
        [(10, 10), (23, 11), (40, 30)].map(|(x, y)| Point::new(x, y))
    );
}

#[test]
fn a_drag_starts_without_a_jump_and_follows_the_change_of_pitch() {
    let mut ed = open(LINE);
    press(&mut ed, 17, 0);
    ed.set_snap_bypass(true);
    assert_eq!(drawn(&ed), [LINE]);
    move_to(&mut ed, 24, 2);
    assert_eq!(drawn(&ed), ["LI 7 2 47 2"]);
    ed.set_snap_bypass(false);
    assert_eq!(drawn(&ed), ["LI 10 0 50 0"]);
    ed.set_snap_bypass(true);
    release(&mut ed, 24, 2);
    assert_eq!(drawn(&ed), ["LI 7 2 47 2"]);
    ed.undo();
    assert_eq!(drawn(&ed), [LINE]);
}

#[test]
fn a_handle_leaves_the_grid_only_once_the_pointer_moves() {
    let mut ed = open(LINE);
    ed.set_selected(vec![0]);
    move_to(&mut ed, 41, 0);
    press(&mut ed, 41, 0);
    ed.set_snap_bypass(true);
    assert_eq!(drawn(&ed), [LINE]);
    move_to(&mut ed, 43, 1);
    release(&mut ed, 43, 1);
    assert_eq!(drawn(&ed), ["LI 0 0 43 1"]);
}

#[test]
fn copies_drop_off_the_grid() {
    let mut ed = open(LINE);
    ed.set_snap_bypass(true);
    press(&mut ed, 17, 0);
    ed.set_move_duplicate(true);
    move_to(&mut ed, 20, 1);
    release(&mut ed, 20, 1);
    assert_eq!(drawn(&ed), [LINE, "LI 3 1 43 1"]);

    let mut ed = open(LINE);
    ed.set_selected(vec![0]);
    move_to(&mut ed, 52, 23);
    ed.duplicate_selection();
    let ghost = |ed: &Editor| ed.duplicate_drag_preview()[0].control_points()[0];
    assert_eq!(ghost(&ed), Point::new(50, 25));
    ed.set_snap_bypass(true);
    assert_eq!(ghost(&ed), Point::new(52, 23));
    press(&mut ed, 52, 23);
    assert_eq!(drawn(&ed)[1], "LI 52 23 92 23");
}

#[test]
fn a_library_component_drops_off_the_grid() {
    let mut ed = open("");
    ed.set_snap_bypass(true);
    ed.drop_component("080", Point::new(13, 17));
    assert_eq!(drawn(&ed), ["MC 13 17 0 0 080"]);
}
