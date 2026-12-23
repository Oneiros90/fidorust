//! Labels tied to the component, pad or pin that they name.

use fidorust_core::fcd::serialize_clipboard;
use fidorust_core::labels::{label_of, label_ties, labelled_object, object_name};
use fidorust_core::properties::{PropField, PropFieldValue};
use fidorust_core::{DblClickAction, Editor, Point, Primitive, PropPatch, Tool};

use crate::support::{click, drag, drawn, open, press, release, saved};

/// A resistor (0) named by a text (2), a pad (1) by another (3), a pin (4) and a line (5).
const NAMED: &str = "MC 40 30 0 0 080\nLB 1\nPA 100 100 18 18 8 0 1\nLB 2\n\
                     TY 60 28 4 3 0 0 0 * R1\nLB 1\nTY 112 98 4 3 0 0 3 * Out\nLB 2\n\
                     PN 200 100\nLI 0 0 10 10\n";

/// `(object, label)` indices.
fn ties(prims: &[Primitive]) -> Vec<(usize, usize)> {
    let ties = label_ties(prims).into_iter();
    ties.map(|t| (t.object, t.label)).collect()
}

fn name_of(ed: &Editor, object: usize) -> Option<&str> {
    object_name(&ed.doc().primitives, object)
}

fn rename(ed: &mut Editor, object: usize, text: &str) {
    ed.set_selected(vec![object]);
    ed.begin_label_edit().unwrap();
    ed.commit_text_edit(text.into());
}

/// The name shown in the properties of the selected objects.
fn shown_name(ed: &mut Editor, selected: &[usize]) -> Option<PropFieldValue> {
    ed.set_selected(selected.to_vec());
    let mut form = ed.selection_props_form().into_iter();
    let field = form.find(|f| f.id == PropField::Name)?;
    assert!(field.read_only);
    Some(field.value)
}

fn string(s: &str) -> Option<PropFieldValue> {
    Some(PropFieldValue::String { value: s.into() })
}

#[test]
fn enter_creates_a_label_on_the_right_on_the_current_layer() {
    let mut ed = open("PA 100 100 18 18 8 0 1");
    ed.set_layer(3);
    assert!(!ed.can_rename());
    assert_eq!(ed.begin_label_edit(), None);
    ed.set_selected(vec![0]);
    assert!(ed.can_rename());
    let session = ed.begin_label_edit().unwrap();
    assert_eq!((session.index, session.text.as_str()), (1, ""));
    assert_eq!(ed.editing_text(), Some(1));
    ed.commit_text_edit("J1".into());

    assert_eq!(drawn(&ed)[1], "TY 112 98 4 3 0 0 3 * J1");
    assert_eq!(ed.selected(), [1]);
    assert_eq!(ties(&ed.doc().primitives), [(0, 1)]);
    let tied = "PA 100 100 18 18 8 0 1\r\nLB 1\r\nTY 112 98 4 3 0 0 3 * J1\r\nLB 1\r\n";
    assert!(saved(&ed).contains(tied));

    ed.undo();
    assert_eq!(drawn(&ed).len(), 1);
    assert!(!ed.can_undo(), "one step");
    ed.redo();
    assert_eq!(name_of(&ed, 0), Some("J1"));
}

#[test]
fn enter_again_edits_the_same_label() {
    let mut ed = open(NAMED);
    ed.set_selected(vec![0]);
    let session = ed.begin_label_edit().unwrap();
    assert_eq!((session.index, session.text.as_str()), (2, "R1"));
    ed.commit_text_edit("R2".into());
    assert_eq!(drawn(&ed).len(), 6);
    assert_eq!(name_of(&ed, 0), Some("R2"));
}

#[test]
fn a_new_label_without_text_leaves_no_trace() {
    let mut ed = open("PN 50 60");
    ed.set_tool(Tool::Pin);
    click(&mut ed, 90, 90);
    ed.set_tool(Tool::Select);
    ed.undo();
    let ends: [fn(&mut Editor); 2] = [
        |ed| ed.commit_text_edit("  ".into()),
        |ed| ed.cancel_text_edit(),
    ];
    for end in ends {
        ed.set_selected(vec![0]);
        ed.begin_label_edit().unwrap();
        end(&mut ed);
        assert_eq!(drawn(&ed), ["PN 50 60"]);
        assert_eq!(ed.doc().primitives[0].label_id(), None);
        assert_eq!(ed.selected(), [0]);
        assert_eq!(ed.editing_text(), None);
        assert!(!ed.can_undo());
        assert!(ed.can_redo(), "the redo history is still there");
    }
}

#[test]
fn emptying_a_label_removes_it_but_not_other_texts() {
    let mut ed = open(NAMED);
    rename(&mut ed, 0, "");
    assert_eq!(drawn(&ed).len(), 5);
    assert_eq!([0, 1].map(|i| name_of(&ed, i)), [None, Some("Out")]);
    ed.undo();
    assert_eq!(name_of(&ed, 0), Some("R1"));

    let mut ed = open("TY 0 0 4 3 0 0 0 * a");
    rename(&mut ed, 0, "");
    assert_eq!(drawn(&ed).len(), 1);
}

#[test]
fn only_one_component_pad_pin_or_text_can_be_renamed() {
    let mut ed = open(NAMED);
    for (selected, expected) in [
        (vec![0], true),
        (vec![1], true),
        (vec![2], true),
        (vec![4], true),
        (vec![5], false),
        (vec![0, 1], false),
    ] {
        ed.set_selected(selected);
        assert_eq!(ed.can_rename(), expected);
    }
    ed.set_selected(vec![1]);
    press(&mut ed, 100, 107);
    assert!(!ed.can_rename(), "during a drag");
    release(&mut ed, 100, 107);
    assert!(ed.can_rename());
}

#[test]
fn enter_on_a_text_edits_it_as_a_double_click_does() {
    let mut ed = open("PN 0 0\nTY 20 20 4 3 0 0 0 * free");
    let DblClickAction::TextEdit(double_click) = ed.handle_dblclick(Point::new(21, 22)) else {
        panic!("not a text");
    };
    ed.cancel_text_edit();
    ed.set_selected(vec![1]);
    assert_eq!(ed.begin_label_edit(), Some(double_click));
    ed.commit_text_edit("changed".into());
    assert_eq!(drawn(&ed), ["PN 0 0", "TY 20 20 4 3 0 0 0 * changed"]);
    assert!(ties(&ed.doc().primitives).is_empty());
}

#[test]
fn properties_show_the_name_read_only() {
    let mut ed = open(NAMED);
    assert_eq!(shown_name(&mut ed, &[0]), string("R1"));
    assert_eq!(shown_name(&mut ed, &[4]), string(""));
    assert_eq!(shown_name(&mut ed, &[0, 1]), Some(PropFieldValue::Unset));
    assert_eq!(shown_name(&mut ed, &[2]), None, "a label is a text");
    assert_eq!(shown_name(&mut ed, &[0, 5]), None);

    // The label is edited as any other text, layer included.
    ed.set_selected(vec![2]);
    let patch = PropPatch {
        text: Some("R9".into()),
        layer: Some(2),
        ..Default::default()
    };
    assert!(ed.apply_selection_props_patch(&patch));
    assert_eq!(drawn(&ed)[2], "TY 60 28 4 3 0 0 2 * R9");
    assert_eq!(shown_name(&mut ed, &[0]), string("R9"));
}

#[test]
fn deleting_either_end_ends_the_tie() {
    let mut ed = open(NAMED);
    ed.set_selected(vec![0]);
    ed.delete_selected();
    let label = &ed.doc().primitives[1];
    assert_eq!(
        (drawn(&ed)[1].as_str(), label.label_id()),
        ("TY 60 28 4 3 0 0 0 * R1", None)
    );
    assert_eq!(ties(&ed.doc().primitives), [(0, 2)]);
    ed.undo();
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3)]);

    ed.set_selected(vec![3]);
    ed.delete_selected();
    assert_eq!(ed.doc().primitives[1].label_id(), None);
    assert_eq!(shown_name(&mut ed, &[1]), string(""));
}

#[test]
fn moving_one_end_leaves_the_other_where_it_is() {
    let mut ed = open(NAMED);
    drag(&mut ed, (100, 107), (130, 137));
    assert_eq!(drawn(&ed)[1], "PA 130 130 18 18 8 0 1");
    assert_eq!(drawn(&ed)[3], "TY 112 98 4 3 0 0 3 * Out");
    assert_eq!(labelled_object(&ed.doc().primitives, 3), Some(1));
}

#[test]
fn pasted_copies_are_tied_among_themselves() {
    let mut ed = open(NAMED);
    let copy = |ed: &mut Editor, selected: &[usize]| {
        ed.set_selected(selected.to_vec());
        serialize_clipboard(&ed.selected_primitives().cloned().collect::<Vec<_>>())
    };
    let both = copy(&mut ed, &[0, 2]);
    ed.paste_primitives(&both).unwrap();
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3), (6, 7)]);
    let one = copy(&mut ed, &[0]);
    assert!(!one.contains("LB"));
    ed.paste_primitives(&one).unwrap();
    assert_eq!(label_of(&ed.doc().primitives, 8), None);
}

#[test]
fn duplicated_and_stamped_copies_are_tied_among_themselves() {
    for (selected, tied) in [(vec![1, 3], true), (vec![1], false), (vec![3], false)] {
        let mut ed = open(NAMED);
        ed.set_selected(selected);
        ed.duplicate_selection();
        press(&mut ed, 300, 300);
        let mut expected = vec![(0, 2), (1, 3)];
        expected.extend(tied.then_some((6, 7)));
        assert_eq!(ties(&ed.doc().primitives), expected);
    }

    let mut ed = open(NAMED);
    ed.set_selected(vec![1, 3]);
    press(&mut ed, 100, 107);
    assert!(ed.stamp_drag_copy());
    release(&mut ed, 100, 107);
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3), (6, 7)]);
}

/// `chip` has a named pad; `pair` holds two chips, the first of them named.
const CHIPS: &str = "[FIDOLIB project]\n[chip Chip]\nPA 100 100 10 10 4 0 1\nLB 1\n\
                     TY 110 100 4 3 0 0 0 * 1\nLB 1\n[pair Pair]\nTY 90 90 4 3 0 0 0 * U1\nLB 1\n\
                     MC 100 100 0 0 project.chip\nLB 1\nMC 100 200 0 0 project.chip\n";
const NAMED_PAIR: &str = "MC 200 200 0 0 project.pair\nLB 1\nTY 0 0 4 3 0 0 0 * A\nLB 1\n\
                          PN 5 5\nLB 2\nTY 9 9 4 3 0 0 0 * P\nLB 2\n";

#[test]
fn splitting_an_instance_keeps_the_ties_inside_it() {
    let mut ed = open(&format!("{NAMED_PAIR}{CHIPS}"));
    ed.set_selected(vec![0, 2]);
    ed.split_selected_components();
    let prims = &ed.doc().primitives;
    // U1, pad, 1, pad, 1, then the rest of the sheet.
    assert_eq!(prims.len(), 8);
    assert_eq!(ties(prims), [(1, 2), (3, 4), (6, 7)]);
    assert_eq!(object_name(prims, 6), Some("P"));
    assert_eq!([0, 5].map(|i| prims[i].label_id()), [None, None]);
    assert_eq!(ed.selected(), [0, 1, 2, 3, 4, 6]);
}

#[test]
fn deleting_a_component_keeps_the_ties_of_its_parts_everywhere() {
    let mut ed = open(&format!("{NAMED_PAIR}{CHIPS}"));
    assert!(ed.delete_component("project", "chip"));
    let pair = ed.libs().project().unwrap().find("pair").unwrap();
    assert_eq!(ties(&pair.primitives), [(1, 2), (3, 4)]);
    assert_eq!(ties(&ed.doc().primitives), [(0, 1), (2, 3)]);
}

#[test]
fn a_new_component_takes_only_the_ties_inside_the_selection() {
    let mut ed = open(NAMED);
    ed.set_selected(vec![0, 1, 3]);
    let (_, key) = ed.create_component_from_selection("project", "X").unwrap();
    let def = ed.libs().project().unwrap().find(&key).unwrap();
    assert_eq!(ties(&def.primitives), [(1, 2)]);
    assert!(ed.doc().primitives.iter().all(|p| p.label_id().is_none()));
}

#[test]
fn lines_show_for_selected_labels_or_for_all() {
    let mut ed = open(NAMED);
    ed.set_selected(vec![1]);
    assert!(
        ed.pane_label_lines(0).is_empty(),
        "the object, not the label"
    );
    ed.set_selected(vec![3]);
    let lines = ed.pane_label_lines(0);
    assert_eq!(lines.len(), 1);
    assert_eq!(
        (lines[0].object, lines[0].label),
        ((100.0, 100.0), (112.0, 100.0))
    );

    ed.set_selected(Vec::new());
    assert!(ed.pane_label_lines(0).is_empty());
    assert!(ed.set_show_label_lines(true));
    assert!(!ed.set_show_label_lines(true), "no change");
    assert_eq!(ed.pane_label_lines(0).len(), 2);
    ed.set_layer_show(3, false);
    assert_eq!(ed.pane_label_lines(0).len(), 1);
}

/// `outer` names an instance of `inner`, which names its own pad.
const NESTED: &str = "[FIDOLIB x]\n[inner In]\nPA 110 100 6 6 2 0 1\nLB 1\n\
                      TY 130 98 4 3 0 0 3 * 1\nLB 1\n[outer Out]\nMC 100 120 1 0 project.inner\n\
                      LB 1\nTY 140 98 4 3 0 0 3 * U\nLB 1\n";

#[test]
fn all_lines_include_those_inside_components() {
    for placed in ["0 0", "1 0", "3 1"] {
        let mut ed = open(&format!("MC 300 200 {placed} project.outer\n{NESTED}"));
        ed.set_selected(vec![0]);
        assert!(ed.pane_label_lines(0).is_empty(), "only with Alt");
        ed.set_show_label_lines(true);
        let lines = ed.pane_label_lines(0);
        assert_eq!(lines.len(), 2, "{placed}: {lines:?}");
        if placed == "0 0" {
            // The nested instance is all of `inner`: its pad and its label.
            assert_eq!(lines[0].label.0, 340.0);
        }
        // Splitting leaves the pad and its label where they were drawn, still tied.
        ed.split_selected_components();
        assert_eq!(ed.pane_label_lines(0), lines[1..], "{placed}");
    }
}

#[test]
fn an_instance_on_one_layer_hides_its_lines_with_it() {
    let mut ed = open(&format!("MC 300 200 0 0 project.outer 2\n{NESTED}"));
    ed.set_show_label_lines(true);
    ed.set_layer_show(3, false);
    assert_eq!(ed.pane_label_lines(0).len(), 2);
    ed.set_layer_show(2, false);
    assert!(ed.pane_label_lines(0).is_empty());
}

#[test]
fn a_pin_can_be_named() {
    let mut ed = open("PN 50 60 2");
    ed.set_selected(vec![0]);
    let fields = ed.selection_props_form();
    let ids: Vec<_> = fields.iter().map(|f| f.id).collect();
    assert_eq!(ids, [PropField::Name, PropField::Layer]);
    rename(&mut ed, 0, "TP 1");
    let again = {
        let mut again = open("");
        again.load_text(&saved(&ed)).unwrap();
        again
    };
    assert_eq!(name_of(&again, 0), Some("TP 1"));
    assert_eq!(again.doc().primitives, ed.doc().primitives);
}
