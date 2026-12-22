//! Labels tied to component instances, pads and pins (`LB` lines).

use fidorust_core::fcd::{
    builtin_libraries, parse_document, parse_document_with_project_library, parse_library,
    serialize_clipboard, serialize_document, serialize_library,
};
use fidorust_core::labels::{label_of, label_ties, labelled_object, object_name};
use fidorust_core::properties::{PropField, PropFieldValue};
use fidorust_core::{Editor, LayerId, Point, Primitive, PropPatch, Tool};

const NAMED: &str = "[FIDOCAD]\r\nMC 40 30 0 0 080\r\nLB 1\r\nPA 100 100 18 18 8 0 1\r\nLB 2\r\nTY 60 28 4 3 0 0 0 * R1\r\nLB 1\r\nTY 112 98 4 3 0 0 3 * Uscita à\r\nLB 2\r\nPN 200 100\r\nLI 0 0 10 10\r\n";

fn editor(text: &str) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(text).unwrap();
    ed
}

/// `(object, label)` indices.
fn ties(prims: &[Primitive]) -> Vec<(usize, usize)> {
    let ties = label_ties(prims).into_iter();
    ties.map(|t| (t.object, t.label)).collect()
}

fn name(ed: &mut Editor, object: usize, text: &str) {
    ed.set_selected(vec![object]);
    ed.begin_label_edit().unwrap();
    ed.commit_text_edit(text.into());
}

fn name_value(ed: &mut Editor, selected: &[usize]) -> Option<PropFieldValue> {
    ed.set_selected(selected.to_vec());
    let field = ed
        .selection_props_form()
        .into_iter()
        .find(|f| f.id == PropField::Name)?;
    assert!(field.read_only);
    Some(field.value)
}

fn string(s: &str) -> Option<PropFieldValue> {
    Some(PropFieldValue::String { value: s.into() })
}

#[test]
fn ties_round_trip_on_their_own_lines() {
    let doc = parse_document(NAMED).unwrap();
    assert_eq!(doc.warnings, 0);
    assert_eq!(ties(&doc.primitives), [(0, 2), (1, 3)]);
    assert_eq!(object_name(&doc.primitives, 1), Some("Uscita à"));
    let out = serialize_document(&doc, None);
    assert!(out.ends_with(&NAMED[11..]), "{out}");
    assert_eq!(serialize_clipboard(&doc.primitives), NAMED);
}

#[test]
fn a_program_that_skips_lb_reads_the_same_drawing() {
    let classic: String = NAMED
        .split_inclusive("\r\n")
        .filter(|l| !l.starts_with("LB"))
        .collect();
    let mut tied = parse_document(NAMED).unwrap();
    for p in &mut tied.primitives {
        p.set_label_id(None);
    }
    let plain = parse_document(&classic).unwrap();
    assert_eq!(tied.primitives, plain.primitives);
    assert!(!serialize_document(&plain, None).contains("LB"));
}

#[test]
fn unpaired_repeated_and_misplaced_ids_are_dropped() {
    // Stray, on a line, unpaired, a second label and a second object, unreadable, other sheet.
    let text = "[FIDOCAD]\nLB 7\nLI 0 0 9 9\nLB 7\nPN 1 1\nLB 5\nPN 2 2\nLB 7\nTY 0 0 4 3 0 0 0 * a\nLB 7\nTY 0 9 4 3 0 0 0 * b\nLB 7\nPN 3 3\nLB 7\nPN 4 4\nLB x\n[FIDOSHEET Two]\nTY 0 0 4 3 0 0 0 * c\nLB 5\n";
    let doc = parse_document(text).unwrap();
    let ids = |i: usize| -> Vec<_> {
        let prims = doc.sheets[i].primitives.iter();
        prims.map(|p| p.label_id()).collect()
    };
    assert_eq!(ids(0), [None, None, Some(1), Some(1), None, None, None]);
    assert_eq!(ids(1), [None]);
}

#[test]
fn library_definitions_keep_ties() {
    let text = "[FIDOLIB x]\r\n[A One]\r\nPA 100 100 5 5 2 0\r\nLB 1\r\nTY 110 100 4 3 0 0 0 * 1\r\nLB 1\r\n[B Two]\r\nTY 110 100 4 3 0 0 0 * U\r\nLB 1\r\nMC 100 100 0 0 080\r\nLB 1\r\n";
    let lib = parse_library(text).unwrap();
    assert_eq!(ties(&lib.components[0].primitives), [(0, 1)]);
    assert_eq!(ties(&lib.components[1].primitives), [(1, 0)]);
    assert_eq!(serialize_library(&lib), text);
    let (_, project) =
        parse_document_with_project_library(&format!("[FIDOCAD]\r\n{text}")).unwrap();
    assert_eq!(project.unwrap().components, lib.components);
}

#[test]
fn enter_creates_a_label_on_the_right_on_the_current_layer() {
    let mut ed = editor("[FIDOCAD]\r\nPA 100 100 18 18 8 0 1\r\n");
    ed.set_layer(3);
    assert!(!ed.can_rename());
    assert!(ed.begin_label_edit().is_none());
    ed.set_selected(vec![0]);
    assert!(ed.can_rename());
    let session = ed.begin_label_edit().unwrap();
    assert_eq!((session.index, session.text.as_str()), (1, ""));
    assert_eq!(ed.editing_text(), Some(1));
    ed.commit_text_edit("J1".into());

    let Primitive::Text(label) = &ed.doc().primitives[1] else {
        panic!("not a text");
    };
    assert_eq!((label.text.as_str(), label.layer), ("J1", LayerId(3)));
    assert_eq!(label.pos, Point::new(112, 98));
    assert_eq!(ed.selected(), [1]);
    assert_eq!(ties(&ed.doc().primitives), [(0, 1)]);
    let out = serialize_document(ed.doc(), None);
    assert!(
        out.contains("PA 100 100 18 18 8 0 1\r\nLB 1\r\nTY 112 98 4 3 0 0 3 * J1\r\nLB 1\r\n"),
        "{out}"
    );

    // One undo step.
    ed.undo();
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(!ed.can_undo());
    ed.redo();
    assert_eq!(object_name(&ed.doc().primitives, 0), Some("J1"));

    // Again: the same label, not a second one.
    ed.set_selected(vec![0]);
    let session = ed.begin_label_edit().unwrap();
    assert_eq!((session.index, session.text.as_str()), (1, "J1"));
    ed.commit_text_edit("J2".into());
    assert_eq!(ed.doc().primitives.len(), 2);
    assert_eq!(object_name(&ed.doc().primitives, 0), Some("J2"));
}

#[test]
fn a_new_label_without_text_leaves_no_trace() {
    let mut ed = editor("[FIDOCAD]\r\nPN 50 60\r\n");
    ed.set_tool(Tool::Pin);
    ed.pointer_down(Point::new(90, 90), (0.0, 0.0), false, false);
    ed.pointer_up(Point::new(90, 90));
    ed.set_tool(Tool::Select);
    ed.undo();
    let before = ed.doc().clone();
    for end in [
        (|ed: &mut Editor| ed.commit_text_edit("  ".into())) as fn(&mut Editor),
        |ed| ed.cancel_text_edit(),
    ] {
        ed.set_selected(vec![0]);
        ed.begin_label_edit().unwrap();
        end(&mut ed);
        assert_eq!(*ed.doc(), before);
        assert_eq!(ed.selected(), [0]);
        assert_eq!(ed.editing_text(), None);
        assert!(!ed.can_undo());
        assert!(ed.can_redo(), "the redo history is still there");
    }
}

#[test]
fn emptying_a_label_removes_it_but_not_other_texts() {
    let mut ed = editor(NAMED);
    ed.set_selected(vec![0]);
    ed.begin_label_edit().unwrap();
    ed.commit_text_edit(String::new());
    assert_eq!(ed.doc().primitives.len(), 5);
    assert_eq!(object_name(&ed.doc().primitives, 0), None);
    assert_eq!(object_name(&ed.doc().primitives, 1), Some("Uscita à"));
    ed.undo();
    assert_eq!(object_name(&ed.doc().primitives, 0), Some("R1"));

    let mut ed = editor("[FIDOCAD]\r\nTY 0 0 4 3 0 0 0 * a\r\n");
    ed.set_selected(vec![0]);
    ed.begin_text_edit_selected().unwrap();
    ed.commit_text_edit(String::new());
    assert_eq!(ed.doc().primitives.len(), 1);
}

#[test]
fn only_one_component_pad_pin_or_text_can_be_renamed() {
    let mut ed = editor(NAMED);
    for (sel, expected) in [
        (vec![0], true),
        (vec![1], true),
        (vec![4], true),
        (vec![2], true),
        (vec![5], false),
        (vec![0, 1], false),
    ] {
        ed.set_selected(sel);
        assert_eq!(ed.can_rename(), expected);
    }
    ed.set_selected(vec![1]);
    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    assert!(!ed.can_rename(), "mid-drag");
    ed.pointer_up(Point::new(100, 107));
    assert!(ed.can_rename());
}

#[test]
fn enter_on_a_text_edits_it_as_a_double_click_does() {
    let mut ed = editor("[FIDOCAD]\r\nPN 0 0\r\nTY 20 20 4 3 0 0 0 * free\r\n");
    let double_click = ed.begin_text_edit_at(Point::new(21, 22)).unwrap();
    ed.cancel_text_edit();
    ed.set_selected(vec![1]);
    assert_eq!(ed.begin_label_edit(), Some(double_click));
    ed.commit_text_edit("changed".into());
    let prims = &ed.doc().primitives;
    assert_eq!(prims.len(), 2);
    assert!(matches!(&prims[1], Primitive::Text(t) if t.text == "changed"));
    assert!(ties(prims).is_empty());
}

#[test]
fn properties_show_the_name_read_only() {
    let mut ed = editor(NAMED);
    assert_eq!(name_value(&mut ed, &[0]), string("R1"));
    assert_eq!(name_value(&mut ed, &[4]), string(""));
    assert_eq!(name_value(&mut ed, &[0, 1]), Some(PropFieldValue::Unset));
    assert_eq!(name_value(&mut ed, &[2]), None, "a label is a text");
    assert_eq!(name_value(&mut ed, &[0, 5]), None);

    // The label is edited as any other text, layer included.
    ed.set_selected(vec![2]);
    let patch = PropPatch {
        text: Some("R9".into()),
        layer: Some(2),
        ..Default::default()
    };
    assert!(ed.apply_selection_props_patch(&patch).unwrap());
    assert_eq!(ed.doc().primitives[2].layer(), LayerId(2));
    assert_eq!(name_value(&mut ed, &[0]), string("R9"));
}

#[test]
fn deleting_either_end_ends_the_tie() {
    let mut ed = editor(NAMED);
    ed.set_selected(vec![0]);
    ed.delete_selected();
    let prims = &ed.doc().primitives;
    assert!(matches!(&prims[1], Primitive::Text(t) if t.text == "R1"));
    assert_eq!(prims[1].label_id(), None);
    assert_eq!(ties(prims), [(0, 2)]);
    ed.undo();
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3)]);

    ed.set_selected(vec![3]);
    ed.delete_selected();
    assert_eq!(ed.doc().primitives[1].label_id(), None);
    assert_eq!(name_value(&mut ed, &[1]), string(""));
}

#[test]
fn moving_one_end_leaves_the_other_where_it_is() {
    let mut ed = editor(NAMED);
    let label = ed.doc().primitives[3].clone();
    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    let s = ed.world_to_screen(130.0, 137.0);
    ed.pointer_move(Point::new(130, 137), s);
    ed.pointer_up(Point::new(130, 137));
    assert_eq!(
        ed.doc().primitives[1].control_points(),
        [Point::new(130, 130)]
    );
    assert_eq!(ed.doc().primitives[3], label);
    assert_eq!(labelled_object(&ed.doc().primitives, 3), Some(1));
}

#[test]
fn copies_are_tied_among_themselves() {
    let mut ed = editor(NAMED);
    let copy = |ed: &Editor, sel: &[usize]| {
        let prims: Vec<_> = sel
            .iter()
            .map(|&i| ed.doc().primitives[i].clone())
            .collect();
        serialize_clipboard(&prims)
    };
    let both = copy(&ed, &[0, 2]);
    ed.paste_primitives(&both).unwrap();
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3), (6, 7)]);
    let one = copy(&ed, &[0]);
    assert!(!one.contains("LB"));
    ed.paste_primitives(&one).unwrap();
    assert_eq!(label_of(&ed.doc().primitives, 8), None);

    // Ctrl+D, with the label and without.
    for (sel, tied) in [(vec![1, 3], true), (vec![1], false), (vec![3], false)] {
        let mut ed = editor(NAMED);
        ed.set_selected(sel);
        ed.duplicate_selection();
        ed.pointer_down(Point::new(300, 300), (0.0, 0.0), false, false);
        let mut expected = vec![(0, 2), (1, 3)];
        expected.extend(tied.then_some((6, 7)));
        assert_eq!(ties(&ed.doc().primitives), expected);
    }

    // Stamp while dragging.
    let mut ed = editor(NAMED);
    ed.set_selected(vec![1, 3]);
    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    assert!(ed.stamp_drag_copy());
    ed.pointer_up(Point::new(100, 107));
    assert_eq!(ties(&ed.doc().primitives), [(0, 2), (1, 3), (6, 7)]);
}

/// `chip` has a named pad; `pair` holds two chips, the first of them named.
const CHIP: &str = "[FIDOLIB project]\r\n[chip Chip]\r\nPA 100 100 10 10 4 0 1\r\nLB 1\r\nTY 110 100 4 3 0 0 0 * 1\r\nLB 1\r\n[pair Pair]\r\nTY 90 90 4 3 0 0 0 * U1\r\nLB 1\r\nMC 100 100 0 0 project.chip\r\nLB 1\r\nMC 100 200 0 0 project.chip\r\n";

#[test]
fn splitting_an_instance_keeps_the_ties_inside_it() {
    let sheet = "MC 200 200 0 0 project.pair\r\nLB 1\r\nTY 0 0 4 3 0 0 0 * A\r\nLB 1\r\nPN 5 5\r\nLB 2\r\nTY 9 9 4 3 0 0 0 * P\r\nLB 2\r\n";
    let mut ed = editor(&format!("[FIDOCAD]\r\n{sheet}{CHIP}"));
    ed.set_selected(vec![0, 2]);
    ed.split_selected_components();
    let prims = &ed.doc().primitives;
    // U1, pad, 1, pad, 1, then the rest of the sheet.
    assert_eq!(prims.len(), 8);
    assert_eq!(ties(prims), [(1, 2), (3, 4), (6, 7)]);
    assert_eq!(object_name(prims, 6), Some("P"));
    assert_eq!(prims[0].label_id(), None);
    assert_eq!(prims[5].label_id(), None);
    assert_eq!(ed.selected(), [0, 1, 2, 3, 4, 6]);

    // Deleting the definition splits its instances, on the sheet and in other definitions.
    let mut ed = editor(&format!("[FIDOCAD]\r\n{sheet}{CHIP}"));
    assert!(ed.delete_component("project", "chip"));
    let pair = ed.libs().project().unwrap().find("pair").unwrap();
    assert_eq!(ties(&pair.primitives), [(1, 2), (3, 4)]);
    assert_eq!(ties(&ed.doc().primitives), [(0, 1), (2, 3)]);
}

#[test]
fn a_new_component_takes_only_the_ties_inside_the_selection() {
    let mut ed = editor(NAMED);
    ed.set_selected(vec![0, 1, 3]);
    let (_, key) = ed.create_component_from_selection("project", "X").unwrap();
    let def = ed.libs().project().unwrap().find(&key).unwrap();
    assert_eq!(ties(&def.primitives), [(1, 2)]);
    assert!(ed.doc().primitives.iter().all(|p| p.label_id().is_none()));
}

#[test]
fn lines_show_for_selected_labels_or_for_all() {
    let mut ed = editor(NAMED);
    assert!(ed.pane_label_lines(0).is_empty());
    ed.set_selected(vec![1]);
    assert!(ed.pane_label_lines(0).is_empty(), "object, not label");
    ed.set_selected(vec![3]);
    let lines = ed.pane_label_lines(0);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].object, (100.0, 100.0));
    assert_eq!(lines[0].label, (112.0, 100.0));

    ed.set_selected(Vec::new());
    assert!(ed.set_show_label_lines(true));
    assert!(!ed.set_show_label_lines(true));
    assert_eq!(ed.pane_label_lines(0).len(), 2);
    ed.set_layer_show(3, false);
    assert_eq!(ed.pane_label_lines(0).len(), 1);
    ed.set_show_label_lines(false);
    assert!(ed.pane_label_lines(0).is_empty());
}

#[test]
fn all_lines_include_those_inside_components() {
    // `outer` names an instance of `inner`, which names its own pad.
    let lib = "[FIDOLIB x]\r\n[inner In]\r\nPA 110 100 6 6 2 0 1\r\nLB 1\r\nTY 130 98 4 3 0 0 3 * 1\r\nLB 1\r\n[outer Out]\r\nMC 100 120 1 0 project.inner\r\nLB 1\r\nTY 140 98 4 3 0 0 3 * U\r\nLB 1\r\n";
    for placed in ["0 0", "1 0", "3 1"] {
        let mc = format!("MC 300 200 {placed} project.outer");
        let mut ed = editor(&format!("[FIDOCAD]\r\n{mc}\r\n{lib}"));
        ed.set_selected(vec![0]);
        assert!(ed.pane_label_lines(0).is_empty(), "only with Alt");
        ed.set_show_label_lines(true);
        let lines = ed.pane_label_lines(0);
        assert_eq!(lines.len(), 2, "{mc}: {lines:?}");
        if placed == "0 0" {
            // The nested instance is all of `inner`: its pad and its label.
            assert_eq!(lines[0].label.0, 340.0);
        }
        // Splitting leaves the pad and its label where they were drawn, still tied.
        ed.split_selected_components();
        assert_eq!(ed.pane_label_lines(0), lines[1..], "{mc}");
    }

    // An instance painted on one layer shows and hides its lines with that layer.
    let mut ed = editor(&format!(
        "[FIDOCAD]\r\nMC 300 200 0 0 project.outer\r\n{lib}"
    ));
    let mc = ed.doc().primitives[0].clone();
    let Primitive::Component(mut mc) = mc else {
        panic!("{mc:?}");
    };
    mc.use_component_layers = false;
    mc.layer = LayerId(2);
    ed.doc_mut().primitives[0] = Primitive::Component(mc);
    ed.set_show_label_lines(true);
    ed.set_layer_show(3, false);
    assert_eq!(ed.pane_label_lines(0).len(), 2);
    ed.set_layer_show(2, false);
    assert!(ed.pane_label_lines(0).is_empty());
}

#[test]
fn pin_tool_places_a_pin_that_can_be_named() {
    let mut ed = editor("[FIDOCAD]\r\n");
    ed.set_layer(2);
    ed.set_tool(Tool::from_id("pin"));
    assert_eq!(ed.tool().id(), "pin");
    let s = ed.world_to_screen(50.0, 60.0);
    ed.pointer_down(Point::new(50, 60), s, false, false);
    ed.pointer_up(Point::new(50, 60));
    assert_eq!(
        ed.doc().primitives,
        [Primitive::pin(Point::new(50, 60), LayerId(2))]
    );

    ed.set_tool(Tool::Select);
    ed.set_selected(vec![0]);
    let ids: Vec<_> = ed.selection_props_form().iter().map(|f| f.id).collect();
    assert_eq!(ids, [PropField::Name, PropField::Layer]);
    name(&mut ed, 0, "TP 1");
    let text = serialize_document(ed.doc(), None);
    assert!(text.contains("PN 50 60 2\r\nLB 1\r\n"), "{text}");
    let again = parse_document(&text).unwrap();
    assert_eq!(again.warnings, 0);
    assert_eq!(again.primitives, ed.doc().primitives);
}
