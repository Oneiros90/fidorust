//! Sections of the project library, and moving components into them.

use fidorust_core::library::PROJECT_STEM;
use fidorust_core::parse::{builtin_libraries, parse_document_with_project_library, parse_library};
use fidorust_core::serialize::{serialize_document, serialize_library};
use fidorust_core::{Editor, Point, Primitive, Tool};

const THREE: &str = "\
[FIDOCAD]
MC 10 10 0 0 project.C01
[FIDOLIB project]
[C01 Relay]
LI 0 0 1 1
[C02 Lamp]
LI 0 0 2 2
[C03 Fuse]
LI 0 0 3 3
";

fn editor(text: &str) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(text).unwrap();
    ed
}

fn items(stem: &str, keys: &[&str]) -> Vec<(String, String)> {
    keys.iter().map(|k| (stem.into(), (*k).into())).collect()
}

/// Section name and component keys, as the library panel lists them.
fn tree(ed: &Editor) -> Vec<(String, Vec<String>)> {
    let tree = ed.libs().tree();
    let project = tree.iter().find(|l| l.stem == PROJECT_STEM).unwrap();
    project
        .categories
        .iter()
        .map(|c| {
            let keys = c.components.iter().map(|i| i.key.clone()).collect();
            (c.name.clone(), keys)
        })
        .collect()
}

fn entry(name: &str, keys: &[&str]) -> (String, Vec<String>) {
    (name.into(), keys.iter().map(|k| k.to_string()).collect())
}

fn save(ed: &Editor) -> String {
    serialize_document(ed.doc(), Some(ed.libs()))
}

#[test]
fn sections_and_their_components_roundtrip() {
    let mut ed = editor(THREE);
    assert_eq!(ed.create_section("Power").as_deref(), Some("Power"));
    assert_eq!(ed.create_section("Empty").as_deref(), Some("Empty"));
    // The first component moves: the loose ones after it must not end up in its section.
    ed.move_components(&items(PROJECT_STEM, &["C01"]), PROJECT_STEM, "Power");
    let expected = [
        entry("", &["C02", "C03"]),
        entry("Power", &["C01"]),
        entry("Empty", &[]),
    ];
    assert_eq!(tree(&ed), expected);

    let text = save(&ed);
    let again = editor(&text);
    assert_eq!(tree(&again), expected);
    assert_eq!(save(&again), text);
}

#[test]
fn a_project_with_only_an_empty_section_keeps_it() {
    let mut ed = editor("[FIDOCAD]\n");
    ed.create_section("Later").unwrap();
    let (_, project) = parse_document_with_project_library(&save(&ed)).unwrap();
    assert_eq!(project.unwrap().sections, ["Later"]);
}

#[test]
fn section_names_are_unique_and_safe_to_write() {
    let mut ed = editor("[FIDOCAD]\n");
    assert_eq!(ed.create_section(" {A}\n ").as_deref(), Some("A"));
    assert_eq!(ed.create_section("A").as_deref(), Some("A 2"));
    assert_eq!(ed.create_section(" {} "), None);
    assert!(!ed.rename_section("A 2", "A"), "taken");
    assert!(!ed.rename_section("A 2", "  "), "empty");
    assert!(!ed.rename_section("Nope", "B"), "unknown");
    assert!(ed.rename_section("A 2", "B"));
    assert_eq!(tree(&ed), [entry("A", &[]), entry("B", &[])]);
}

#[test]
fn renaming_and_deleting_a_section_keeps_its_components() {
    let mut ed = editor(THREE);
    ed.create_section("Power").unwrap();
    ed.move_components(&items(PROJECT_STEM, &["C01", "C03"]), PROJECT_STEM, "Power");
    assert!(ed.rename_section("Power", "Mains"));
    assert_eq!(
        tree(&ed),
        [entry("", &["C02"]), entry("Mains", &["C01", "C03"])]
    );
    assert!(ed.delete_section("Mains"));
    assert_eq!(tree(&ed), [entry("", &["C01", "C02", "C03"])]);
    assert!(ed.doc().primitives[0].is_component());
    assert!(!ed.delete_section("Mains"));
}

#[test]
fn moving_many_components_is_one_undo_step() {
    let mut ed = editor(THREE);
    ed.create_section("Power").unwrap();
    let all = items(PROJECT_STEM, &["C01", "C02", "C03"]);
    assert_eq!(ed.move_components(&all, PROJECT_STEM, "Power"), all);
    assert_eq!(tree(&ed), [entry("Power", &["C01", "C02", "C03"])]);
    ed.undo();
    assert_eq!(
        tree(&ed),
        [entry("", &["C01", "C02", "C03"]), entry("Power", &[])]
    );
    ed.redo();
    assert_eq!(tree(&ed), [entry("Power", &["C01", "C02", "C03"])]);
}

#[test]
fn moves_that_change_nothing_leave_no_undo_step() {
    let mut ed = editor(THREE);
    let one = items(PROJECT_STEM, &["C01"]);
    assert!(ed.move_components(&one, PROJECT_STEM, "").is_empty());
    assert!(ed.move_components(&one, PROJECT_STEM, "Nope").is_empty());
    assert!(ed.move_components(&one, "stdlib", "").is_empty());
    let builtin = items("stdlib", &["080"]);
    assert!(ed.move_components(&builtin, PROJECT_STEM, "").is_empty());
    assert!(!ed.can_undo());
}

#[test]
fn components_leave_their_section_when_they_change_library() {
    let mut ed = editor(THREE);
    ed.create_section("Power").unwrap();
    let dest = ed.create_user_library("Mine");
    ed.move_components(&items(PROJECT_STEM, &["C02", "C03"]), PROJECT_STEM, "Power");
    let moved = ed.move_components(&items(PROJECT_STEM, &["C02", "C03"]), &dest, "");
    assert_eq!(moved, items(&dest, &["C02", "C03"]));
    assert!(ed.libs().library(&dest).unwrap().sections.is_empty());

    let back = ed.move_components(&items(&dest, &["C03"]), PROJECT_STEM, "Power");
    assert_eq!(back, items(PROJECT_STEM, &["C03"]));
    assert_eq!(tree(&ed), [entry("", &["C01"]), entry("Power", &["C03"])]);
}

#[test]
fn placing_a_user_component_does_not_bring_its_category() {
    let mut ed = editor("[FIDOCAD]\n");
    let lib = parse_library("[FIDOLIB Mine]\n{Passive}\n[R1 Resistor]\nLI 0 0 1 1\n").unwrap();
    ed.import_library(lib);
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("Mine.R1".into()));
    ed.pointer_down(Point::new(20, 20), (20.0, 20.0), false, false);
    assert_eq!(tree(&ed), [entry("", &["R1"])]);
}

#[test]
fn importing_a_project_merges_its_sections() {
    let mut ed = editor(THREE);
    ed.create_section("Power").unwrap();
    ed.import_fcd_sheets("[FIDOCAD]\n[FIDOLIB project]\n{Power}\n[X1 Plug]\nLI 0 0 1 1\n{Spare}\n")
        .unwrap();
    assert_eq!(
        tree(&ed),
        [
            entry("", &["C01", "C02", "C03"]),
            entry("Power", &["X1"]),
            entry("Spare", &[]),
        ]
    );
}

#[test]
fn clearing_the_project_library_removes_its_sections() {
    let mut ed = editor("[FIDOCAD]\n");
    ed.create_section("Power").unwrap();
    assert!(ed.clear_project_library());
    assert!(tree(&ed).is_empty());
    assert!(!save(&ed).contains("FIDOLIB"));
}

#[test]
fn library_files_keep_their_categories() {
    let text = "[FIDOLIB Mine]\r\n[A1 Loose]\r\nLI 0 0 1 1\r\n{One}\r\n[B1 In]\r\n{Two}\r\n";
    let lib = parse_library(text).unwrap();
    assert_eq!(serialize_library(&lib), text);
}

#[test]
fn a_component_that_is_gone_cannot_be_placed() {
    let mut ed = editor(THREE);
    ed.set_tool(Tool::Component);
    ed.set_pending_component(Some("project.C02".into()));
    ed.create_section("Power").unwrap();
    assert_eq!(ed.tool(), Tool::Component, "still there");
    ed.delete_component(PROJECT_STEM, "C02");
    assert_eq!(ed.tool(), Tool::Select);
    assert_eq!(ed.pending_component(), None);
    ed.pointer_down(Point::new(50, 50), (50.0, 50.0), false, false);
    assert!(matches!(
        ed.doc().primitives.as_slice(),
        [Primitive::Component(_)]
    ));
}
