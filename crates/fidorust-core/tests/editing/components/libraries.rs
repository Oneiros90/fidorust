//! User libraries and the one of the project.

use fidorust_core::fcd::parse_library;
use fidorust_core::library::expand_primitive;
use fidorust_core::LibraryKind;

use crate::support::{definition, drawn, fcd_lines, keys, open, open_with_user_library, saved};

const BOX: &str = "[C01 Box]\nLI 100 100 104 100\n";

#[test]
fn at_first_there_are_the_standard_ones_and_an_empty_project_library() {
    let ed = open("");
    assert!(ed.libs().project().unwrap().is_empty());
    assert_eq!(ed.libs().user_libraries().count(), 0);
    assert!(ed.libs().lookup("080").is_some());
}

#[test]
fn new_libraries_get_a_free_name() {
    let mut ed = open("");
    assert_eq!(ed.create_user_library(" My parts "), "My parts");
    assert_eq!(ed.create_user_library("My parts"), "My parts 2");
    let titles: Vec<_> = ed.libs().user_libraries().map(|l| &l.name).collect();
    assert_eq!(titles, ["My parts", "My parts 2"]);
}

#[test]
fn an_imported_library_is_called_as_its_title_and_its_file() {
    let mut ed = open("MC 40 50 2 1 Solid state.CS11\nMC 0 0 0 0 ihjh.CS11");
    let mut lib = parse_library("[FIDOLIB Solid state]\n[CS11 Op-amp]\nLI 100 100 110 100\n");
    let lib = {
        let lib = lib.as_mut().unwrap();
        lib.add_filename_alias("ihjh.fcl");
        lib.clone()
    };
    assert_eq!(ed.import_library(lib), "Solid state");
    assert!(ed.unresolved_components().is_empty());
    let lib = ed.libs().library("Solid state").unwrap();
    assert_eq!(
        (lib.kind, lib.name.as_str()),
        (LibraryKind::Local, "Solid state")
    );
    let parts = expand_primitive(&ed.doc().primitives[0], ed.libs());
    assert_eq!(fcd_lines(&parts), ["LI 40 50 50 50"]);

    assert!(ed.fold_user_library_components());
    assert_eq!(
        drawn(&ed),
        ["MC 40 50 2 1 project.CS11", "MC 0 0 0 0 project.CS11"]
    );
}

#[test]
fn renaming_a_library_leaves_its_components_with_the_same_names() {
    let mut ed = open_with_user_library("MC 0 0 0 0 Mine.C01", BOX);
    assert!(ed.rename_library("Mine", " Other "));
    let lib = ed.libs().library("Mine").unwrap();
    assert_eq!(
        (lib.file_stem.as_str(), lib.name.as_str()),
        ("Mine", "Other")
    );
    assert_eq!(drawn(&ed), ["MC 0 0 0 0 Mine.C01"]);
    assert!(!ed.rename_library("Mine", "Other"), "same name");
    assert!(!ed.rename_library("Mine", ""));
    assert!(!ed.rename_library("project", "X"));
    assert!(!ed.rename_library("stdlib", "X"));
}

#[test]
fn removing_a_library_leaves_the_parts_of_its_instances() {
    let text =
        "MC 0 0 0 0 Mine.C01\nMC 0 5 0 0 project.C01\n[FIDOLIB project]\n[C01 Box]\nLI 0 0 1 1\n";
    let mut ed = open_with_user_library(text, BOX);
    assert!(ed.remove_user_library("Mine"));
    assert!(ed.libs().library("Mine").is_none());
    assert_eq!(drawn(&ed), ["LI 0 0 4 0", "MC 0 5 0 0 project.C01"]);
    ed.undo();
    assert_eq!(keys(&ed, "Mine"), ["C01"]);
    assert!(!ed.remove_user_library("project") && !ed.remove_user_library("pcb"));

    assert!(ed.clear_project_library());
    assert_eq!(drawn(&ed)[1], "LI -100 -95 -99 -94");
    assert!(keys(&ed, "project").is_empty());
    assert!(!ed.clear_project_library(), "empty already");
}

#[test]
fn a_project_component_moved_to_a_library_stays_where_it_is_used() {
    let text =
        "MC 0 0 0 0 project.C01\n[FIDOLIB project]\n[C01 A]\nLI 0 0 1 1\n[C02 B]\nLI 0 0 2 2\n";
    let mut ed = open_with_user_library(text, BOX);
    let items = ["C01", "C02"].map(|key| ("project".into(), key.into()));
    let moved = ed.move_components(&items, "Mine", "");
    assert_eq!(moved, ["C02", "C03"].map(|key| ("Mine".into(), key.into())));
    assert_eq!(drawn(&ed), ["MC 0 0 0 0 project.C01"]);
    assert_eq!(keys(&ed, "project"), ["C01"]);
}

#[test]
fn a_component_moved_between_libraries_takes_its_instances_along() {
    let mut ed = open_with_user_library(
        "MC 0 0 0 0 Mine.C01",
        &format!("{BOX}[C02 Pair]\nMC 100 100 0 0 Mine.C01\n"),
    );
    let other = ed.create_user_library("Other");
    let item = [("Mine".to_string(), "C01".to_string())];
    let moved = ed.move_components(&item, &other, "");
    assert_eq!(moved, [("Other".into(), "C01".into())]);
    assert_eq!(drawn(&ed), ["MC 0 0 0 0 Other.C01"]);
    assert_eq!(keys(&ed, "Mine"), ["C02"]);
    assert_eq!(definition(&ed, "Mine", "C02"), ["MC 100 100 0 0 Other.C01"]);

    ed.move_components(&[("Mine".into(), "C02".into())], "project", "");
    assert_eq!(keys(&ed, "project"), ["C02", "C01"], "with the one inside");
    assert_eq!(
        definition(&ed, "project", "C02"),
        ["MC 100 100 0 0 project.C01"]
    );
}

#[test]
fn user_libraries_are_not_saved_with_the_project() {
    let ed = open_with_user_library("MC 0 0 0 0 Mine.C01", BOX);
    assert!(!saved(&ed).contains("FIDOLIB"));
}

#[test]
fn components_that_contain_each_other_do_no_harm() {
    let mut ed = open_with_user_library(
        "MC 0 0 0 0 project.A\n[FIDOLIB project]\n[A A]\nMC 100 100 0 0 project.B\n\
         [B B]\nMC 100 100 0 0 project.A\nLI 100 100 101 100\n",
        "[U U]\nMC 100 100 0 0 Mine.U\n",
    );
    ed.drop_component("Mine.U", fidorust_core::Point::new(0, 0));
    ed.fold_user_library_components();
    ed.select_all();
    ed.split_selected_components();
    assert!(ed.delete_component("project", "A"));
    assert_eq!(keys(&ed, "project"), ["B", "U"]);
}
