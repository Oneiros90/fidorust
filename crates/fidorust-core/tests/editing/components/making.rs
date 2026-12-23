//! Components made from what is on the sheet, renamed and deleted.

use fidorust_core::PROJECT_STEM;

use crate::support::{definition, drawn, keys, open, open_with_user_library, saved};

const BOX: &str = "[FIDOLIB project]\n[C01 Box]\nLI 100 100 120 100\n";

#[test]
fn an_instance_takes_the_place_of_the_selection() {
    let mut ed = open("LI 10 20 30 20\nLI 10 40 30 40 1\nSA 90 90");
    ed.set_layer(2);
    ed.set_selected(vec![0, 1]);
    let created = ed.create_component_from_selection(PROJECT_STEM, "Two lines");
    assert_eq!(created, Some(("project".into(), "C01".into())));
    assert_eq!(drawn(&ed), ["SA 90 90", "MC 10 20 0 0 project.C01 2"]);
    assert_eq!(ed.selected(), [1]);
    assert_eq!(
        definition(&ed, "project", "C01"),
        ["LI 100 100 120 100", "LI 100 120 120 120 1"],
        "from the corner of the selection, on the same layers"
    );
    let project = ed.libs().project().unwrap();
    assert_eq!(project.find("C01").unwrap().name, "Two lines");
    ed.undo();
    assert_eq!(drawn(&ed).len(), 3);
    assert!(keys(&ed, "project").is_empty());
}

#[test]
fn a_component_needs_a_selection_and_a_library_to_go_to() {
    let mut ed = open("LI 0 0 9 0");
    assert_eq!(ed.create_component_from_selection("project", "A"), None);
    ed.set_selected(vec![0]);
    assert_eq!(ed.create_component_from_selection("stdlib", "A"), None);
    assert_eq!(ed.create_component_from_selection("nowhere", "A"), None);
    assert!(!ed.can_undo());
}

#[test]
fn one_made_in_a_user_library_is_placed_as_a_project_copy() {
    let mut ed = open("LI 5 5 15 5 1");
    let mine = ed.create_user_library("Mine");
    ed.set_selected(vec![0]);
    let created = ed.create_component_from_selection(&mine, "Box");
    assert_eq!(created, Some((mine.clone(), "C01".into())));
    assert_eq!(drawn(&ed), ["MC 5 5 0 0 project.C01 0"]);
    for stem in [mine.as_str(), "project"] {
        assert_eq!(definition(&ed, stem, "C01"), ["LI 100 100 110 100 1"]);
    }
}

/// It would take the place of a missing component, even inside itself, or join a common node.
#[test]
fn a_new_component_does_not_answer_to_a_name_in_use() {
    let mut ed = open(
        "CN 045 | project.C02\nLI 0 0 9 0\nMC 0 0 0 0 project.c01\n[FIDOLIB project]\n\
         [C04 Box]\nMC 100 100 0 0 C03\n",
    );
    ed.select_all();
    let created = ed.create_component_from_selection("project", "New");
    assert_eq!(created, Some(("project".into(), "C05".into())));
    assert!(ed.libs().lookup("project.C01").is_none(), "still missing");

    let mut ed = open("LI 0 0 9 0\nMC 0 0 0 0 project.C01\n");
    let mine = ed.create_user_library("Mine");
    ed.select_all();
    let created = ed.create_component_from_selection(&mine, "New");
    assert_eq!(created, Some((mine, "C01".into())));
    assert_eq!(keys(&ed, "project"), ["C02"], "nor does its copy");
}

#[test]
fn it_is_saved_with_the_project() {
    let mut ed = open("LI 5 5 15 5");
    ed.set_selected(vec![0]);
    ed.create_component_from_selection("project", "Box")
        .unwrap();
    let text = saved(&ed);
    assert!(text.contains("MC 5 5 0 0 project.C01 0\r\n"));
    assert!(text.ends_with("[FIDOLIB project]\r\n[C01 Box]\r\nLI 100 100 110 100\r\n"));
}

#[test]
fn changing_the_key_renames_the_instances() {
    let inner = "[In Inner]\nMC 100 100 0 0 PROJECT.c01\n";
    let mut ed = open(&format!("MC 0 0 0 0 project.C01\n{BOX}{inner}"));
    ed.pick_component("project.C01");
    assert!(ed.rename_component_key("project", "C01", " R42 "));
    assert_eq!(keys(&ed, "project"), ["R42", "In"]);
    assert_eq!(drawn(&ed), ["MC 0 0 0 0 project.R42"]);
    assert_eq!(
        definition(&ed, "project", "In"),
        ["MC 100 100 0 0 project.R42"]
    );
    assert_eq!(ed.pending_component(), Some("project.R42"));
}

#[test]
fn unusable_keys_and_names_are_refused() {
    let mut ed = open(&format!("{BOX}[C02 Other]\n"));
    for key in ["", "a b", "a.b", "a[b]", "C01", "c02"] {
        assert!(!ed.rename_component_key("project", "C01", key), "{key:?}");
    }
    assert!(!ed.rename_component_key("project", "C09", "R1"));
    assert!(!ed.rename_component_key("stdlib", "080", "R1"));
    assert!(!ed.rename_component("project", "C01", "  "));
    assert!(!ed.rename_component("project", "C01", "Box"), "same name");
    assert!(!ed.rename_component("stdlib", "080", "R"));
    assert!(!ed.can_undo());
    assert!(ed.rename_component_key("project", "C01", "c01"), "its own");
    assert!(ed.rename_component("project", "c01", "Crate"));
    assert!(saved(&ed).contains("[c01 Crate]"));
}

#[test]
fn deleting_it_leaves_the_parts_of_its_instances() {
    let mut ed = open(&format!("MC 0 0 0 0 project.C01\nMC 0 5 0 0 080\n{BOX}"));
    ed.pick_component("project.C01");
    assert!(ed.delete_component("project", "C01"));
    assert_eq!(drawn(&ed), ["LI 0 0 20 0", "MC 0 5 0 0 080"]);
    assert!(keys(&ed, "project").is_empty());
    assert_eq!(ed.pending_component(), None, "nothing to place");
    assert!(!ed.delete_component("project", "C01"));
    assert!(!ed.delete_component("stdlib", "080"));
}

#[test]
fn splitting_leaves_the_components_inside() {
    let outer = "[Out Outer]\nMC 100 100 1 0 project.C01\nLI 100 100 100 130 2\n";
    let mut ed = open(&format!(
        "MC 0 0 0 0 project.Out\nLI 50 50 60 60\n{BOX}{outer}"
    ));
    ed.set_selected(vec![1]);
    assert!(!ed.can_split_component());
    ed.split_selected_components();
    assert!(!ed.can_undo());
    ed.select_all();
    ed.split_selected_components();
    assert_eq!(
        drawn(&ed),
        ["LI 0 0 0 20", "LI 0 0 0 30 2", "LI 50 50 60 60"],
    );
    assert_eq!(ed.selected(), [0, 1, 2]);
}

#[test]
fn the_component_of_the_selection_is_found_in_the_libraries() {
    let mut ed = open("MC 50 50 0 0 080\nMC 0 0 0 0 080\nLI 0 0 10 0\nMC 0 0 0 0 nowhere.1");
    let found = |ed: &mut fidorust_core::Editor, selected: &[usize]| {
        ed.set_selected(selected.to_vec());
        ed.selected_library_component()
    };
    assert_eq!(found(&mut ed, &[]), None);
    let (stem, key, name) = found(&mut ed, &[0, 1]).unwrap();
    assert_eq!((stem.as_str(), key.as_str()), ("stdlib", "080"));
    assert!(name.to_lowercase().contains("resist"), "{name}");
    assert_eq!(found(&mut ed, &[0, 2]), None, "mixed");
    assert_eq!(found(&mut ed, &[2]), None);
    assert_eq!(found(&mut ed, &[3]), None, "unknown");
}

#[test]
fn layers_other_drawings_may_use_for_something_else() {
    let mut ed = open_with_user_library(
        "[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1 1\n",
        "[Up A]\nLI 0 0 1 1 1\n[Zero B]\nLI 0 0 1 1\nMC 0 0 0 0 080\n",
    );
    assert!(ed.local_component_uses_nonzero_layers("Mine", "Up"));
    assert!(!ed.local_component_uses_nonzero_layers("Mine", "Zero"));
    assert!(
        !ed.local_component_uses_nonzero_layers("project", "C01"),
        "it goes with them"
    );
    assert!(!ed.editing_local_component_uses_nonzero_layers());
    assert!(ed.enter_component_edit("Mine", "Up"));
    assert!(ed.editing_local_component_uses_nonzero_layers());
}
