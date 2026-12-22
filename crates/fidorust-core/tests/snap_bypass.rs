//! Alt (`set_snap_bypass`) makes the snap pitch 1 wherever the editor snaps.

use fidorust_core::parse::builtin_libraries;
use fidorust_core::{Editor, LayerId, Line, Point, Primitive, Tool};

/// Default sheet: snap 5x5, enabled.
fn editor(tool: Tool) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    assert!(ed.snap_enable());
    assert_eq!((ed.doc().snap, ed.doc().snap_y), (5, 5));
    ed.set_tool(tool);
    ed
}

fn with_line() -> Editor {
    let mut ed = editor(Tool::Select);
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(0, 0),
        b: Point::new(40, 0),
        layer: LayerId(0),
    }));
    ed
}

fn screen(ed: &Editor, p: Point) -> (f32, f32) {
    ed.world_to_screen(p.x as f32, p.y as f32)
}

fn down(ed: &mut Editor, x: i32, y: i32) {
    let p = Point::new(x, y);
    ed.pointer_down(p, screen(ed, p), false, false);
}

fn go(ed: &mut Editor, x: i32, y: i32) {
    let p = Point::new(x, y);
    ed.pointer_move(p, screen(ed, p));
}

fn up(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_up(Point::new(x, y));
}

fn points(p: &Primitive) -> Vec<(i32, i32)> {
    p.control_points().iter().map(|p| (p.x, p.y)).collect()
}

fn last_points(ed: &Editor) -> Vec<(i32, i32)> {
    points(ed.doc().primitives.last().expect("a primitive"))
}

#[test]
fn two_point_tools_draw_off_the_grid() {
    for tool in [
        Tool::Line,
        Tool::Rect,
        Tool::Ellipse,
        Tool::PcbTrack,
        Tool::PcbBoard,
    ] {
        let mut ed = editor(tool);
        ed.set_snap_bypass(true);
        down(&mut ed, 11, 12);
        go(&mut ed, 33, 24);
        up(&mut ed, 33, 24);
        assert_eq!(last_points(&ed), [(11, 12), (33, 24)], "{tool:?}");
    }
}

#[test]
fn rect_in_progress_follows_the_pitch_change() {
    let mut ed = editor(Tool::Rect);
    down(&mut ed, 11, 12);
    go(&mut ed, 33, 24);
    assert_eq!(ed.draft_points(), [Point::new(10, 10), Point::new(35, 25)]);
    assert!(ed.set_snap_bypass(true));
    assert_eq!(ed.draft_points(), [Point::new(10, 10), Point::new(33, 24)]);
    assert!(!ed.set_snap_bypass(true));
    ed.set_snap_bypass(false);
    assert_eq!(ed.draft_points(), [Point::new(10, 10), Point::new(35, 25)]);
}

#[test]
fn poly_vertices_and_preview_go_off_the_grid() {
    let mut ed = editor(Tool::Poly);
    down(&mut ed, 10, 10);
    up(&mut ed, 10, 10);
    go(&mut ed, 23, 11);
    assert_eq!(ed.hover(), Some(Point::new(25, 10)));
    ed.set_snap_bypass(true);
    assert_eq!(ed.hover(), Some(Point::new(23, 11)));
    down(&mut ed, 23, 11);
    up(&mut ed, 23, 11);
    ed.set_snap_bypass(false);
    go(&mut ed, 38, 32);
    down(&mut ed, 38, 32);
    up(&mut ed, 38, 32);
    ed.finish_poly();
    let mut pts = last_points(&ed);
    pts.dedup();
    assert_eq!(pts, [(10, 10), (23, 11), (40, 30)]);
}

#[test]
fn single_click_tools_place_off_the_grid() {
    for tool in [Tool::Pin, Tool::Connection, Tool::PcbPad, Tool::Text] {
        let mut ed = editor(tool);
        ed.set_snap_bypass(true);
        down(&mut ed, 13, 17);
        assert_eq!(last_points(&ed)[0], (13, 17), "{tool:?}");
    }
}

#[test]
fn ruler_measures_off_the_grid() {
    let mut ed = editor(Tool::Ruler);
    ed.set_snap_bypass(true);
    down(&mut ed, 11, 12);
    go(&mut ed, 33, 24);
    up(&mut ed, 33, 24);
    assert_eq!(
        ed.ruler_segments(),
        [(Point::new(11, 12), Point::new(33, 24))]
    );
}

#[test]
fn move_drag_starts_without_a_jump_and_follows_the_pitch_change() {
    let mut ed = with_line();
    down(&mut ed, 17, 0);
    ed.set_snap_bypass(true);
    assert_eq!(last_points(&ed), [(0, 0), (40, 0)]);
    go(&mut ed, 24, 2);
    assert_eq!(last_points(&ed), [(7, 2), (47, 2)]);
    ed.set_snap_bypass(false);
    assert_eq!(last_points(&ed), [(10, 0), (50, 0)]);
    ed.set_snap_bypass(true);
    up(&mut ed, 24, 2);
    assert_eq!(last_points(&ed), [(7, 2), (47, 2)]);
    ed.undo();
    assert_eq!(last_points(&ed), [(0, 0), (40, 0)]);
}

#[test]
fn duplicate_drag_drops_off_the_grid() {
    let mut ed = with_line();
    ed.set_snap_bypass(true);
    down(&mut ed, 17, 0);
    ed.set_move_duplicate(true);
    go(&mut ed, 20, 1);
    up(&mut ed, 20, 1);
    assert_eq!(points(&ed.doc().primitives[0]), [(0, 0), (40, 0)]);
    assert_eq!(last_points(&ed), [(3, 1), (43, 1)]);
}

#[test]
fn handle_drag_goes_off_the_grid_only_once_the_pointer_moves() {
    let mut ed = with_line();
    ed.set_selected(vec![0]);
    go(&mut ed, 41, 0);
    down(&mut ed, 41, 0);
    ed.set_snap_bypass(true);
    assert_eq!(last_points(&ed), [(0, 0), (40, 0)]);
    go(&mut ed, 43, 1);
    up(&mut ed, 43, 1);
    assert_eq!(last_points(&ed), [(0, 0), (43, 1)]);
}

#[test]
fn duplicate_ghost_follows_the_pitch_change() {
    let mut ed = with_line();
    ed.set_selected(vec![0]);
    go(&mut ed, 52, 23);
    ed.duplicate_selection();
    let ghost = |ed: &Editor| points(&ed.duplicate_drag_preview()[0])[0];
    assert_eq!(ghost(&ed), (50, 25));
    ed.set_snap_bypass(true);
    assert_eq!(ghost(&ed), (52, 23));
    down(&mut ed, 52, 23);
    assert_eq!(last_points(&ed), [(52, 23), (92, 23)]);
}

#[test]
fn library_component_drops_off_the_grid() {
    let mut ed = editor(Tool::Component);
    ed.set_pending_component(Some("080".into()));
    ed.set_snap_bypass(true);
    ed.place_dropped_component(Point::new(13, 17));
    assert_eq!(last_points(&ed)[0], (13, 17));
}

#[test]
fn bypass_does_not_touch_the_sheet_settings() {
    let mut ed = editor(Tool::Select);
    ed.set_snap_bypass(true);
    assert!(ed.snap_enable());
    assert_eq!((ed.doc().snap, ed.doc().snap_y), (5, 5));
    assert!(!ed.can_undo());
}
