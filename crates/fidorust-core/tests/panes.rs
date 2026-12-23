//! Split view: which pane has the focus, and what the pointer does on the other one.

use fidorust_core::parse::builtin_libraries;
use fidorust_core::primitive::Primitive;
use fidorust_core::{Editor, Point, Tool};

/// Sheet A on the left, in focus, and sheet B on the right. 4 px per LU, no pan.
fn split_editor() -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(
        "[FIDOCAD]\n[FIDOSHEET A]\nLI 10 10 50 10\n[FIDOSHEET B]\nLI 10 40 50 40\nLI 10 60 50 60\n",
    )
    .unwrap();
    ed.set_split(true);
    ed.set_pane_view(0, 4.0, (0.0, 0.0));
    ed.set_pane_view(1, 4.0, (0.0, 0.0));
    ed
}

fn press(ed: &mut Editor, screen: (f32, f32)) {
    ed.pointer_down(ed.screen_to_world(screen.0, screen.1), screen, false, false);
}

#[test]
fn commands_act_on_the_pane_in_focus_wherever_the_pointer_is() {
    let mut ed = split_editor();
    ed.focus_pane(1);
    ed.select_all();
    assert_eq!(ed.selected().len(), 2);
    // On the way to the menu bar the pointer crosses the left pane.
    ed.pointer_move_on_pane(0, (100.0, 40.0));
    ed.clear_hover();
    assert_eq!(ed.active_pane(), 1);
    ed.delete_selected();
    assert_eq!(ed.doc().sheets[0].primitives.len(), 1);
    assert!(ed.doc().sheets[1].primitives.is_empty());
}

#[test]
fn hovering_the_other_pane_highlights_without_taking_the_focus() {
    let mut ed = split_editor();
    ed.pointer_move_on_pane(0, (100.0, 40.0));
    assert_eq!(ed.hover_index(), Some(0));
    ed.pointer_move_on_pane(1, (100.0, 240.0));
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_hover_index(1), Some(1));
    assert!(ed.pane_hover_hit(1));
    // The pointer is on one pane at a time.
    assert_eq!(ed.pane_hover_index(0), None);
    assert_eq!(ed.hover(), None);
    ed.clear_hover();
    assert_eq!(ed.pane_hover_index(1), None);
}

#[test]
fn zooming_the_other_pane_leaves_focus_and_view_alone() {
    let mut ed = split_editor();
    ed.with_pane(1, |ed| ed.zoom_at((0.0, 0.0), 2.0));
    ed.with_pane(1, |ed| ed.pan_by((30.0, 20.0)));
    assert_eq!(ed.active_pane(), 0);
    assert_eq!((ed.zoom(), ed.pan()), (4.0, (0.0, 0.0)));
    assert_eq!((ed.pane_zoom(1), ed.pane_pan(1)), (8.0, (30.0, 20.0)));
}

#[test]
fn a_draft_ignores_the_other_pane_until_it_takes_the_focus() {
    let mut ed = split_editor();
    ed.set_tool(Tool::Line);
    press(&mut ed, (40.0, 80.0));
    ed.pointer_move_on_pane(0, (80.0, 80.0));
    let draft = ed.draft_points().to_vec();
    assert_eq!(draft, [Point::new(10, 20), Point::new(20, 20)]);
    ed.pointer_move_on_pane(1, (300.0, 200.0));
    ed.with_pane(1, |ed| ed.pan_by((5.0, 5.0)));
    assert_eq!(ed.draft_points(), draft);
    ed.focus_pane(1);
    assert!(ed.draft_points().is_empty());
    assert!(!ed.can_undo());
}

#[test]
fn a_component_to_place_shows_under_the_pointer_on_either_pane() {
    let mut ed = split_editor();
    ed.set_pending_component(Some("080".into()));
    ed.adopt_component_tool();
    ed.pointer_move_on_pane(0, (100.0, 100.0));
    assert!(!ed.pane_pending_component_preview(0).is_empty());
    assert!(ed.pane_pending_component_preview(1).is_empty());
    ed.pointer_move_on_pane(1, (100.0, 100.0));
    assert_eq!(ed.active_pane(), 0);
    assert!(ed.pane_pending_component_preview(0).is_empty());
    assert!(!ed.pane_pending_component_preview(1).is_empty());
}

#[test]
fn snap_bypass_reaches_the_pointer_on_the_other_pane() {
    let mut ed = split_editor();
    ed.pointer_move_on_pane(1, (28.0, 28.0));
    assert_eq!(ed.pane_hover(1), Some(Point::new(5, 5)));
    ed.set_snap_bypass(true);
    assert_eq!(ed.pane_hover(1), Some(Point::new(7, 7)));
    assert_eq!(ed.active_pane(), 0);
}

#[test]
fn closing_the_split_view_keeps_the_sheet_in_focus() {
    let mut ed = split_editor();
    ed.focus_pane(1);
    ed.set_split(false);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 1);
}

/// The same sheet on both panes: a resistor, then lines at y = 50, 60 and 70. The left pane has
/// the focus; on the right one the resistor and the last line are selected.
fn same_sheet_twice() -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\nMC 10 10 0 0 080\nLI 0 50 9 50 0\nLI 0 60 9 60 0\nLI 0 70 9 70 0\n")
        .unwrap();
    ed.set_split(true);
    ed.focus_pane(1);
    ed.set_selected(vec![0, 3]);
    ed.focus_pane(0);
    ed
}

fn selected_on(ed: &Editor, pane: usize) -> Vec<&Primitive> {
    let prims = &ed.pane_sheet(pane).primitives;
    ed.pane_selected(pane).iter().map(|&i| &prims[i]).collect()
}

fn line_y(p: &Primitive) -> Option<i32> {
    match p {
        Primitive::Line(l) => Some(l.a.y),
        _ => None,
    }
}

#[test]
fn deleting_keeps_the_same_objects_selected_on_the_other_pane() {
    let mut ed = same_sheet_twice();
    ed.pointer_move_on_pane(0, ed.world_to_screen(5.0, 50.0));
    assert_eq!(ed.hover_index(), Some(1));
    ed.set_selected(vec![1]);
    ed.delete_selected();
    assert_eq!((ed.hover_index(), ed.hover_hit()), (None, false));
    let other = selected_on(&ed, 1);
    assert_eq!(other.len(), 2);
    assert!(other[0].is_component());
    assert_eq!(line_y(other[1]), Some(70));

    // What is deleted here is no longer selected there.
    ed.set_selected(vec![0]);
    ed.delete_selected();
    let other: Vec<_> = selected_on(&ed, 1).into_iter().map(line_y).collect();
    assert_eq!(other, [Some(70)]);

    ed.focus_pane(1);
    ed.delete_selected();
    let left: Vec<_> = ed.doc().primitives.iter().map(line_y).collect();
    assert_eq!(left, [Some(60)]);
}

#[test]
fn deleting_leaves_the_selection_of_another_sheet_alone() {
    let mut ed = split_editor();
    ed.focus_pane(1);
    ed.set_selected(vec![1]);
    ed.focus_pane(0);
    ed.set_selected(vec![0]);
    ed.delete_selected();
    assert_eq!(ed.pane_selected(1), [1]);
}

#[test]
fn splitting_a_component_selects_its_parts_on_both_panes() {
    let mut ed = same_sheet_twice();
    ed.set_selected(vec![0]);
    ed.split_selected_components();
    let parts = ed.doc().primitives.len() - 3;
    assert!(parts > 1);
    assert_eq!(
        selected_on(&ed, 0),
        ed.doc().primitives[..parts].iter().collect::<Vec<_>>()
    );
    let other = selected_on(&ed, 1);
    assert_eq!(other.len(), parts + 1);
    assert_eq!(line_y(other[parts]), Some(70));
}

#[test]
fn making_a_component_keeps_the_rest_selected_on_the_other_pane() {
    let mut ed = same_sheet_twice();
    ed.set_selected(vec![0, 1]);
    let (stem, key) = ed.create_component_from_selection("project", "X").unwrap();
    let other: Vec<_> = selected_on(&ed, 1).into_iter().map(line_y).collect();
    assert_eq!(other, [Some(70)]);

    // Its instances become parts on every sheet: nothing stays selected.
    assert!(ed.delete_component(&stem, &key));
    assert!(ed.selected().is_empty() && ed.pane_selected(1).is_empty());
}

#[test]
fn editing_a_component_goes_back_to_the_split_view_as_it_was() {
    for save in [true, false] {
        let mut ed = split_editor();
        ed.focus_pane(1);
        ed.set_selected(vec![0]);
        let (stem, key) = ed.create_component_from_selection("project", "X").unwrap();
        ed.pointer_move_on_pane(1, (100.0, 240.0));
        ed.with_pane(0, |ed| ed.pan_by((7.0, 9.0)));
        ed.zoom_at((0.0, 0.0), 2.0);
        let view = |ed: &Editor| [0, 1].map(|i| (ed.pane_zoom(i), ed.pane_pan(i)));
        let before = view(&ed);

        assert!(ed.enter_component_edit(&stem, &key));
        assert!(!ed.split());
        assert_eq!(ed.active_pane(), 0);
        if save {
            assert!(ed.save_component_edit());
        } else {
            assert!(ed.cancel_component_edit());
        }
        assert!(ed.split());
        assert_eq!(ed.active_pane(), 1);
        assert_eq!([0, 1].map(|i| ed.pane_sheet_index(i)), [0, 1]);
        assert_eq!(ed.doc().view_index(), 1);
        assert_eq!(view(&ed), before);
        assert_eq!((ed.hover(), ed.hover_index()), (None, None));
    }
}

#[test]
fn editing_a_component_without_split_view_goes_back_to_one_pane() {
    let mut ed = split_editor();
    ed.set_split(false);
    ed.set_selected(vec![0]);
    let (stem, key) = ed.create_component_from_selection("project", "X").unwrap();
    assert!(ed.enter_component_edit(&stem, &key));
    assert!(ed.cancel_component_edit());
    assert!(!ed.split());
    assert_eq!(ed.active_pane(), 0);
}
