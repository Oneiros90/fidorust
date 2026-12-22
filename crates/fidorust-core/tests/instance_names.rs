//! User-given names of component instances, pads and pins (`NM` lines).

use fidorust_core::fcd::{
    builtin_libraries, parse_document, parse_document_with_project_library, parse_library,
    serialize_clipboard, serialize_document, serialize_library,
};
use fidorust_core::properties::{selection_props_form, PropField, PropFieldValue};
use fidorust_core::{Editor, LayerId, Point, Primitive, PropPatch, Tool};

const NAMED: &str = "[FIDOCAD]\r\nMC 40 30 0 0 080\r\nNM R1 input\r\nPA 100 100 18 18 8 0 1\r\nNM Uscita à\r\nPA 200 100 18 18 8 0 1 2\r\nLI 0 0 10 10\r\n";

fn names(text: &str) -> Vec<Option<String>> {
    let doc = parse_document(text).unwrap();
    doc.primitives
        .iter()
        .map(|p| p.instance_name().map(str::to_string))
        .collect()
}

fn editor(text: &str) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(text).unwrap();
    ed
}

fn rename(ed: &mut Editor, name: &str) -> bool {
    ed.apply_selection_props_patch(&PropPatch {
        instance_name: Some(name.into()),
        ..Default::default()
    })
    .unwrap()
}

fn hover(ed: &mut Editor, x: i32, y: i32) -> Option<String> {
    let s = ed.world_to_screen(x as f32, y as f32);
    ed.pointer_move(Point::new(x, y), s);
    ed.hover_instance_name().map(str::to_string)
}

#[test]
fn names_round_trip_on_their_own_line() {
    let doc = parse_document(NAMED).unwrap();
    assert_eq!(doc.warnings, 0);
    assert_eq!(doc.primitives.len(), 4);
    let out = serialize_document(&doc, None);
    assert!(out.contains("MC 40 30 0 0 080\r\nNM R1 input\r\n"), "{out}");
    assert!(out.contains("PA 100 100 18 18 8 0 1\r\nNM Uscita à\r\nPA 200 100 18 18 8 0 1 2\r\nLI"));
    assert_eq!(names(&out), names(NAMED));
    assert_eq!(names(&serialize_clipboard(&doc.primitives)), names(NAMED));
}

#[test]
fn a_program_that_skips_nm_reads_the_same_drawing() {
    let classic: String = NAMED
        .split_inclusive("\r\n")
        .filter(|l| !l.starts_with("NM"))
        .collect();
    let mut named = parse_document(NAMED).unwrap();
    for p in &mut named.primitives {
        p.set_instance_name("");
    }
    let plain = parse_document(&classic).unwrap();
    assert_eq!(named.primitives, plain.primitives);
    assert!(!serialize_document(&plain, None).contains("NM"));
}

#[test]
fn nm_only_names_the_line_just_above() {
    // After a line, after an unreadable pad, on another sheet, repeated, or empty.
    let text = "[FIDOCAD]\nNM a\nPA 1 1 5 5 2 0\nLI 0 0 9 9\nNM b\nMC 5 5 0 0 080\nPA bad\nNM c\nPA 9 9 5 5 2 0\n[FIDOSHEET Two]\nNM d\nPA 2 2 5 5 2 0\nNM ok\nNM e\nPA 3 3 5 5 2 0\nNM\n";
    let doc = parse_document(text).unwrap();
    let all: Vec<_> = doc
        .sheets
        .iter()
        .flat_map(|s| s.primitives.iter().map(|p| p.instance_name()))
        .collect();
    assert_eq!(all, [None, None, None, None, Some("ok"), None]);
}

#[test]
fn library_definitions_keep_names() {
    let text = "[FIDOLIB x]\r\n[A One]\r\nPA 100 100 5 5 2 0\r\nNM pin 1\r\n[B Two]\r\nNM stray\r\nMC 100 100 0 0 080\r\nNM U1\r\n";
    let lib = parse_library(text).unwrap();
    assert_eq!(
        lib.components[0].primitives[0].instance_name(),
        Some("pin 1")
    );
    assert_eq!(lib.components[1].primitives[0].instance_name(), Some("U1"));
    let again = parse_library(&serialize_library(&lib)).unwrap();
    assert_eq!(again.components, lib.components);
    let (_, project) =
        parse_document_with_project_library(&format!("[FIDOCAD]\r\n{text}")).unwrap();
    assert_eq!(project.unwrap().components, lib.components);
}

#[test]
fn properties_show_edit_and_clear_the_name() {
    let mut ed = editor("[FIDOCAD]\nPA 100 100 18 18 8 0 1\nMC 200 200 0 0 080\nLI 0 0 9 9\n");
    let form = |ed: &Editor, sel: &[usize]| {
        let prims: Vec<_> = sel.iter().map(|&i| &ed.doc().primitives[i]).collect();
        selection_props_form(&prims)
            .into_iter()
            .find(|f| f.id == PropField::InstanceName)
            .map(|f| f.value)
    };
    let string = |s: &str| Some(PropFieldValue::String { value: s.into() });
    assert_eq!(form(&ed, &[0]), string(""));
    assert_eq!(form(&ed, &[1]), string(""));
    assert_eq!(form(&ed, &[2]), None);
    assert_eq!(form(&ed, &[0, 2]), None);

    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    ed.pointer_up(Point::new(100, 107));
    assert_eq!(ed.selected(), [0]);
    assert!(!rename(&mut ed, "  "));
    assert!(rename(&mut ed, "  J1\r\nLI 0 0\t5 5 "));
    assert_eq!(form(&ed, &[0]), string("J1 LI 0 0 5 5"));
    assert_eq!(form(&ed, &[0, 1]), Some(PropFieldValue::Unset));
    assert!(rename(&mut ed, ""));
    assert_eq!(form(&ed, &[0]), string(""));
    ed.undo();
    assert_eq!(form(&ed, &[0]), string("J1 LI 0 0 5 5"));
}

#[test]
fn hover_reports_only_named_objects_and_not_while_dragging() {
    let mut ed = editor(NAMED);
    assert_eq!(hover(&mut ed, 100, 107).as_deref(), Some("Uscita à"));
    assert_eq!(hover(&mut ed, 40, 30).as_deref(), Some("R1 input"));
    assert_eq!(hover(&mut ed, 200, 107), None);
    assert_eq!(hover(&mut ed, 5, 5), None);
    assert_eq!(hover(&mut ed, 300, 300), None);

    hover(&mut ed, 100, 107);
    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    assert_eq!(ed.hover_instance_name(), None);
    ed.pointer_up(Point::new(100, 107));
    assert_eq!(ed.hover_instance_name(), Some("Uscita à"));
}

#[test]
fn renaming_in_place_needs_one_component_or_pad() {
    let mut ed = editor(NAMED);
    let name = |ed: &Editor| ed.name_edit_session().map(|s| s.name);
    assert_eq!(name(&ed), None);
    for (sel, expected) in [
        (vec![0], Some("R1 input")),
        (vec![2], Some("")),
        (vec![3], None),
        (vec![0, 1], None),
    ] {
        ed.set_selected(sel);
        assert_eq!(name(&ed).as_deref(), expected);
        assert_eq!(ed.can_rename(), expected.is_some());
    }
    ed.set_selected(vec![1]);
    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    assert!(!ed.can_rename(), "mid-drag");
    ed.pointer_up(Point::new(100, 107));
    assert!(ed.can_rename());
}

#[test]
fn name_editor_opens_at_the_pointer_or_below_the_object() {
    let mut ed = editor(NAMED);
    ed.set_selected(vec![1]);
    let at = |ed: &Editor| ed.name_edit_session().map(|s| (s.wx.round(), s.wy.round()));
    assert_eq!(at(&ed), Some((100.0, 109.0)));
    hover(&mut ed, 97, 106);
    assert_eq!(at(&ed), Some((97.0, 106.0)));
    hover(&mut ed, 200, 107);
    assert_eq!(at(&ed), Some((100.0, 109.0)));
}

#[test]
fn all_names_are_listed_per_pane_except_hidden_or_moving_objects() {
    let names = |ed: &Editor, pane| -> Vec<String> {
        let labels = ed.pane_name_labels(pane);
        labels.into_iter().map(|l| l.name).collect()
    };
    let mut ed = editor(NAMED);
    assert_eq!(names(&ed, 0), ["R1 input", "Uscita à"]);
    let pad = ed.pane_name_labels(0).remove(1);
    assert_eq!((pad.wx, pad.wy), (100.0, 100.0));

    hover(&mut ed, 100, 107);
    let hovered = |ed: &Editor| ed.pane_name_labels(0).iter().map(|l| l.hovered).collect();
    let flags: Vec<bool> = hovered(&ed);
    assert_eq!(flags, [false, true]);

    let s = ed.world_to_screen(100.0, 107.0);
    ed.pointer_down(Point::new(100, 107), s, false, false);
    assert_eq!(names(&ed, 0).len(), 2, "a click moves nothing");
    let s = ed.world_to_screen(130.0, 137.0);
    ed.pointer_move(Point::new(130, 137), s);
    assert!(names(&ed, 0).is_empty(), "moving");
    ed.pointer_up(Point::new(130, 137));
    assert_eq!(names(&ed, 0).len(), 2);

    ed.add_sheet();
    ed.set_split(true);
    ed.set_pane_sheet(0, 0);
    ed.set_pane_sheet(1, 1);
    assert_eq!(names(&ed, 0).len(), 2);
    assert!(names(&ed, 1).is_empty());

    ed.set_layer_show(1, false);
    assert_eq!(names(&ed, 0), ["R1 input"]);
}

/// Component `chip`: a filled body, two named pads, one unnamed, and a named resistor. Pad 1 is
/// at the origin.
const CHIP: &str = "[FIDOLIB Test]\r\n{Test}\r\n[chip Chip]\r\nRP 90 90 170 130 0\r\nPA 100 100 10 10 4 0 1\r\nNM 1\r\nPA 120 100 10 10 4 0 1\r\nNM 2\r\nPA 140 100 10 10 4 0 1\r\n[pair Pair]\r\nMC 100 100 0 0 test.chip\r\nNM U1\r\nMC 100 200 0 0 test.chip\r\n";

fn chip_editor(sheet: &str) -> Editor {
    let mut lib = parse_library(CHIP).unwrap();
    lib.file_stem = "test".into();
    let mut ed = Editor::new(builtin_libraries());
    ed.load_user_libraries(vec![lib]);
    ed.load_text(&format!("[FIDOCAD]\r\n{sheet}")).unwrap();
    ed
}

fn label_names(ed: &Editor) -> Vec<String> {
    let labels = ed.pane_name_labels(0);
    labels.into_iter().map(|l| l.name).collect()
}

#[test]
fn names_inside_a_component_win_over_the_instance() {
    let mut ed = chip_editor("MC 200 200 0 0 test.chip\r\nNM pippo\r\n");
    assert_eq!(label_names(&ed), ["pippo", "1", "2"]);
    for (x, y, name) in [
        (204, 200, "1"),
        (200, 200, "1"), // hole, and component origin
        (220, 200, "2"),
        (240, 200, "pippo"), // unnamed pad
        (230, 200, "pippo"), // body between two pads
        (206, 200, "pippo"), // body, within the click tolerance of pad 1
        (250, 220, "pippo"),
    ] {
        assert_eq!(hover(&mut ed, x, y).as_deref(), Some(name), "{x} {y}");
        let hovered: Vec<String> = ed
            .pane_name_labels(0)
            .into_iter()
            .filter_map(|l| l.hovered.then_some(l.name))
            .collect();
        assert_eq!(hovered, [name], "{x} {y}");
    }
    let pin = ed.pane_name_labels(0).remove(2);
    assert_eq!((pin.wx, pin.wy), (220.0, 200.0));

    // Enter still renames the instance.
    ed.set_selected(vec![0]);
    hover(&mut ed, 220, 200);
    assert_eq!(ed.name_edit_session().unwrap().name, "pippo");
}

#[test]
fn names_inside_follow_rotation_and_nesting() {
    let mut ed = chip_editor("MC 200 200 1 0 test.chip\r\n");
    assert_eq!(label_names(&ed), ["1", "2"]);
    let pin = ed.pane_name_labels(0).remove(1);
    let (x, y) = (pin.wx as i32, pin.wy as i32);
    assert_eq!((x, (y - 200).abs()), (200, 20));
    assert_eq!(hover(&mut ed, x, y).as_deref(), Some("2"));

    let mut ed = chip_editor("MC 200 200 0 0 test.pair\r\nNM outer\r\n");
    assert_eq!(label_names(&ed), ["outer", "U1", "1", "2", "1", "2"]);
    assert_eq!(hover(&mut ed, 220, 200).as_deref(), Some("2"));
    assert_eq!(hover(&mut ed, 250, 220).as_deref(), Some("U1"));
    assert_eq!(hover(&mut ed, 220, 300).as_deref(), Some("2"));
    assert_eq!(hover(&mut ed, 250, 320).as_deref(), Some("outer"));
}

#[test]
fn pin_tool_places_a_pin_with_a_name_and_a_layer() {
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
    let form = selection_props_form(&[&ed.doc().primitives[0]]);
    let ids: Vec<_> = form.iter().map(|f| f.id).collect();
    assert_eq!(ids, [PropField::InstanceName, PropField::Layer]);
    assert!(ed.can_rename());
    let patch = PropPatch {
        instance_name: Some("TP 1".into()),
        layer: Some(3),
        ..Default::default()
    };
    assert!(ed.apply_selection_props_patch(&patch).unwrap());
    assert_eq!(hover(&mut ed, 50, 60).as_deref(), Some("TP 1"));

    let text = serialize_document(ed.doc(), None);
    assert!(text.contains("PN 50 60 3\r\nNM TP 1\r\n"), "{text}");
    let again = parse_document(&text).unwrap();
    assert_eq!(again.warnings, 0);
    assert_eq!(again.primitives, ed.doc().primitives);
}
