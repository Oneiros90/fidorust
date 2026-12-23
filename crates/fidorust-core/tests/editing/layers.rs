//! Layers of the project, and the objects on them.

use fidorust_core::{Editor, LayerId, Tool, MAX_LAYERS};

use crate::support::{assert_one_undo_step, definition, drag, drawn, open};

fn names(ed: &Editor) -> Vec<&str> {
    ed.doc().layers.iter().map(|l| l.name.as_str()).collect()
}

/// One line on each of four layers, called `a` to `d`.
fn four_layers() -> Editor {
    open(
        "LD 0 0 0 1 a\nLD 0 0 0 1 b\nLD 0 0 0 1 c\nLD 0 0 0 1 d\n\
         LI 0 0 9 0\nLI 0 1 9 1 1\nLI 0 2 9 2 2\nLI 0 3 9 3 3\nMC 0 9 0 0 080",
    )
}

#[test]
fn choosing_a_layer_moves_the_selection_to_it() {
    let mut ed = open("LI 0 0 9 0\nMC 0 0 0 0 080\nMC 0 0 0 0 080 1\nLI 0 1 9 1");
    ed.set_selected(vec![0, 1, 2]);
    ed.set_layer(2);
    assert_eq!(
        drawn(&ed),
        [
            "LI 0 0 9 0 2",
            "MC 0 0 0 0 080", // keeps the layers of its definition
            "MC 0 0 0 0 080 2",
            "LI 0 1 9 1"
        ]
    );
    assert_eq!(ed.layer(), LayerId(2));
    assert!(ed.selected().is_empty());
}

#[test]
fn a_new_layer_becomes_the_current_one() {
    let mut ed = open("");
    assert_eq!(ed.add_layer(), Some(LayerId(4)));
    assert_eq!(ed.layer(), LayerId(4));
    assert_eq!(names(&ed)[4], "Layer 5");
    while ed.add_layer().is_some() {}
    assert_eq!(ed.doc().layers.len(), MAX_LAYERS);
}

#[test]
fn deleting_a_layer_deletes_its_objects_or_moves_them() {
    let mut ed = four_layers();
    assert_eq!(ed.layer_object_count(1), 1);
    assert_eq!(ed.layer_object_count(0), 1, "the component is on no layer");
    assert!(ed.delete_layer(1, None));
    assert_eq!(names(&ed), ["a", "c", "d"]);
    assert_eq!(
        drawn(&ed),
        [
            "LI 0 0 9 0",
            "LI 0 2 9 2 1",
            "LI 0 3 9 3 2",
            "MC 0 9 0 0 080"
        ]
    );

    for (to, expected) in [(0, "LI 0 1 9 1"), (3, "LI 0 1 9 1 2")] {
        let mut ed = four_layers();
        assert!(ed.delete_layer(1, Some(to)));
        assert_eq!(drawn(&ed)[1], expected);
        assert_eq!(drawn(&ed)[3], "LI 0 3 9 3 2");
    }
}

#[test]
fn the_current_layer_survives_the_deletion_of_others() {
    let mut ed = four_layers();
    ed.set_layer(3);
    assert!(ed.delete_layer(0, None));
    assert_eq!(names(&ed)[ed.layer().index()], "d");
    assert!(ed.delete_layer(2, None));
    assert_eq!(names(&ed)[ed.layer().index()], "c", "the last one left");
    ed.set_tool(Tool::Line);
    drag(&mut ed, (0, 40), (20, 40));
    assert_eq!(drawn(&ed).last().unwrap(), "LI 0 40 20 40 1");
}

#[test]
fn some_deletions_are_refused() {
    let mut ed = four_layers();
    assert!(!ed.delete_layer(4, None), "no such layer");
    assert!(!ed.delete_layer(1, Some(1)), "onto itself");
    assert!(!ed.delete_layer(1, Some(4)), "to nowhere");
    assert!(!ed.can_undo());
    for _ in 0..3 {
        assert!(ed.delete_layer(0, None));
    }
    assert!(!ed.delete_layer(0, None), "the last one");
}

#[test]
fn objects_follow_the_reordered_layers() {
    let mut ed = four_layers();
    ed.set_layer(2);
    assert!(ed.reorder_layer(2, 0));
    assert_eq!(names(&ed), ["c", "a", "b", "d"]);
    assert_eq!(ed.layer(), LayerId(0));
    assert_eq!(
        drawn(&ed)[..4],
        ["LI 0 0 9 0 1", "LI 0 1 9 1 2", "LI 0 2 9 2", "LI 0 3 9 3 3"]
    );
    assert!(!ed.reorder_layer(1, 1) && !ed.reorder_layer(0, 4));
}

/// A component with a part on each of three layers, and one inside it on the last.
const PARTS: &str = "LD 0 0 0 1 a\nLD 0 0 0 1 b\nLD 0 0 0 1 c\nMC 0 0 0 0 project.C01\n\
                     [FIDOLIB project]\n[C01 Parts]\nLI 0 0 9 0\nLI 0 1 9 1 1\nLI 0 2 9 2 2\n\
                     MC 0 0 0 0 080 2\n";

fn parts(ed: &Editor) -> Vec<String> {
    definition(ed, "project", "C01")
}

#[test]
fn the_parts_of_components_follow_the_reordered_layers() {
    let mut ed = open(PARTS);
    let revision = ed.libs_rev();
    assert_one_undo_step(&mut ed, |ed| assert!(ed.reorder_layer(2, 0)));
    assert_eq!(
        parts(&ed),
        [
            "LI 0 0 9 0 1",
            "LI 0 1 9 1 2",
            "LI 0 2 9 2",
            "MC 0 0 0 0 080 0"
        ]
    );
    assert_ne!(ed.libs_rev(), revision, "they look different");
}

#[test]
fn components_keep_the_parts_on_a_deleted_layer() {
    for (move_to, expected) in [
        (
            None,
            [
                "LI 0 0 9 0",
                "LI 0 1 9 1",
                "LI 0 2 9 2 1",
                "MC 0 0 0 0 080 1",
            ],
        ),
        (
            Some(2),
            [
                "LI 0 0 9 0",
                "LI 0 1 9 1 1",
                "LI 0 2 9 2 1",
                "MC 0 0 0 0 080 1",
            ],
        ),
    ] {
        let mut ed = open(PARTS);
        assert_one_undo_step(&mut ed, |ed| assert!(ed.delete_layer(1, move_to)));
        assert_eq!(parts(&ed), expected, "{move_to:?}");
    }
}

#[test]
fn user_libraries_do_not_follow_the_layers_of_a_project() {
    let mut ed = crate::support::open_with_user_library("", "[C01 A]\nLI 0 0 9 0 2\n");
    assert!(ed.reorder_layer(2, 0));
    assert_eq!(definition(&ed, "Mine", "C01"), ["LI 0 0 9 0 2"]);
}

#[test]
fn undoing_a_new_layer_leaves_a_layer_to_draw_on() {
    let mut ed = open("");
    ed.add_layer().unwrap();
    ed.undo();
    assert_eq!(ed.layer(), LayerId(3));
    ed.set_tool(Tool::Line);
    drag(&mut ed, (0, 0), (20, 0));
    assert_eq!(drawn(&ed), ["LI 0 0 20 0 3"]);
}
