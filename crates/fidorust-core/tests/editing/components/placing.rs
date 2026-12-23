//! Components from the libraries to the sheet.

use fidorust_core::{Point, Tool};

use crate::support::{click, drawn, fcd_lines, move_to, open, open_with_user_library};

#[test]
fn a_click_places_the_picked_component_and_keeps_it() {
    let mut ed = open("");
    ed.set_layer(2);
    ed.pick_component("080");
    assert_eq!(ed.tool(), Tool::Component);
    click(&mut ed, 21, 19);
    click(&mut ed, 60, 20);
    assert_eq!(drawn(&ed), ["MC 20 20 0 0 080", "MC 60 20 0 0 080"]);
    assert!(ed.selected().is_empty());
    assert_eq!(ed.pending_component(), Some("080"));
    ed.set_tool(Tool::Select);
    assert_eq!(ed.pending_component(), None);
}

#[test]
fn a_dropped_component_is_selected() {
    let mut ed = open("");
    ed.drop_component("080", Point::new(21, 19));
    assert_eq!(drawn(&ed), ["MC 20 20 0 0 080"]);
    assert_eq!(ed.selected(), [0]);
    assert_eq!(ed.tool(), Tool::Select);
    assert_eq!(ed.pending_component(), None);
}

#[test]
fn right_click_turns_the_component_to_place() {
    let mut ed = open("[FIDOLIB project]\n[C01 A]\nLI 100 100 120 100\n");
    ed.pick_component("project.C01");
    move_to(&mut ed, 50, 50);
    let preview = |ed: &fidorust_core::Editor| fcd_lines(&ed.pane_pending_component_preview(0));
    assert_eq!(preview(&ed), ["LI 50 50 70 50"]);
    assert!(ed.right_click(Point::new(50, 50)));
    assert_eq!(preview(&ed), ["LI 50 50 50 70"]);
    assert!(ed.right_click(Point::new(50, 50)));
    assert_eq!(ed.pending_rotations(), 2);
    ed.drop_component("project.C01", Point::new(50, 50));
    assert_eq!(drawn(&ed), ["MC 50 50 2 0 project.C01"]);
    ed.pick_component("project.C01");
    assert_eq!(ed.pending_rotations(), 0);
}

#[test]
fn a_component_that_is_gone_cannot_be_placed() {
    let mut ed = open("[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1\n");
    ed.pick_component("project.C01");
    ed.create_section("Power").unwrap();
    assert_eq!(ed.tool(), Tool::Component, "still there");
    ed.delete_component("project", "C01");
    assert_eq!((ed.tool(), ed.pending_component()), (Tool::Select, None));
    click(&mut ed, 50, 50);
    assert!(drawn(&ed).is_empty());
}

#[test]
fn pasted_objects_are_selected_and_stay_on_known_layers() {
    let mut ed = open("LI 0 0 1 1");
    ed.paste_primitives("[FIDOCAD]\nLI 5 5 6 6 3\nLI 7 7 8 8 9\n")
        .unwrap();
    assert_eq!(drawn(&ed), ["LI 0 0 1 1", "LI 5 5 6 6 3", "LI 7 7 8 8"]);
    assert_eq!(ed.selected(), [1, 2]);
    ed.undo();
    assert_eq!(drawn(&ed).len(), 1);
    ed.paste_primitives("[FIDOCAD]\n").unwrap();
    assert!(ed.paste_primitives("").is_err());
    assert!(!ed.can_undo());
}

#[test]
fn components_no_library_has_are_kept_and_counted() {
    let text = "MC 0 0 0 0 Some parts.X1\nMC 9 0 0 0 Some parts.X1\nMC 0 0 0 0 080\n";
    let ed = open(text);
    assert_eq!(ed.unresolved_components(), [("Some parts.X1".into(), 2)]);
    assert_eq!(drawn(&ed), text.lines().collect::<Vec<_>>());
    let ed = open_with_user_library("MC 0 0 0 0 Mine.X1", "[X1 A]\nLI 0 0 1 1\n");
    assert!(ed.unresolved_components().is_empty());
}
