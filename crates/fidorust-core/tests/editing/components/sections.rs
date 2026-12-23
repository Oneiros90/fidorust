//! Sections of the project library.

use fidorust_core::Editor;

use crate::support::{drawn, open, open_with_user_library, saved};

const THREE: &str = "MC 10 10 0 0 project.C01\n[FIDOLIB project]\n[C01 Relay]\nLI 0 0 1 1\n\
                     [C02 Lamp]\nLI 0 0 2 2\n[C03 Fuse]\nLI 0 0 3 3\n";

fn items(stem: &str, keys: &[&str]) -> Vec<(String, String)> {
    keys.iter().map(|k| (stem.into(), (*k).into())).collect()
}

/// Sections of the project library with the keys of their components, as the panel lists them.
fn tree(ed: &Editor) -> Vec<String> {
    let tree = ed.libs().tree();
    let project = tree.iter().find(|l| l.stem == "project").unwrap();
    let sections = project.categories.iter().map(|section| {
        let keys = section.components.iter().map(|c| c.key.as_str());
        format!("{}: {}", section.name, keys.collect::<Vec<_>>().join(" "))
    });
    sections.collect()
}

fn move_to_section(ed: &mut Editor, keys: &[&str], section: &str) {
    let items = items("project", keys);
    assert_eq!(ed.move_components(&items, "project", section), items);
}

#[test]
fn sections_and_their_components_are_saved() {
    let mut ed = open(THREE);
    assert_eq!(ed.create_section("Power").as_deref(), Some("Power"));
    assert_eq!(ed.create_section("Empty").as_deref(), Some("Empty"));
    // The first component moves: the loose ones after it must not end up in its section.
    move_to_section(&mut ed, &["C01"], "Power");
    let expected = [": C02 C03", "Power: C01", "Empty: "];
    assert_eq!(tree(&ed), expected);

    let text = saved(&ed);
    let mut again = open("");
    again.load_text(&text).unwrap();
    assert_eq!(tree(&again), expected);
    assert_eq!(saved(&again), text);
}

#[test]
fn a_library_with_only_an_empty_section_is_saved() {
    let mut ed = open("");
    ed.create_section("Later").unwrap();
    assert!(saved(&ed).ends_with("[FIDOLIB project]\r\n{Later}\r\n"));
    assert!(ed.clear_project_library());
    assert!(tree(&ed).is_empty());
    assert!(!saved(&ed).contains("FIDOLIB"));
}

#[test]
fn names_are_unique_and_safe_to_write() {
    let mut ed = open("");
    assert_eq!(ed.create_section(" {A}\n ").as_deref(), Some("A"));
    assert_eq!(ed.create_section("A").as_deref(), Some("A 2"));
    assert_eq!(ed.create_section(" {} "), None);
    assert!(!ed.rename_section("A 2", "A"), "taken");
    assert!(!ed.rename_section("A 2", "  "), "empty");
    assert!(!ed.rename_section("Nope", "B"), "unknown");
    assert!(ed.rename_section("A 2", "B"));
    assert_eq!(tree(&ed), ["A: ", "B: "]);
}

#[test]
fn renaming_and_deleting_a_section_keeps_its_components() {
    let mut ed = open(THREE);
    ed.create_section("Power").unwrap();
    move_to_section(&mut ed, &["C01", "C03"], "Power");
    assert!(ed.rename_section("Power", "Mains"));
    assert_eq!(tree(&ed), [": C02", "Mains: C01 C03"]);
    assert!(ed.delete_section("Mains"));
    assert_eq!(tree(&ed), [": C01 C02 C03"]);
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.C01"]);
    assert!(!ed.delete_section("Mains"));
}

#[test]
fn moving_many_components_is_one_undo_step() {
    let mut ed = open(THREE);
    ed.create_section("Power").unwrap();
    move_to_section(&mut ed, &["C01", "C02", "C03"], "Power");
    assert_eq!(tree(&ed), ["Power: C01 C02 C03"]);
    ed.undo();
    assert_eq!(tree(&ed), [": C01 C02 C03", "Power: "]);
    ed.redo();
    assert_eq!(tree(&ed), ["Power: C01 C02 C03"]);
}

#[test]
fn moves_that_change_nothing_leave_no_undo_step() {
    let mut ed = open(THREE);
    let mut nothing_moves = |from: &str, key: &str, to: &str, section: &str| {
        let moved = ed.move_components(&items(from, &[key]), to, section);
        assert!(
            moved.is_empty() && !ed.can_undo(),
            "{from} {key} {to} {section}"
        );
    };
    nothing_moves("project", "C01", "project", "");
    nothing_moves("project", "C01", "project", "Nope");
    nothing_moves("project", "C09", "project", "");
    nothing_moves("project", "C01", "stdlib", "");
    nothing_moves("stdlib", "080", "project", "");
}

#[test]
fn components_leave_their_section_when_they_change_library() {
    let mut ed = open_with_user_library(THREE, "");
    ed.create_section("Power").unwrap();
    move_to_section(&mut ed, &["C02", "C03"], "Power");
    let moved = ed.move_components(&items("project", &["C02", "C03"]), "Mine", "");
    assert_eq!(moved, items("Mine", &["C02", "C03"]));
    assert!(ed
        .libs()
        .library("Mine")
        .unwrap()
        .section_names()
        .is_empty());

    let back = ed.move_components(&items("Mine", &["C03"]), "project", "Power");
    assert_eq!(back, items("project", &["C03"]));
    assert_eq!(tree(&ed), [": C01", "Power: C03"]);
}

#[test]
fn placing_a_user_component_does_not_bring_its_section() {
    let mut ed = open_with_user_library("", "{Passive}\n[R1 Resistor]\nLI 0 0 1 1\n");
    ed.drop_component("Mine.R1", fidorust_core::Point::new(20, 20));
    assert_eq!(tree(&ed), [": R1"]);
}

#[test]
fn importing_a_project_merges_its_sections() {
    let mut ed = open(THREE);
    ed.create_section("Power").unwrap();
    ed.import_fcd_sheets("[FIDOCAD]\n[FIDOLIB project]\n{Power}\n[X1 Plug]\nLI 0 0 1 1\n{Spare}\n")
        .unwrap();
    assert_eq!(tree(&ed), [": C01 C02 C03", "Power: X1", "Spare: "]);
}
