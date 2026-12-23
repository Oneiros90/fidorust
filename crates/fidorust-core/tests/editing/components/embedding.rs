//! Components of the user libraries: a drawing uses copies of its own, so that it can be opened
//! where those libraries are not.

use fidorust_core::{Editor, Point};

use crate::support::{definition, drawn, fcd_lines, keys, open_with_user_library, saved};

const BOX: &str = "[C01 Box]\nLI 100 100 104 100\n";
/// `PAR` holds a `DOT` and a resistor.
const NESTED: &str = "[DOT Dot]\nLI 100 100 102 100\n[PAR Parent]\nMC 100 100 0 0 Mine.DOT\n\
                      MC 120 100 0 0 080\n";

#[test]
fn a_placed_component_is_copied_with_the_ones_inside_it() {
    let mut ed = open_with_user_library("", NESTED);
    ed.drop_component("Mine.PAR", Point::new(10, 10));
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.PAR"]);
    let inside = |stem| {
        [
            format!("MC 100 100 0 0 {stem}.DOT"),
            "MC 120 100 0 0 080".into(),
        ]
    };
    assert_eq!(definition(&ed, "project", "PAR"), inside("project"));
    assert_eq!(definition(&ed, "project", "DOT"), ["LI 100 100 102 100"]);
    assert_eq!(definition(&ed, "Mine", "PAR"), inside("Mine"), "as it was");
    ed.undo();
    assert!(drawn(&ed).is_empty() && keys(&ed, "project").is_empty());
}

#[test]
fn a_standard_component_is_not_copied() {
    let mut ed = open_with_user_library("", BOX);
    ed.drop_component("080", Point::new(50, 50));
    ed.drop_component("pcb.R11", Point::new(50, 50));
    assert!(keys(&ed, "project").is_empty());
}

#[test]
fn a_pasted_component_is_copied() {
    let mut ed = open_with_user_library("", BOX);
    ed.paste_primitives("[FIDOCAD]\nMC 10 10 0 0 Mine.C01\n")
        .unwrap();
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.C01"]);
    assert_eq!(keys(&ed, "project"), ["C01"]);
}

#[test]
fn a_changed_component_does_not_change_the_placed_copies() {
    let mut ed = open_with_user_library("", BOX);
    ed.drop_component("Mine.C01", Point::new(10, 10));
    assert!(ed.enter_component_edit("Mine", "C01"));
    ed.select_all();
    ed.rotate_selected();
    assert!(ed.save_component_edit());
    assert_eq!(definition(&ed, "project", "C01"), ["LI 100 100 104 100"]);
    ed.drop_component("Mine.C01", Point::new(40, 40));
    assert_eq!(
        drawn(&ed),
        ["MC 10 10 0 0 project.C01", "MC 40 40 0 0 project.C02"]
    );
}

fn uses_user_components(ed: &Editor) -> bool {
    drawn(ed).iter().any(|line| line.contains(" Mine."))
}

#[test]
fn files_that_name_user_components_are_opened_as_they_are_until_folded() {
    let mut ed = open_with_user_library("MC 10 10 0 0 Mine.PAR", NESTED);
    assert!(uses_user_components(&ed));
    assert!(!saved(&ed).contains("[FIDOLIB"));
    assert!(ed.unresolved_components().is_empty());

    assert!(ed.fold_user_library_components());
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.PAR"]);
    assert_eq!(keys(&ed, "project"), ["PAR", "DOT"]);
    assert!(!ed.fold_user_library_components(), "nothing left to copy");

    let mut again = open_with_user_library("", NESTED);
    again.load_text(&saved(&ed)).unwrap();
    assert_eq!(drawn(&again), ["MC 10 10 0 0 project.PAR"]);
    assert_eq!(keys(&again, "project"), ["PAR", "DOT"]);
}

#[test]
fn folding_while_a_component_is_edited_is_about_the_project() {
    let mut ed = open_with_user_library(
        "MC 10 10 0 0 Mine.C01\n[FIDOLIB project]\n[X X]\nLI 0 0 1 1\n",
        BOX,
    );
    assert!(ed.enter_component_edit("project", "X"));
    assert!(ed.fold_user_library_components());
    assert_eq!(
        fcd_lines(&ed.persistent_doc().primitives),
        ["MC 10 10 0 0 project.C01"]
    );
    assert_eq!(keys(&ed, "project"), ["X", "C01"]);
    assert!(ed.cancel_component_edit());
    assert_eq!(
        drawn(&ed),
        ["MC 10 10 0 0 Mine.C01"],
        "nor is the copy there"
    );
    assert_eq!(keys(&ed, "project"), ["X"]);
}

#[test]
fn a_component_edited_from_an_instance_is_copied_first() {
    let mut ed = open_with_user_library("MC 10 10 0 0 Mine.C01", BOX);
    ed.set_selected(vec![0]);
    assert!(ed.can_edit_component());
    assert!(ed.edit_selected_component());
    assert_eq!(ed.editing_component(), Some(("project", "C01")));
    assert!(ed.cancel_component_edit());
    assert_eq!(drawn(&ed), ["MC 10 10 0 0 project.C01"]);
}

/// Other projects have the library, but not the copies in this one.
#[test]
fn inside_a_user_component_the_others_are_not_copied() {
    let mut ed = open_with_user_library("", &format!("{NESTED}{BOX}"));
    assert!(ed.enter_component_edit("Mine", "C01"));
    ed.drop_component("Mine.DOT", Point::new(110, 100));
    ed.paste_primitives("[FIDOCAD]\nMC 120 100 0 0 Mine.PAR\n")
        .unwrap();
    // The one just pasted is selected.
    let made = ed.create_component_from_selection("Mine", "New").unwrap();
    assert!(ed.save_component_edit());
    let inside = definition(&ed, "Mine", "C01");
    assert_eq!(inside[1], "MC 110 100 0 0 Mine.DOT");
    assert!(
        inside[2].contains(&format!(" Mine.{} ", made.1)),
        "{inside:?}"
    );
    assert_eq!(
        definition(&ed, "Mine", &made.1),
        ["MC 100 102 0 0 Mine.PAR"]
    );
    assert!(keys(&ed, "project").is_empty());

    ed.drop_component("Mine.C01", Point::new(10, 10));
    assert!(!saved(&ed).contains("Mine."), "the drawing has it all");
    assert!(ed.unresolved_components().is_empty());
}

#[test]
fn a_user_component_moved_to_the_project_during_its_edit_brings_what_it_has_inside() {
    let mut ed = open_with_user_library("", &format!("{NESTED}{BOX}"));
    assert!(ed.enter_component_edit("Mine", "C01"));
    ed.drop_component("Mine.DOT", Point::new(110, 100));
    ed.move_components(&[("Mine".into(), "C01".into())], "project", "");
    assert!(ed.save_component_edit());
    assert_eq!(
        definition(&ed, "project", "C01")[1],
        "MC 110 100 0 0 project.DOT"
    );
    assert_eq!(keys(&ed, "project"), ["C01", "DOT"]);
}
