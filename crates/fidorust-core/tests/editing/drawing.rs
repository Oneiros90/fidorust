//! The tools that add objects to the sheet.

use fidorust_core::{LayerId, Point, Tool};

use crate::support::{click, drag, drawn, move_to, open, press, release, saved};

/// Tools that take two points, and what they draw from (0, 10) to (30, 20).
const TWO_POINT_TOOLS: [(Tool, &str); 5] = [
    (Tool::Line, "LI 0 10 30 20"),
    (Tool::Rect, "RP 0 10 30 20"),
    (Tool::Ellipse, "EV 0 10 30 20"),
    (Tool::PcbTrack, "PL 0 10 30 20 6"),
    (Tool::PcbBoard, "BP 0 10 30 20"),
];

const DEFAULTS: &str = "PD RV 25 1\nPD EV 25 0\nPD BV 25 1\nPD PL 6\nPD PA 12 14 4 1\n\
                        PD TY 6 5 3 Some++Font\n";

#[test]
fn two_points_are_given_by_a_drag_or_by_two_clicks() {
    for (tool, line) in TWO_POINT_TOOLS {
        let mut ed = open(DEFAULTS);
        ed.set_tool(tool);
        drag(&mut ed, (1, 9), (31, 21));
        assert_eq!(drawn(&ed), [line], "drag");
        assert_eq!(ed.draft_tool(), None);

        let mut ed = open(DEFAULTS);
        ed.set_tool(tool);
        click(&mut ed, 1, 9);
        assert!(
            drawn(&ed).is_empty(),
            "{tool:?}: waits for the second click"
        );
        assert_eq!(ed.draft_tool(), Some(tool));
        click(&mut ed, 31, 21);
        assert_eq!(drawn(&ed), [line], "clicks");
        assert_eq!(ed.draft_tool(), None);
    }
}

#[test]
fn a_shape_without_a_size_is_not_drawn() {
    for (tool, _) in TWO_POINT_TOOLS {
        let mut ed = open("");
        ed.set_tool(tool);
        drag(&mut ed, (10, 10), (11, 11));
        click(&mut ed, 10, 10);
        assert!(drawn(&ed).is_empty(), "{tool:?}");
        assert!(!ed.can_undo());
    }
}

#[test]
fn single_click_tools_use_the_layer_and_the_defaults() {
    for (tool, line) in [
        (Tool::Pin, "PN 20 30 2"),
        (Tool::Connection, "SA 20 30 2"),
        (Tool::PcbPad, "PA 20 30 12 14 4 1 2"),
        (Tool::Text, "TY 20 30 6 5 0 3 2 Some++Font Vcc"),
    ] {
        let mut ed = open(DEFAULTS);
        ed.set_layer(2);
        ed.set_pending_text("Vcc".into());
        ed.set_tool(tool);
        click(&mut ed, 21, 29);
        assert_eq!(drawn(&ed), [line], "{tool:?}");
        assert_eq!(ed.tool(), tool, "ready for the next one");
        ed.undo();
        assert!(drawn(&ed).is_empty());
    }
}

#[test]
fn each_click_is_a_vertex_of_a_polygon() {
    let mut ed = open("");
    ed.set_tool(Tool::Poly);
    let corners: Vec<(i32, i32)> = (0..12).map(|i| (i * 10, i % 2 * 20)).collect();
    for &(x, y) in &corners {
        click(&mut ed, x, y);
    }
    let &(x, y) = corners.last().unwrap();
    click(&mut ed, x, y);
    ed.handle_dblclick(Point::new(x, y));
    let numbers: Vec<String> = corners.iter().map(|(x, y)| format!("{x} {y}")).collect();
    let line = format!("PV {}", numbers.join(" "));
    assert_eq!(drawn(&ed), [line.as_str()]);
    assert_eq!(ed.draft_tool(), None);

    let text = saved(&ed);
    ed.load_text(&text).unwrap();
    assert_eq!(drawn(&ed), [line], "read back");
}

#[test]
fn a_polygon_takes_both_ends_of_a_drag() {
    let mut ed = open("");
    ed.set_tool(Tool::Poly);
    drag(&mut ed, (0, 0), (20, 0));
    click(&mut ed, 20, 20);
    ed.finish_poly();
    assert_eq!(drawn(&ed), ["PV 0 0 20 0 20 20"]);

    click(&mut ed, 5, 5);
    ed.handle_dblclick(Point::new(5, 5));
    assert_eq!(drawn(&ed).len(), 1, "one point is not a polygon");
}

#[test]
fn a_bezier_ends_at_the_fourth_click() {
    let mut ed = open("");
    ed.set_tool(Tool::Bezier);
    for (x, y) in [(0, 0), (5, 10), (20, 10)] {
        click(&mut ed, x, y);
        assert!(drawn(&ed).is_empty());
    }
    click(&mut ed, 30, 0);
    assert_eq!(drawn(&ed), ["BE 0 0 5 10 20 10 30 0"]);
    assert_eq!(ed.draft_tool(), None);
    ed.undo();
    assert!(drawn(&ed).is_empty());
}

#[test]
fn right_click_and_changing_tool_drop_the_draft() {
    let mut ed = open("");
    ed.set_tool(Tool::Rect);
    click(&mut ed, 5, 5);
    assert_eq!(ed.draft_tool(), Some(Tool::Rect));
    assert!(ed.right_click(Point::new(20, 20)));
    assert_eq!(ed.draft_tool(), None);

    press(&mut ed, 5, 5);
    move_to(&mut ed, 20, 20);
    ed.cancel_draft();
    release(&mut ed, 20, 20);
    click(&mut ed, 5, 5);
    ed.set_tool(Tool::Line);
    assert!(ed.draft_points().is_empty());
    assert!(drawn(&ed).is_empty());
}

#[test]
fn the_fill_is_the_one_of_the_shape_being_drawn() {
    let mut ed = open(DEFAULTS);
    for (tool, filled) in [
        (Tool::Rect, true),
        (Tool::Ellipse, false),
        (Tool::PcbBoard, true),
        (Tool::Poly, false),
    ] {
        ed.set_tool(tool);
        assert_eq!(ed.filled(), filled, "{tool:?}");
    }
}

#[test]
fn new_objects_go_on_the_current_layer() {
    let mut ed = open("");
    ed.set_layer(3);
    assert_eq!(ed.layer(), LayerId(3));
    ed.set_tool(Tool::Line);
    drag(&mut ed, (0, 0), (20, 0));
    ed.set_layer(200);
    drag(&mut ed, (0, 5), (20, 5));
    assert_eq!(drawn(&ed), ["LI 0 0 20 0 3", "LI 0 5 20 5 3"]);
}

#[test]
fn pan_and_zoom_tools_leave_the_sheet_alone() {
    let mut ed = open("LI 0 0 40 0");
    ed.set_tool(Tool::Pan);
    drag(&mut ed, (0, 0), (7, 9));
    assert_eq!(ed.pan(), (7.0, 9.0));
    ed.set_tool(Tool::Zoom);
    click(&mut ed, 0, 0);
    assert!(ed.zoom() > 1.0);
    assert_eq!(drawn(&ed), ["LI 0 0 40 0"]);
    assert!(!ed.can_undo());
}

#[test]
fn tools_have_names() {
    for tool in ["select", "pin", "connection", "ruler", "component"] {
        assert_eq!(Tool::from_id(tool).id(), tool);
    }
    assert_eq!(Tool::from_id("hammer"), Tool::Select);
}
