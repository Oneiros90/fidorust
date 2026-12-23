//! Dragging the selection and its copies.

use fidorust_core::{Editor, Point};

use crate::support::{click, drag, drawn, move_to, open, press, release};

const LINE: &str = "LI 0 0 40 0";

fn preview(ed: &Editor) -> Vec<String> {
    crate::support::fcd_lines(&ed.duplicate_drag_preview())
}

#[test]
fn a_drag_moves_and_is_one_undo_step() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    move_to(&mut ed, 24, 0);
    move_to(&mut ed, 30, 0);
    release(&mut ed, 30, 0);
    assert_eq!(drawn(&ed), ["LI 10 0 50 0"]);
    ed.undo();
    assert_eq!(drawn(&ed), [LINE]);
    assert!(!ed.can_undo());
    ed.redo();
    assert_eq!(drawn(&ed), ["LI 10 0 50 0"]);
}

#[test]
fn a_click_moves_nothing() {
    let mut ed = open(LINE);
    click(&mut ed, 20, 0);
    assert_eq!(ed.selected(), [0]);
    assert!(!ed.can_undo());
    drag(&mut ed, (20, 0), (21, 1));
    assert!(!ed.can_undo(), "less than the snap pitch");
}

#[test]
fn the_ends_of_a_selected_object_are_handles() {
    let mut ed = open(LINE);
    drag(&mut ed, (40, 0), (50, 10));
    assert_eq!(drawn(&ed), ["LI 10 10 50 10"], "not selected yet");
    drag(&mut ed, (50, 10), (60, 30));
    assert_eq!(drawn(&ed), ["LI 10 10 60 30"]);
    ed.undo();
    assert_eq!(drawn(&ed), ["LI 10 10 50 10"]);
}

/// By its handle a component goes on the snap lattice, with all that is selected.
#[test]
fn the_handle_of_a_component_moves_the_selection() {
    let mut ed = open(
        "MC 51 52 0 0 project.C01\nLI 0 0 40 0\n[FIDOLIB project]\n[C01 A]\nLI 100 100 130 100\n",
    );
    ed.set_selected(vec![0, 1]);
    press(&mut ed, 51, 52);
    release(&mut ed, 51, 52);
    assert!(!ed.can_undo(), "a click moves nothing");
    drag(&mut ed, (51, 52), (61, 71));
    assert_eq!(drawn(&ed), ["MC 60 70 0 0 project.C01", "LI 9 18 49 18"]);
    ed.undo();
    assert_eq!(drawn(&ed), ["MC 51 52 0 0 project.C01", LINE]);
    assert!(!ed.can_undo());
}

/// The points of the artwork are no handles, even when it is a single line.
#[test]
fn a_component_held_by_its_artwork_does_not_jump() {
    let mut ed = open("MC 50 50 0 0 project.C01\n[FIDOLIB project]\n[C01 A]\nLI 100 100 130 100\n");
    ed.select_all();
    drag(&mut ed, (80, 50), (90, 50));
    assert_eq!(drawn(&ed), ["MC 60 50 0 0 project.C01"]);
}

#[test]
fn right_click_turns_the_selection_during_the_drag() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    move_to(&mut ed, 30, 0);
    assert!(ed.right_click(Point::new(30, 0)));
    assert_eq!(drawn(&ed), ["LI 30 20 30 -20"]);
    release(&mut ed, 30, 0);
    ed.undo();
    assert_eq!(drawn(&ed), [LINE]);
}

#[test]
fn a_drag_can_leave_the_original_and_place_a_copy() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    ed.set_move_duplicate(true);
    move_to(&mut ed, 30, 0);
    assert!(ed.duplicate_drag());
    assert_eq!(drawn(&ed), [LINE]);
    assert_eq!(preview(&ed), ["LI 10 0 50 0"]);
    release(&mut ed, 30, 0);
    assert_eq!(drawn(&ed), [LINE, "LI 10 0 50 0"]);
    assert_eq!(ed.selected(), [1]);
    ed.undo();
    assert_eq!(drawn(&ed), [LINE]);
}

#[test]
fn moving_and_copying_can_be_switched_during_the_drag() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    move_to(&mut ed, 30, 0);
    assert_eq!(drawn(&ed), ["LI 10 0 50 0"]);
    ed.set_move_duplicate(true);
    assert_eq!(drawn(&ed), [LINE]);
    ed.set_move_duplicate(false);
    assert_eq!(drawn(&ed), ["LI 10 0 50 0"]);
    assert!(!ed.duplicate_drag());
}

#[test]
fn a_copy_that_goes_nowhere_is_not_made() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    ed.set_move_duplicate(true);
    release(&mut ed, 20, 0);
    assert_eq!(drawn(&ed), [LINE]);
    assert!(!ed.can_undo());
}

#[test]
fn stamping_leaves_copies_along_the_drag() {
    let mut ed = open(LINE);
    ed.set_selected(vec![0]);
    assert!(!ed.stamp_drag_copy(), "no drag");
    press(&mut ed, 20, 0);
    move_to(&mut ed, 30, 0);
    assert!(ed.stamp_drag_copy());
    move_to(&mut ed, 40, 0);
    assert!(ed.stamp_drag_copy());
    move_to(&mut ed, 50, 0);
    release(&mut ed, 50, 0);
    assert_eq!(drawn(&ed), ["LI 30 0 70 0", "LI 10 0 50 0", "LI 20 0 60 0"]);
    assert_eq!(ed.selected(), [0]);
    ed.undo();
    assert_eq!(drawn(&ed), [LINE]);
}

#[test]
fn stamping_while_copying_leaves_the_copy_in_place() {
    let mut ed = open(LINE);
    press(&mut ed, 20, 0);
    ed.set_move_duplicate(true);
    move_to(&mut ed, 30, 0);
    assert!(ed.stamp_drag_copy());
    assert_eq!(drawn(&ed), [LINE, "LI 10 0 50 0"]);
    assert_eq!(ed.selected(), [0]);
}

#[test]
fn a_duplicate_follows_the_pointer_until_a_click() {
    let mut ed = open(LINE);
    ed.set_selected(vec![0]);
    move_to(&mut ed, 52, 23);
    ed.duplicate_selection();
    assert!(ed.duplicate_drag());
    assert_eq!(
        preview(&ed),
        ["LI 50 25 90 25"],
        "its corner is at the pointer"
    );
    move_to(&mut ed, 80, 40);
    release(&mut ed, 80, 40);
    assert_eq!(drawn(&ed), [LINE]);
    press(&mut ed, 80, 40);
    assert_eq!(drawn(&ed), [LINE, "LI 80 40 120 40"]);
    assert_eq!(ed.selected(), [1]);
    assert!(!ed.duplicate_drag());
}

#[test]
fn a_duplicate_starts_in_place_when_the_pointer_is_elsewhere() {
    let mut ed = open("LI 5 5 40 5");
    ed.duplicate_selection();
    assert!(!ed.duplicate_drag(), "nothing selected");
    ed.set_selected(vec![0]);
    ed.duplicate_selection();
    assert_eq!(preview(&ed), ["LI 5 5 40 5"]);
    press(&mut ed, 50, 20);
    assert_eq!(drawn(&ed), ["LI 5 5 40 5", "LI 50 20 85 20"]);
}

#[test]
fn a_duplicate_can_be_turned_or_given_up() {
    let mut ed = open(LINE);
    ed.set_selected(vec![0]);
    move_to(&mut ed, 50, 20);
    ed.duplicate_selection();
    assert!(ed.right_click(Point::new(50, 20)));
    assert_eq!(preview(&ed), ["LI 50 20 50 -20"]);
    ed.cancel_draft();
    assert!(!ed.duplicate_drag());
    assert_eq!(drawn(&ed), [LINE]);
    assert_eq!(ed.selected(), [0]);
    assert!(!ed.can_undo());
}

#[test]
fn a_track_stays_on_the_snap_lattice() {
    // Its box starts at (-2, -2), off the lattice.
    let mut ed = open("PL 0 0 20 0 4 2");
    ed.set_selected(vec![0]);
    move_to(&mut ed, 52, 23);
    ed.duplicate_selection();
    press(&mut ed, 52, 23);
    assert_eq!(drawn(&ed)[1], "PL 50 25 70 25 4 2");
}
