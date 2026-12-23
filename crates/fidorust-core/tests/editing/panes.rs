//! Split view: which pane has the focus, and what the pointer does on the other one.

use fidorust_core::{Editor, Point, Tool};

use crate::support::{fcd_lines, open};

/// Sheet A on the left, in focus, and sheet B on the right. 4 px per LU, no pan.
fn split_editor() -> Editor {
    let mut ed =
        open("[FIDOSHEET A]\nLI 10 10 50 10\n[FIDOSHEET B]\nLI 10 40 50 40\nLI 10 60 50 60");
    ed.set_split(true);
    ed.set_pane_view(0, 4.0, (0.0, 0.0));
    ed.set_pane_view(1, 4.0, (0.0, 0.0));
    ed
}

fn shown_sheets(ed: &Editor) -> [usize; 2] {
    [0, 1].map(|pane| ed.pane_sheet_index(pane))
}

#[test]
fn splitting_opens_another_sheet_beside_the_one_in_view() {
    for (sheets, in_view, beside) in [(1, 0, 0), (2, 0, 1), (2, 1, 0), (3, 1, 2), (3, 2, 1)] {
        let mut ed = open(&"[FIDOSHEET S]\n".repeat(sheets));
        ed.set_pane_sheet(0, in_view);
        ed.set_split(true);
        assert_eq!(ed.active_pane(), 0);
        assert_eq!(shown_sheets(&ed), [in_view, beside], "{sheets} sheets");
    }
}

#[test]
fn both_panes_can_show_the_same_sheet() {
    let mut ed = split_editor();
    ed.set_pane_sheet(1, 0);
    assert_eq!(shown_sheets(&ed), [0, 0]);
    ed.select_all();
    ed.set_active_pane(1);
    assert!(ed.selected().is_empty(), "each has its own selection");
    ed.select_all();
    ed.set_active_pane(0);
    assert_eq!(ed.selected(), [0]);
}

#[test]
fn closing_the_split_view_keeps_the_sheet_in_focus() {
    let mut ed = split_editor();
    ed.focus_pane(1);
    ed.set_split(false);
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(ed.pane_sheet_index(0), 1);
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
    assert_eq!([0, 1].map(|i| ed.sheet_is_empty(i)), [false, true]);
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
fn each_pane_has_its_own_view() {
    let mut ed = split_editor();
    ed.with_pane(1, |ed| ed.zoom_at((0.0, 0.0), 2.0));
    ed.with_pane(1, |ed| ed.pan_by((30.0, 20.0)));
    assert_eq!(ed.active_pane(), 0);
    assert_eq!((ed.zoom(), ed.pan()), (4.0, (0.0, 0.0)));
    assert_eq!((ed.pane_zoom(1), ed.pane_pan(1)), (8.0, (30.0, 20.0)));
    ed.pan_by((-12.5, 30.0));
    assert_eq!(
        [0, 1].map(|i| ed.pane_pan(i)),
        [(-12.5, 30.0), (30.0, 20.0)]
    );
    ed.fit_pane_view(1, 200.0, 120.0);
    assert_eq!((ed.active_pane(), ed.zoom()), (0, 4.0));
    assert!(ed.pane_zoom(1) < 4.0);
}

#[test]
fn a_draft_ignores_the_other_pane_until_it_takes_the_focus() {
    let mut ed = split_editor();
    ed.set_tool(Tool::Line);
    ed.pointer_down(Point::new(10, 20), (40.0, 80.0), false, false);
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
    ed.pick_component("080");
    let shows = |ed: &Editor| [0, 1].map(|i| !ed.pane_pending_component_preview(i).is_empty());
    ed.pointer_move_on_pane(0, (100.0, 100.0));
    assert_eq!(shows(&ed), [true, false]);
    ed.pointer_move_on_pane(1, (100.0, 100.0));
    assert_eq!(ed.active_pane(), 0);
    assert_eq!(shows(&ed), [false, true]);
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

/// The same sheet on both panes. The left one has the focus; on the right one the component and
/// the last line are selected.
fn same_sheet_twice() -> Editor {
    let mut ed = open("MC 10 10 0 0 080\nLI 0 50 9 50\nLI 0 60 9 60\nLI 0 70 9 70");
    ed.set_split(true);
    ed.focus_pane(1);
    ed.set_selected(vec![0, 3]);
    ed.focus_pane(0);
    ed
}

fn selected_on(ed: &Editor, pane: usize) -> Vec<String> {
    let lines = fcd_lines(&ed.pane_sheet(pane).primitives);
    let selected = ed.pane_selected(pane).iter();
    selected.map(|&i| lines[i].clone()).collect()
}

#[test]
fn deleting_keeps_the_same_objects_selected_on_the_other_pane() {
    let mut ed = same_sheet_twice();
    ed.pointer_move_on_pane(0, ed.world_to_screen(5.0, 50.0));
    assert_eq!(ed.hover_index(), Some(1));
    ed.set_selected(vec![1]);
    ed.delete_selected();
    assert_eq!((ed.hover_index(), ed.hover_hit()), (None, false));
    assert_eq!(selected_on(&ed, 1), ["MC 10 10 0 0 080", "LI 0 70 9 70"]);

    // What is deleted here is no longer selected there.
    ed.set_selected(vec![0]);
    ed.delete_selected();
    assert_eq!(selected_on(&ed, 1), ["LI 0 70 9 70"]);
    ed.focus_pane(1);
    ed.delete_selected();
    assert_eq!(fcd_lines(&ed.doc().primitives), ["LI 0 60 9 60"]);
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
    let parts = &fcd_lines(&ed.doc().primitives)[..ed.doc().primitives.len() - 3];
    assert!(parts.len() > 1);
    assert_eq!(selected_on(&ed, 0), parts);
    assert_eq!(
        selected_on(&ed, 1),
        [parts, &["LI 0 70 9 70".into()]].concat()
    );
}

#[test]
fn making_a_component_keeps_the_rest_selected_on_the_other_pane() {
    let mut ed = same_sheet_twice();
    ed.set_selected(vec![0, 1]);
    let (stem, key) = ed.create_component_from_selection("project", "X").unwrap();
    assert_eq!(selected_on(&ed, 1), ["LI 0 70 9 70"]);

    // Its instances become parts on every sheet: nothing stays selected.
    assert!(ed.delete_component(&stem, &key));
    assert!(ed.selected().is_empty() && ed.pane_selected(1).is_empty());
}

#[test]
fn editing_a_component_goes_back_to_the_split_view_as_it_was() {
    let ends: [fn(&mut Editor) -> bool; 2] =
        [Editor::save_component_edit, Editor::cancel_component_edit];
    for end in ends {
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
        assert_eq!((ed.split(), ed.active_pane()), (false, 0));
        assert!(end(&mut ed));
        assert_eq!((ed.split(), ed.active_pane()), (true, 1));
        assert_eq!(shown_sheets(&ed), [0, 1]);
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
    assert_eq!((ed.split(), ed.active_pane()), (false, 0));
}
