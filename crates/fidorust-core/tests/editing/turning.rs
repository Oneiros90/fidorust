//! Rotating and mirroring the selection.

use fidorust_core::Editor;

use crate::support::{drawn, open};

/// Rotated or mirrored, a component must look like its parts treated the same way.
#[test]
fn a_component_turns_as_its_parts_do() {
    let lib = "[FIDOLIB project]\n[C01 All]\nLI 100 100 120 104 1\nPV 100 100 104 98 104 102 1\n\
               TY 106 104 4 2 180 1 1 * +\nTY 130 100 4 3 0 0 0 * mirrored\n\
               PA 110 110 12 20 4 0 1\nMC 120 120 1 0 project.C02\nMC 140 90 1 1 project.C02\n\
               [C02 Inner]\nLI 100 100 110 100\nTY 100 104 4 3 90 4 0 * U1\n";
    // R rotates and M mirrors.
    let turn = |ed: &mut Editor, turns: &str| {
        for turn in turns.chars() {
            match turn {
                'R' => ed.rotate_selected(),
                _ => ed.mirror_selected(),
            }
        }
    };
    for turns in ["R", "RR", "RRR", "M", "RM", "MR", "MRR", "MRRR", "RMRMM"] {
        let text = format!("MC 200 200 0 0 project.C01\n{lib}");
        let mut whole = open(&text);
        whole.select_all();
        turn(&mut whole, turns);
        for _ in 0..2 {
            whole.split_selected_components();
        }

        let mut parts = open(&text);
        parts.select_all();
        for _ in 0..2 {
            parts.split_selected_components();
        }
        turn(&mut parts, turns);
        assert_eq!(drawn(&whole), drawn(&parts), "{turns}");
    }
}

#[test]
fn pads_swap_their_sides_and_texts_change_angle() {
    let mut ed = open("PA 10 20 40 12 8 1 1");
    ed.select_all();
    ed.rotate_selected();
    assert_eq!(drawn(&ed), ["PA 10 20 12 40 8 1 1"]);
    ed.rotate_selected();
    assert_eq!(drawn(&ed), ["PA 10 20 40 12 8 1 1"]);

    let mut ed = open("TY 10 20 4 4 0 0 0 * A");
    ed.select_all();
    ed.rotate_selected();
    assert_eq!(drawn(&ed), ["TY 10 24 4 4 90 0 0 * A"]);
    ed.rotate_selected();
    assert_eq!(drawn(&ed), ["TY 14 24 4 4 180 0 0 * A"]);
}

#[test]
fn mirroring_a_text_is_its_mirrored_property() {
    let mut ed = open("TY 10 20 4 3 0 1 0 * AB");
    ed.select_all();
    ed.mirror_selected();
    assert_eq!(drawn(&ed), ["TY 16 20 4 3 0 5 0 * AB"]);
    ed.mirror_selected();
    assert_eq!(drawn(&ed), ["TY 10 20 4 3 0 1 0 * AB"]);
}

/// Four turns the same way, each around the same centre.
#[test]
fn what_is_mirrored_turns_like_the_rest() {
    for line in ["MC 100 100 1 1 080", "TY 100 100 4 4 90 4 0 * ABCD"] {
        let mut ed = open(line);
        ed.select_all();
        for _ in 0..4 {
            ed.rotate_selected();
        }
        assert_eq!(drawn(&ed), [line]);
        ed.rotate_selected();
        let turned = drawn(&ed);
        ed.mirror_selected();
        ed.rotate_selected();
        ed.mirror_selected();
        assert_eq!(drawn(&ed), [line], "from {turned:?} and back in the mirror");
    }
}

#[test]
fn the_selection_turns_around_its_centre() {
    let mut ed = open("LI 0 0 20 0\nLI 0 10 20 10\nSA 90 90");
    ed.set_selected(vec![0, 1]);
    ed.rotate_selected();
    assert_eq!(drawn(&ed), ["LI 5 15 5 -5", "LI 15 15 15 -5", "SA 90 90"]);
    ed.undo();
    ed.mirror_selected();
    assert_eq!(drawn(&ed)[0], "LI 0 0 20 0", "undo let go of the selection");
    ed.set_selected(vec![0, 1]);
    ed.mirror_selected();
    assert_eq!(drawn(&ed)[0], "LI 20 0 0 0");
}
