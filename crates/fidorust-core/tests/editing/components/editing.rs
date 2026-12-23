//! A definition on the canvas, in place of the project.

use fidorust_core::properties::PropField;
use fidorust_core::{Editor, LayerId, Tool};

use crate::support::{definition, drag, drawn, open, saved};

fn editing_a_box() -> Editor {
    let mut ed =
        open("MC 10 10 0 0 project.C01\n[FIDOLIB project]\n[C01 Box]\nLI 100 100 120 100 1\n");
    ed.set_grid(10, 10);
    ed.set_tool(Tool::Rect);
    ed.set_selected(vec![0]);
    assert!(ed.edit_selected_component());
    ed
}

#[test]
fn the_definition_takes_the_place_of_the_sheet() {
    let ed = editing_a_box();
    assert_eq!(drawn(&ed), ["LI 100 100 120 100 1"]);
    assert_eq!(ed.editing_component(), Some(("project", "C01")));
    assert_eq!(ed.editing_component_name().as_deref(), Some("Box"));
    assert_eq!(ed.tool(), Tool::Select);
    assert_eq!(ed.doc().layers.len(), 4);
    assert_eq!(ed.doc().grid, 10);
    assert!(!ed.editing_component_dirty() && !ed.can_undo());
    let project = &ed.persistent_doc().primitives;
    assert_eq!(
        crate::support::fcd_lines(project),
        ["MC 10 10 0 0 project.C01"]
    );
}

#[test]
fn saving_changes_the_definition_in_one_undo_step() {
    let mut ed = editing_a_box();
    ed.select_all();
    ed.delete_selected();
    ed.set_tool(Tool::Line);
    drag(&mut ed, (100, 100), (100, 130));
    assert!(ed.editing_component_dirty());
    assert!(ed.save_component_edit());
    assert_eq!(definition(&ed, "project", "C01"), ["LI 100 100 100 130"]);
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.C01"]);
    assert_eq!((ed.tool(), ed.editing_component()), (Tool::Rect, None));
    ed.undo();
    assert_eq!(definition(&ed, "project", "C01"), ["LI 100 100 120 100 1"]);
    ed.undo();
    assert_eq!(
        ed.doc().grid,
        5,
        "the history of the project is still there"
    );
}

#[test]
fn cancelling_brings_everything_back() {
    let mut ed = editing_a_box();
    ed.cancel_component_edit();
    let before = saved(&ed);
    assert!(ed.edit_selected_component());
    ed.select_all();
    ed.delete_selected();
    ed.add_layer();
    ed.create_section("Power").unwrap();
    assert!(ed.cancel_component_edit());
    assert_eq!(saved(&ed), before);
    assert!(!ed.cancel_component_edit() && !ed.save_component_edit());
}

#[test]
fn layers_added_while_editing_are_of_the_project() {
    let mut ed = editing_a_box();
    let new = ed.add_layer().unwrap();
    ed.select_all();
    let form = ed.selection_props_form();
    assert!(form
        .iter()
        .any(|f| f.id == PropField::Layer && !f.read_only));
    ed.set_layer(new.0);
    assert_eq!(drawn(&ed), ["LI 100 100 120 100 4"]);
    assert!(ed.save_component_edit());
    assert_eq!(ed.doc().layers.len(), 5);
    assert_eq!(ed.layer(), LayerId(4));
}

#[test]
fn only_writable_components_are_edited_and_one_at_a_time() {
    let mut ed = open("MC 0 0 0 0 080");
    ed.set_selected(vec![0]);
    assert!(!ed.can_edit_component() && !ed.edit_selected_component());
    assert!(!ed.enter_component_edit("stdlib", "080"));
    assert!(!ed.enter_component_edit("project", "C01"), "unknown");
    let mut ed = editing_a_box();
    assert!(!ed.enter_component_edit("project", "C01"));
    assert!(!ed.edit_selected_component());
}

#[test]
fn renaming_the_key_during_the_edit() {
    let mut ed = editing_a_box();
    assert!(ed.rename_component_key("project", "C01", "R1"));
    assert_eq!(ed.editing_component(), Some(("project", "R1")));
    assert!(ed.save_component_edit());
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.R1"]);
}

#[test]
fn removing_the_library_ends_the_edit() {
    let mut ed = editing_a_box();
    assert!(ed.clear_project_library());
    assert_eq!(ed.editing_component(), None);
    assert_eq!(drawn(&ed), ["LI 10 10 30 10 1"]);
}
