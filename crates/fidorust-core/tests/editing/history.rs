//! Undo and redo.

use fidorust_core::PropPatch;

use crate::support::{assert_one_undo_step, drawn, open, saved};

#[test]
fn every_command_is_one_undo_step() {
    let text = "[FIDOSHEET A]\nRV 0 0 10 10\nMC 50 50 0 0 project.C01\n[FIDOSHEET B]\n\
                [FIDOLIB project]\n[C01 Box]\nLI 100 100 120 100\n";
    let edits: [fn(&mut fidorust_core::Editor); 14] = [
        |ed| {
            let patch = PropPatch {
                filled: Some(true),
                ..Default::default()
            };
            assert!(ed.apply_selection_props_patch(&patch));
        },
        |ed| ed.set_grid(10, 8),
        |ed| ed.set_snap(1, 2),
        |ed| ed.set_hide_component_origin(false),
        |ed| ed.delete_selected(),
        |ed| ed.rotate_selected(),
        |ed| ed.split_selected_components(),
        |ed| {
            ed.add_layer().unwrap();
        },
        |ed| assert!(ed.delete_layer(2, None)),
        |ed| assert!(ed.set_layer_name(0, "Wires".into())),
        |ed| assert!(ed.rename_sheet(1, "PCB")),
        |ed| assert!(ed.delete_sheet(1)),
        |ed| assert!(ed.delete_component("project", "C01")),
        |ed| assert!(ed.rename_component("project", "C01", "Crate")),
    ];
    for edit in edits {
        let mut ed = open(text);
        ed.set_selected(vec![0, 1]);
        assert_one_undo_step(&mut ed, edit);
    }
}

#[test]
fn edits_that_change_nothing_are_not_undone() {
    let mut ed = open("LI 0 0 40 0");
    ed.set_grid(5, 5);
    ed.set_hide_component_origin(true);
    ed.delete_selected();
    ed.rotate_selected();
    ed.mirror_selected();
    let name = ed.doc().layers.get(0).unwrap().name.clone();
    assert!(!ed.set_layer_name(0, name));
    assert!(ed.rename_sheet(0, "Foglio 1"));
    assert!(!ed.can_undo());
}

#[test]
fn the_colours_given_in_a_row_to_a_layer_are_one_step() {
    let mut ed = open("");
    let color = |ed: &fidorust_core::Editor| ed.doc().layers.get(0).unwrap().color;
    let original = color(&ed);
    assert!(ed.set_layer_color(0, [1, 2, 3, 128]));
    assert!(ed.set_layer_color(0, [4, 5, 6, 64]));
    assert!(!ed.set_layer_color(0, [4, 5, 6, 64]));
    assert_eq!(color(&ed), [4, 5, 6, 64]);
    ed.undo();
    assert_eq!(color(&ed), original);
    assert!(!ed.can_undo());
}

#[test]
fn undo_on_one_sheet_leaves_the_others_alone() {
    let mut ed = open("[FIDOSHEET A]\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3");
    ed.select_all();
    ed.delete_selected();
    assert!(ed.sheet_is_empty(0) && !ed.sheet_is_empty(1));
    ed.set_pane_sheet(0, 1);
    ed.undo();
    assert!(!ed.sheet_is_empty(0) && !ed.sheet_is_empty(1));
}

#[test]
fn opening_a_drawing_forgets_the_history() {
    let mut ed = open("");
    ed.set_grid(10, 10);
    ed.set_grid(20, 20);
    ed.undo();
    assert!(ed.can_undo() && ed.can_redo());
    ed.load_text("[FIDOCAD]\nLI 1 2 3 4\n").unwrap();
    assert!(!ed.can_undo() && !ed.can_redo());
    assert_eq!(drawn(&ed), ["LI 1 2 3 4"]);
}

#[test]
fn a_new_edit_forgets_what_was_undone() {
    let mut ed = open("");
    ed.set_grid(10, 10);
    ed.undo();
    ed.set_grid(20, 20);
    assert!(!ed.can_redo());
    let after = saved(&ed);
    ed.redo();
    assert_eq!(saved(&ed), after);
}

#[test]
fn a_file_that_cannot_be_read_changes_nothing() {
    let mut ed = open("LI 0 0 40 0");
    ed.set_grid(10, 10);
    assert!(ed.load_text("[FIDOLIB x]").is_err());
    assert!(ed.can_undo());
    assert_eq!(drawn(&ed), ["LI 0 0 40 0"]);
}
