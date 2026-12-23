//! Sheets of the project, and those imported from other files.

use fidorust_core::Editor;

use crate::support::{assert_one_undo_step, definition, drawn, fcd_lines, keys, open};

const TWO: &str = "[FIDOSHEET A]\nPS 7 7 2 2\nLI 0 0 1 1\n[FIDOSHEET B]\nLI 2 2 3 3";

fn sheet(ed: &Editor, index: usize) -> Vec<String> {
    fcd_lines(&ed.doc().sheets[index].primitives)
}

#[test]
fn new_sheets_are_shown_and_take_the_grid_of_the_one_in_view() {
    let mut ed = open(TWO);
    let new = ed.add_sheet_on(0);
    assert_eq!((new, ed.pane_sheet_index(0)), (2, 2));
    assert_eq!(ed.sheet_names(), ["A", "B", "Foglio 3"]);
    assert_eq!((ed.doc().grid, ed.doc().snap), (7, 2));
    assert!(ed.sheet_is_empty(2));
}

#[test]
fn copies_go_last() {
    let mut ed = open(TWO);
    ed.set_locale("en");
    assert_eq!(ed.duplicate_sheet_on(0, 0), Some(2));
    assert_eq!(ed.sheet_names(), ["A", "B", "A copy"]);
    assert_eq!(sheet(&ed, 2), ["LI 0 0 1 1"]);
    assert_eq!(ed.pane_sheet_index(0), 2);
    assert_eq!(ed.duplicate_sheet_on(0, 9), None);
}

#[test]
fn an_empty_project_follows_the_language() {
    let mut ed = open("");
    ed.set_locale("en");
    assert_eq!(ed.sheet_names(), ["Sheet 1"]);
    ed.set_locale("it");
    assert_eq!(ed.sheet_names(), ["Foglio 1"]);
    let mut ed = open("LI 0 0 1 1");
    ed.set_locale("en");
    assert_eq!(ed.sheet_names(), ["Foglio 1"], "not empty");
}

#[test]
fn names_are_unique() {
    let mut ed = open(TWO);
    assert!(!ed.rename_sheet(1, " a "), "taken");
    assert!(!ed.rename_sheet(1, "  "), "empty");
    assert!(!ed.rename_sheet(2, "C"), "no such sheet");
    assert!(ed.rename_sheet(1, " PC]B\n"));
    assert_eq!(ed.sheet_names(), ["A", "PCB"]);
}

#[test]
fn the_view_follows_the_deleted_and_the_reordered() {
    let mut ed = open("[FIDOSHEET A]\n[FIDOSHEET B]\n[FIDOSHEET C]\nLI 2 2 3 3");
    ed.set_split(true);
    ed.set_pane_sheet(0, 2);
    ed.set_pane_sheet(1, 1);
    let shown = |ed: &Editor| [0, 1].map(|pane| ed.pane_sheet(pane).name.clone());
    assert!(ed.reorder_sheets(2, 0));
    assert_eq!(ed.sheet_names(), ["C", "A", "B"]);
    assert_eq!(shown(&ed), ["C", "B"]);
    assert!(ed.delete_sheet(1));
    assert_eq!(shown(&ed), ["C", "B"]);
    assert_eq!(drawn(&ed), ["LI 2 2 3 3"]);
    assert!(ed.delete_sheet(1), "the last one, on the other pane");
    assert_eq!(shown(&ed), ["C", "C"]);
    assert!(!ed.delete_sheet(0), "the only one");
    assert!(!ed.reorder_sheets(0, 1));
}

#[test]
fn the_sheet_in_view_can_be_saved_alone() {
    let mut ed = open(TWO);
    ed.set_pane_sheet(0, 1);
    let alone = ed.isolate_active_sheet_doc();
    assert_eq!(alone.sheets.len(), 1);
    assert_eq!(fcd_lines(&alone.primitives), ["LI 2 2 3 3"]);
}

#[test]
fn imported_sheets_are_added_with_other_names() {
    let mut ed = open("LI 0 0 1 0");
    let text = "[FIDOCAD]\n[FIDOSHEET foglio 1]\nLI 1 1 2 2\n[FIDOSHEET B]\nLI 3 3 4 4 6\n\
                [FIDOEXT pcb]\nnote";
    assert_one_undo_step(&mut ed, |ed| {
        assert_eq!(ed.import_fcd_sheets(text).unwrap(), 1);
    });
    assert_eq!(ed.sheet_names(), ["Foglio 1", "foglio 1 2", "B"]);
    assert_eq!(sheet(&ed, 0), ["LI 0 0 1 0"]);
    assert_eq!(sheet(&ed, 1), ["LI 1 1 2 2"]);
    assert_eq!(sheet(&ed, 2), ["LI 3 3 4 4 6"]);
    assert_eq!(ed.doc().layers.len(), 7, "there is a layer for each object");
    assert_eq!(ed.doc().pcb_ext_lines, ["note"]);
}

#[test]
fn the_first_imported_sheet_is_shown() {
    let mut ed = open("LI 0 0 1 0");
    ed.set_split(true);
    ed.focus_pane(1);
    ed.import_fcd_sheets("[FIDOCAD]\nLI 1 1 2 2").unwrap();
    assert_eq!([0, 1].map(|pane| ed.pane_sheet_index(pane)), [0, 1]);
}

#[test]
fn imported_components_get_a_free_key_and_name() {
    let mut ed = open("MC 0 0 0 0 project.C01\n[FIDOLIB project]\n[C01 Relay]\nLI 5 5 15 5\n");
    ed.import_fcd_sheets(
        "[FIDOCAD]\nMC 0 0 0 0 project.C01\n\
         [FIDOLIB project]\n[C01 Relay]\nLI 0 0 1 1\n[C02 Pair]\nMC 0 0 0 0 project.C01\n",
    )
    .unwrap();
    assert_eq!(sheet(&ed, 0), ["MC 0 0 0 0 project.C01"]);
    assert_eq!(sheet(&ed, 1), ["MC 0 0 0 0 project.C03"]);
    assert_eq!(keys(&ed, "project"), ["C01", "C03", "C02"]);
    assert_eq!(definition(&ed, "project", "C01"), ["LI 5 5 15 5"]);
    assert_eq!(
        definition(&ed, "project", "C02"),
        ["MC 0 0 0 0 project.C03"]
    );
    let project = ed.libs().project().unwrap();
    assert_eq!(project.find("C03").unwrap().name, "Relay 2");
}

#[test]
fn imported_objects_stay_on_their_layers() {
    let mut ed = open("LD 0 0 0 1 Wires\nLD 9 9 9 1 Copper\nLI 0 0 1 0 1");
    let text = "[FIDOCAD]\nLD 5 5 5 1 copper\nLD 6 6 6 1 Unused\nLD 7 7 7 0 80 Notes\n\
                LI 1 1 2 2\nLI 3 3 4 4 2\nMC 0 0 0 0 project.C01\n\
                [FIDOLIB project]\n[C01 A]\nLI 5 5 6 6 2\nLI 5 5 6 6\n";
    assert_one_undo_step(&mut ed, |ed| {
        ed.import_fcd_sheets(text).unwrap();
    });
    let layers: Vec<_> = ed.doc().layers.iter().collect();
    let names: Vec<&str> = layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Wires", "Copper", "Notes"]);
    assert_eq!((layers[1].color, layers[1].show), ([9, 9, 9, 255], true));
    assert_eq!((layers[2].color, layers[2].show), ([7, 7, 7, 80], false));
    assert_eq!(
        sheet(&ed, 1),
        ["LI 1 1 2 2 1", "LI 3 3 4 4 2", "MC 0 0 0 0 project.C01"]
    );
    assert_eq!(
        definition(&ed, "project", "C01"),
        ["LI 5 5 6 6 2", "LI 5 5 6 6 1"]
    );
}

#[test]
fn imported_common_nodes_join_those_of_the_project() {
    let mut ed = open(
        "CN 045 | project.C01\nMC 0 0 0 0 project.C01\n[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1\n",
    );
    let text = "[FIDOCAD]\nCN project.C01 | 045\nCN 040\nMC 0 0 0 0 project.C01\n\
                [FIDOLIB project]\n[C01 B]\nLI 0 0 2 2\n";
    assert_one_undo_step(&mut ed, |ed| {
        ed.import_fcd_sheets(text).unwrap();
    });
    assert_eq!(sheet(&ed, 1), ["MC 0 0 0 0 project.C02"]);
    let groups: Vec<String> = ed
        .doc()
        .common_node_groups
        .iter()
        .map(|g| g.join(" "))
        .collect();
    assert_eq!(groups, ["045 project.C01 project.C02", "040"]);
}

#[test]
fn nothing_is_imported_while_a_component_is_edited() {
    let mut ed = open("[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1\n");
    assert!(ed.enter_component_edit("project", "C01"));
    let err = ed.import_fcd_sheets("[FIDOCAD]\nLI 0 0 1 1\n").unwrap_err();
    assert_eq!(err.to_string(), "cannot import while editing a component");
    assert_eq!(ed.sheet_count(), 1);
    assert_eq!(ed.add_sheet_on(0), 0);
    assert_eq!(ed.sheet_count(), 1);
}

#[test]
fn a_file_that_cannot_be_read_imports_nothing() {
    let mut ed = open("");
    assert!(ed.import_fcd_sheets("[FIDOLIB x]").is_err());
    assert_eq!(ed.sheet_count(), 1);
    assert!(!ed.can_undo());
}
