//! What is on the canvas while the user works, and not in the file.

use super::*;
use fidorust_core::{CanvasTheme, Tool};
use fidorust_gpu::theme::{from_u8, hovered, opaque, Theme};

#[test]
fn a_draft_looks_like_what_it_will_be() {
    let mut ed = open("");
    ed.set_tool(Tool::Ellipse);
    press(&mut ed, 0, 0);
    move_to(&mut ed, 80, 10);
    let scene = draw(&ed);
    assert!(scene.lines.is_empty(), "not a segment");
    assert_eq!(scene.circles.len(), 1);
    assert_eq!(scene.circles[0].radii, [40.0, 5.0]);
    assert!(scene.circles[0].stroke > 0.0);
}

#[test]
fn a_component_in_hand_follows_the_pointer() {
    let mut ed = open("");
    ed.pick_component("080");
    assert!(is_blank(&draw(&ed)), "the pointer is not on the sheet");
    move_to(&mut ed, 40, 40);
    assert!(!is_blank(&draw(&ed)));
    ed.set_tool(Tool::Select);
    assert!(is_blank(&draw(&ed)), "the select tool places nothing");
}

#[test]
fn copies_being_dragged_are_drawn() {
    let mut ed = open("LI 0 0 10 0\n");
    press(&mut ed, 5, 0);
    ed.set_move_duplicate(true);
    move_to(&mut ed, 25, 0);
    let ends: Vec<_> = draw(&ed).lines.iter().map(|l| l.a[0]).collect();
    assert_eq!(ends, [0.0, 20.0]);
}

#[test]
fn duplicates_in_hand_are_drawn() {
    let mut ed = open("LI 0 0 10 0\n");
    ed.select_all();
    move_to(&mut ed, 40, 20);
    ed.duplicate_selection();
    assert_eq!(draw(&ed).lines.len(), 2);
}

#[test]
fn selection_has_handles() {
    let mut ed = open("LI 10 20 40 20\nLI 0 0 5 5\n");
    ed.set_selected(vec![0]);
    let scene = draw(&ed);
    assert_eq!(scene.handles, [[10.0, 20.0], [40.0, 20.0]]);
}

#[test]
fn the_origin_of_components_can_be_hidden() {
    let mut ed = open("MC 30 30 0 0 080\n");
    ed.select_all();
    ed.set_hide_component_origin(false);
    assert_eq!(draw(&ed).handles, [[30.0, 30.0]]);
    ed.set_hide_component_origin(true);
    assert!(draw(&ed).handles.is_empty());
}

#[test]
fn hover_and_selection_change_the_colour() {
    let mut ed = open("RP 0 0 20 20 1\n");
    let color = |ed: &Editor| draw(ed).fills[0].color;
    let blue = from_u8([0, 0, 192, 255]);
    assert_eq!(color(&ed), blue);
    move_to(&mut ed, 10, 10);
    assert_eq!(color(&ed), hovered(blue));
    ed.select_all();
    for theme in [CanvasTheme::Light, CanvasTheme::Dark, CanvasTheme::White] {
        ed.set_canvas_theme(theme);
        assert_eq!(color(&ed), opaque(Theme::of(theme).canvas.selection));
    }
}

#[test]
fn the_marquee_is_only_on_the_pane_in_focus() {
    let mut ed = open("");
    ed.set_split(true);
    press(&mut ed, 10, 10);
    move_to(&mut ed, 50, 60);
    let marquee = |pane| tessellate_pane(&ed, pane, None).marquee;
    assert_eq!(marquee(0).unwrap().corners, [10.0, 10.0, 50.0, 60.0]);
    assert_eq!(marquee(1), None);
}

#[test]
fn rulers_are_shown_with_their_tool_and_never_exported() {
    let mut ed = open("");
    ed.set_tool(Tool::Ruler);
    press(&mut ed, 0, 0);
    move_to(&mut ed, 100, 0);
    ed.pointer_up(Point::new(100, 0));
    let shown = draw(&ed);
    assert_eq!(shown.lines.len(), 3, "a segment and two ticks");
    assert!(!shown.fills.is_empty(), "the length");
    let accent = opaque(Theme::of(CanvasTheme::Light).accent);
    assert!(shown.lines.iter().all(|l| l.color == accent));

    let doc = ed.doc();
    let svg = fidorust_gpu::export_svg(&doc.primitives, &doc.layers, ed.libs(), 0.0, &doc.defaults);
    assert!(!svg.contains("<line"), "{svg}");
    ed.set_tool(Tool::Select);
    assert!(is_blank(&draw(&ed)));
}

#[test]
fn a_text_in_edit_is_drawn_exactly_as_once_confirmed() {
    let mut ed = open("TY 10 20 9 5 30 6 1 * Vcc\nTY 80 80 4 3 0 0 0 * other\n");
    let before = draw(&ed).fills;
    ed.set_selected(vec![0]);
    assert_ne!(draw(&ed).fills, before, "selected");
    ed.begin_label_edit().unwrap();
    assert_eq!(draw(&ed).fills, before, "nothing typed yet");

    assert!(ed.set_typed_text("Out 2".into()));
    let typed = draw(&ed).fills;
    assert_ne!(typed, before);
    ed.commit_text_edit("Out 2".into());
    ed.set_selected(Vec::new());
    assert_eq!(draw(&ed).fills, typed);

    // Cancelling forgets what was typed, and so does the next edit.
    ed.set_selected(vec![0]);
    ed.begin_label_edit().unwrap();
    ed.set_typed_text("x".into());
    ed.cancel_text_edit();
    assert!(!ed.set_typed_text("x".into()));
    ed.begin_label_edit().unwrap();
    assert_eq!(draw(&ed).fills, typed);
}
