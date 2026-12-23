//! A definition on the canvas, in place of the project.

use fidorust_core::properties::PropField;
use fidorust_core::{Editor, LayerId, Point, Tool};

use crate::support::{
    definition, drag, drawn, fcd_lines, keys, move_to, open, open_with_user_library, press,
    release, saved,
};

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
    assert_eq!(fcd_lines(project), ["MC 10 10 0 0 project.C01"]);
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

/// A box, a pair of boxes, and both on the sheet. The pair is being edited.
fn editing_a_pair() -> Editor {
    let mut ed = open(
        "LD 0 0 0 1 a\nLD 0 0 0 1 b\nLD 0 0 0 1 c\n\
         MC 10 10 0 0 project.C01\nMC 50 50 0 0 project.C02\nLI 0 0 9 0 2\n\
         [FIDOLIB project]\n[C01 Box]\nLI 100 100 120 100 1\n\
         [C02 Pair]\nMC 100 100 0 0 project.C01\nMC 100 110 0 0 project.C01\n",
    );
    assert!(ed.enter_component_edit("project", "C02"));
    ed
}

/// Every name on the sheets and in the libraries leads to a component.
fn assert_all_resolved(ed: &Editor) {
    let defs = ed.libs().libraries.iter().flat_map(|lib| &lib.components);
    let sheets = ed.doc().sheets.iter().map(|sheet| &sheet.primitives);
    for prims in sheets.chain(defs.map(|def| &def.primitives)) {
        let unresolved = fidorust_core::library::unresolved_components(prims, ed.libs());
        assert!(unresolved.is_empty(), "{unresolved:?}");
    }
}

#[test]
fn a_component_deleted_during_the_edit_of_another_leaves_its_parts_on_the_sheet() {
    let mut ed = editing_a_pair();
    let before = saved(&ed);
    assert!(ed.delete_component("project", "C01"));
    assert_eq!(drawn(&ed), ["LI 100 100 120 100 1", "LI 100 110 120 110 1"]);
    assert!(ed.save_component_edit());
    assert_eq!(
        drawn(&ed),
        [
            "LI 10 10 30 10 1",
            "MC 50 50 0 0 project.C02",
            "LI 0 0 9 0 2"
        ]
    );
    assert_eq!(keys(&ed, "project"), ["C02"]);
    assert_all_resolved(&ed);
    ed.undo();
    assert_eq!(saved(&ed), before, "the whole edit is one step");
}

#[test]
fn what_happens_to_the_libraries_during_the_edit_can_be_undone_or_cancelled() {
    let edits: [fn(&mut Editor) -> bool; 4] = [
        |ed| ed.delete_component("project", "C01"),
        |ed| ed.rename_component_key("project", "C01", "R1"),
        |ed| ed.rename_component_key("project", "C02", "R2"),
        |ed| ed.reorder_layer(0, 2),
    ];
    for (i, edit) in edits.iter().enumerate() {
        let mut ed = editing_a_pair();
        let before = saved(&ed);
        assert!(edit(&mut ed), "{i}");
        assert_ne!(saved(&ed), before, "{i}");
        assert!(ed.cancel_component_edit());
        assert_eq!(saved(&ed), before, "{i}: cancelled");

        let mut ed = editing_a_pair();
        assert!(edit(&mut ed), "{i}");
        ed.undo();
        ed.set_tool(Tool::Line);
        drag(&mut ed, (100, 100), (100, 130));
        assert!(ed.save_component_edit(), "{i}: undone");
        assert_eq!(definition(&ed, "project", "C02").len(), 3, "{i}");
        assert_eq!(drawn(&ed)[0], "MC 10 10 0 0 project.C01", "{i}");
        assert_all_resolved(&ed);
    }
}

#[test]
fn deleting_the_component_being_edited_ends_the_edit() {
    let mut ed = editing_a_pair();
    let before = saved(&ed);
    assert!(ed.rename_component_key("project", "C02", "R2"));
    assert!(ed.delete_component("project", "R2"));
    assert_eq!(ed.editing_component(), None);
    assert_eq!(keys(&ed, "project"), ["C01"]);
    assert_eq!(
        drawn(&ed),
        [
            "MC 10 10 0 0 project.C01",
            "LI 50 50 70 50 1",
            "LI 50 60 70 60 1",
            "LI 0 0 9 0 2"
        ]
    );
    ed.undo();
    assert_eq!(saved(&ed), before);
}

#[test]
fn a_component_moved_during_its_edit_is_still_the_one_edited() {
    let mut ed = open("MC 0 0 0 0 Mine.C01");
    let mine = "[FIDOLIB Mine]\n[C01 Box]\nLI 100 100 120 100\n";
    ed.load_user_libraries(vec![fidorust_core::fcd::parse_library(mine).unwrap()]);
    assert!(ed.enter_component_edit("Mine", "C01"));
    ed.select_all();
    ed.rotate_selected();
    let edited = drawn(&ed);
    let moved = ed.move_components(&[("Mine".into(), "C01".into())], "project", "");
    assert_eq!(moved, [("project".into(), "C01".into())]);
    assert_eq!(ed.editing_component(), Some(("project", "C01")));
    assert!(ed.save_component_edit());
    assert_eq!(definition(&ed, "project", "C01"), edited);
    assert_eq!(drawn(&ed), ["MC 0 0 0 0 project.C01"]);
}

#[test]
fn a_component_used_only_by_the_project_behind_the_edit_stays_there() {
    let mut ed = open(
        "MC 0 0 0 0 project.C01\n[FIDOLIB project]\n\
         [C01 Box]\nLI 0 0 1 1\n[C02 Other]\nLI 0 0 2 2\n",
    );
    let mine = ed.create_user_library("Mine");
    assert!(ed.enter_component_edit("project", "C02"));
    ed.move_components(&[("project".into(), "C01".into())], &mine, "");
    assert!(ed.save_component_edit());
    assert_eq!(keys(&ed, "project"), ["C01", "C02"]);
    assert_all_resolved(&ed);
}

#[test]
fn layers_changed_during_the_edit_take_the_whole_project_along() {
    let mut ed = editing_a_pair();
    assert_eq!(ed.layer_object_count(2), 1, "the line on the sheet");
    assert!(ed.reorder_layer(2, 0));
    assert!(saved(&ed).contains("LD 0 0 0 1 c\r\nLD 0 0 0 1 a\r\n"));
    assert!(ed.save_component_edit());
    assert_eq!(drawn(&ed)[2], "LI 0 0 9 0");
    assert_eq!(definition(&ed, "project", "C01"), ["LI 100 100 120 100 2"]);
}

#[test]
fn the_selection_of_the_project_survives_the_edit() {
    let mut ed = editing_a_box();
    ed.add_layer().unwrap();
    ed.undo();
    assert!(ed.save_component_edit());
    assert_eq!(ed.selected(), [0]);

    let mut ed = editing_a_pair();
    assert!(ed.cancel_component_edit());
    ed.set_selected(vec![2]);
    assert!(ed.enter_component_edit("project", "C02"));
    assert!(ed.delete_component("project", "C01"));
    assert!(ed.save_component_edit());
    assert!(ed.selected().is_empty(), "the objects have other numbers");
}

#[test]
fn a_component_deleted_during_a_drag_does_not_come_back_with_its_undo() {
    let mut ed = editing_a_pair();
    assert!(ed.cancel_component_edit());
    let before = saved(&ed);
    ed.set_tool(Tool::Select);
    press(&mut ed, 5, 0);
    move_to(&mut ed, 5, 20);
    assert!(ed.delete_component("project", "C01"));
    let after = saved(&ed);
    release(&mut ed, 5, 40);
    assert_eq!(saved(&ed), after, "the drag is over");
    ed.undo();
    assert_all_resolved(&ed);
    ed.undo();
    assert_eq!(saved(&ed), before);
}

/// C01 is in C02, which is in C03.
const MATRYOSHKA: &str = "LI 0 0 9 0\n[FIDOLIB project]\n[C01 A]\nLI 100 100 120 100\n\
                          [C02 B]\nMC 100 100 0 0 project.C01\n[C03 C]\nMC 100 100 0 0 project.C02\n\
                          [C04 D]\nLI 100 100 120 100\n";

#[test]
fn a_component_does_not_go_inside_itself() {
    let mut ed = open(MATRYOSHKA);
    assert!(ed.pick_component("project.C01"), "anything goes on a sheet");
    assert!(ed.enter_component_edit("project", "C01"));
    ed.pick_component("project.C04");
    for name in ["project.C01", "PROJECT.c01", "project.C02", "project.C03"] {
        assert!(!ed.pick_component(name), "{name}");
        assert_eq!((ed.tool(), ed.pending_component()), (Tool::Select, None));
        assert!(!ed.drop_component(name, Point::new(50, 50)), "{name}");
        let lines = format!("[FIDOCAD]\nLI 0 0 5 5\nMC 0 0 0 0 {name}\n");
        assert!(!ed.paste_primitives(&lines).unwrap(), "{name}");
    }
    assert!(!ed.can_undo());
    assert_eq!(drawn(&ed), ["LI 100 100 120 100"]);
    assert!(ed.drop_component("project.C04", Point::new(50, 50)));
    assert!(ed.drop_component("080", Point::new(60, 50)));
    assert_eq!(drawn(&ed).len(), 3);
    assert!(ed.save_component_edit());
    assert_eq!(ed.pending_component(), Some("project.C01"), "as before");
}

/// Its copy in the project library is still the same component.
#[test]
fn a_user_component_does_not_go_inside_itself() {
    let mut ed = open_with_user_library(
        "[FIDOLIB project]\n[R1 Mine]\nLI 0 0 1 1\n",
        "[R1 Mine]\nLI 0 0 1 1\n",
    );
    assert!(ed.enter_component_edit("Mine", "R1"));
    assert!(!ed.drop_component("Mine.R1", Point::new(0, 0)));
    ed.cancel_component_edit();
    assert!(ed.enter_component_edit("project", "R1"));
    assert!(!ed.drop_component("Mine.R1", Point::new(0, 0)));
}
