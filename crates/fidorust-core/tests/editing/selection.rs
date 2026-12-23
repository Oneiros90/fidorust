//! Clicks, marquees and commands that select.

use fidorust_core::{Editor, Point, SameTarget};

use crate::support::{click, drawn, move_to, open, press, release};

/// Two dots, on layers 0 and 1.
fn two_dots() -> Editor {
    open("SA 20 20\nSA 80 20 1")
}

fn shift_press(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_down(Point::new(x, y), (x as f32, y as f32), true, false);
}

#[test]
fn a_click_selects_one_and_shift_adds() {
    let mut ed = two_dots();
    click(&mut ed, 20, 20);
    assert_eq!(ed.selected(), [0]);
    click(&mut ed, 80, 20);
    assert_eq!(ed.selected(), [1]);
    shift_press(&mut ed, 20, 20);
    release(&mut ed, 20, 20);
    assert_eq!(ed.selected(), [1, 0]);
    click(&mut ed, 50, 50);
    assert!(ed.selected().is_empty());
}

#[test]
fn a_marquee_selects_what_it_encloses_as_it_changes() {
    let mut ed = two_dots();
    press(&mut ed, 0, 0);
    assert!(ed.selected().is_empty());
    move_to(&mut ed, 100, 40);
    assert_eq!(ed.marquee_screen_rect(), Some((0.0, 0.0, 100.0, 40.0)));
    assert_eq!(ed.selected(), [0, 1]);
    move_to(&mut ed, 30, 30);
    assert_eq!(ed.selected(), [0]);
    release(&mut ed, 30, 30);
    assert_eq!(ed.selected(), [0]);
    assert_eq!(ed.marquee_screen_rect(), None);
}

#[test]
fn a_marquee_with_shift_adds_to_the_selection() {
    let mut ed = two_dots();
    ed.set_selected(vec![0]);
    shift_press(&mut ed, 0, 0);
    move_to(&mut ed, 100, 40);
    assert_eq!(ed.selected(), [0, 1]);
    move_to(&mut ed, 0, 0);
    assert_eq!(ed.selected(), [0]);

    move_to(&mut ed, 100, 40);
    assert!(ed.right_click(Point::new(50, 20)));
    assert_eq!(ed.selected(), [0], "given up");
    assert_eq!(ed.marquee_screen_rect(), None);
}

#[test]
fn a_right_drag_starts_a_marquee_on_top_of_an_object() {
    let mut ed = two_dots();
    ed.set_selected(vec![0]);
    ed.begin_marquee((20.0, 20.0), false);
    assert_eq!(ed.marquee_screen_rect(), Some((20.0, 20.0, 20.0, 20.0)));
    assert!(ed.selected().is_empty());
}

#[test]
fn the_context_menu_is_about_what_is_under_the_pointer() {
    let mut ed = two_dots();
    ed.prepare_context_menu(Point::new(20, 20));
    assert_eq!(ed.selected(), [0]);
    ed.select_all();
    ed.prepare_context_menu(Point::new(20, 20));
    assert_eq!(ed.selected(), [0, 1], "part of the selection");
    ed.prepare_context_menu(Point::new(50, 50));
    assert!(ed.selected().is_empty());
}

#[test]
fn select_all_and_invert() {
    let mut ed = two_dots();
    ed.select_all();
    assert_eq!(ed.selected(), [0, 1]);
    ed.set_selected(vec![0]);
    ed.invert_selection();
    assert_eq!(ed.selected(), [1]);
}

#[test]
fn what_is_on_a_hidden_layer_cannot_be_selected() {
    let mut ed = two_dots();
    ed.set_selected(vec![0, 1]);
    ed.set_layer_show(0, false);
    assert_eq!(ed.selected(), [1], "let go of");
    ed.select_all();
    assert_eq!(ed.selected(), [1]);
    ed.invert_selection();
    assert!(ed.selected().is_empty());
    press(&mut ed, 0, 0);
    move_to(&mut ed, 100, 40);
    release(&mut ed, 100, 40);
    assert_eq!(ed.selected(), [1]);
    click(&mut ed, 20, 20);
    assert!(ed.selected().is_empty());
}

#[test]
fn select_same_picks_instances_of_a_component_or_objects_of_a_type() {
    let mut ed = open(
        "MC 0 10 0 0 pcb.R11\nLI 0 50 20 50\nMC 100 10 0 0 pcb.R11\nMC 200 10 0 0 pcb.R10\n\
         LI 0 90 20 90\nPA 5 5 10 10 4 0 1",
    );
    ed.set_selected(vec![2]);
    let component = SameTarget::Component("pcb.R11".into());
    assert_eq!(ed.select_same_target(), Some(component));
    assert!(ed.select_same());
    assert_eq!(ed.selected(), [0, 2]);

    ed.set_selected(vec![4]);
    assert_eq!(ed.select_same_target(), Some(SameTarget::Kind("line")));
    assert!(ed.select_same());
    assert_eq!(ed.selected(), [1, 4]);

    for mixed in [vec![], vec![0, 1], vec![2, 3]] {
        ed.set_selected(mixed.clone());
        assert_eq!(ed.select_same_target(), None);
        assert!(!ed.select_same());
        assert_eq!(ed.selected(), mixed, "left alone");
    }
}

#[test]
fn deleting_the_selection() {
    let mut ed = two_dots();
    ed.delete_selected();
    assert!(!ed.can_undo(), "nothing selected");
    ed.set_selected(vec![0]);
    ed.delete_selected();
    assert_eq!(drawn(&ed), ["SA 80 20 1"]);
    assert!(ed.selected().is_empty());
    ed.undo();
    assert_eq!(drawn(&ed), ["SA 20 20", "SA 80 20 1"]);
}

#[test]
fn hovering_tells_what_is_there() {
    let mut ed = open(
        "MC 100 20 0 0 project.C01\nLI 0 50 40 50\n[FIDOLIB project]\n[C01 A]\nLI 100 100 140 100",
    );
    move_to(&mut ed, 121, 19);
    assert_eq!(ed.hover(), Some(Point::new(120, 20)));
    assert!(ed.hover_hit());
    assert_eq!(ed.hover_op().as_deref(), Some("MC C01"));
    move_to(&mut ed, 20, 50);
    assert_eq!(ed.hover_op().as_deref(), Some("LI"));
    move_to(&mut ed, 60, 90);
    assert_eq!((ed.hover_index(), ed.hover_hit()), (None, false));
    assert_eq!(ed.hover_op(), None);
}
