use fidorust_core::library::{LibraryKind, PROJECT_STEM};
use fidorust_core::parse::{
    builtin_libraries, parse_document, parse_document_with_project_library, parse_library,
};
use fidorust_core::serialize::{
    serialize_document, serialize_document_with_policy, serialize_library, serialize_primitive,
    SaveLibraryPolicy,
};
use fidorust_core::{ComponentDef, ComponentRef, Library, LibrarySet};
use fidorust_core::{Editor, LayerId, Line, PadAccess, PadStyle, PcbPad, Point, Primitive, Tool};

fn mc(name: &str) -> Primitive {
    Primitive::Component(ComponentRef {
        pos: Point::new(10, 10),
        rotations: 0,
        mirrored: false,
        name: name.into(),
        standard: !name.contains('.'),
        layer: LayerId(0),
        use_component_layers: true,
        label_id: None,
    })
}

fn move_one(ed: &mut Editor, stem: &str, key: &str, dest_stem: &str) -> String {
    let moved = ed.move_components(&[(stem.into(), key.into())], dest_stem, "");
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].0, dest_stem);
    moved[0].1.clone()
}

#[test]
fn create_from_selection_replaces_with_instance() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(10, 20),
        Point::new(30, 20),
        LayerId(0),
    ));
    ed.doc_mut().insert(Primitive::line(
        Point::new(10, 40),
        Point::new(30, 40),
        LayerId(0),
    ));
    ed.set_selected(vec![0, 1]);
    let created = ed
        .create_component_from_selection(PROJECT_STEM, "Nuovo componente")
        .expect("created");
    assert_eq!(created.0, PROJECT_STEM);
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(ed.doc().primitives[0].is_component());
    let lib = ed.libs().project().unwrap();
    let def = lib.find(&created.1).unwrap();
    assert_eq!(def.name, "Nuovo componente");
    assert_eq!(def.primitives.len(), 2);
}

#[test]
fn project_library_roundtrips_in_fcd() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::Line(Line {
        a: Point::new(5, 5),
        b: Point::new(15, 5),
        layer: LayerId(0),
    }));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "Box")
        .unwrap();
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("[FIDOLIB project]"));
    assert!(text.contains("[C01 Box]"));
    let (doc, project) = parse_document_with_project_library(&text).unwrap();
    assert_eq!(doc.primitives.len(), 1);
    assert!(doc.primitives[0].is_component());
    let project = project.expect("project lib");
    assert_eq!(project.components.len(), 1);
    assert_eq!(project.components[0].name, "Box");
}

#[test]
fn save_keeps_project_refs() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(5, 5),
        Point::new(15, 5),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "Box")
        .unwrap();
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("project.C01"), "{text}");
    assert!(text.contains("[FIDOLIB project]"));
}

#[test]
fn save_literal_keeps_legacy_user_refs() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(5, 5),
            Point::new(15, 5),
            LayerId(0),
        )],
    });
    ed.import_library(user);
    ed.doc_mut().insert(mc("Mine.C01"));
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("Mine.C01"), "{text}");
    assert!(!text.contains("[FIDOLIB project]"), "{text}");
    assert!(!text.contains("[FIDOLIB Mine]"), "{text}");
}

#[test]
fn parser_does_not_ingest_embedded_library_primitives() {
    let src = "\
[FIDOCAD]
LI 0 0 10 0
[FIDOLIB project]
[C01 Extra]
LI 100 100 120 100
";
    let doc = parse_document(src).unwrap();
    assert_eq!(doc.primitives.len(), 1);
    let (_, project) = parse_document_with_project_library(src).unwrap();
    let project = project.unwrap();
    assert_eq!(project.components.len(), 1);
    assert_eq!(project.components[0].primitives.len(), 1);
}

#[test]
fn delete_component_splits_instances() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(ed.delete_component(PROJECT_STEM, &key));
    assert!(ed.libs().project().unwrap().find(&key).is_none());
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(!ed.doc().primitives[0].is_component());
}

#[test]
fn move_project_component_to_user_library_keeps_instances() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(8, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "Moved")
        .unwrap();
    let dest = ed.create_user_library("Device");
    let dest_key = move_one(&mut ed, PROJECT_STEM, &key, &dest);
    assert!(ed.libs().project().unwrap().find(&key).is_some());
    assert!(ed.libs().library(&dest).unwrap().find(&dest_key).is_some());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, format!("project.{key}")),
        other => panic!("expected project instance, got {other:?}"),
    }
}

#[test]
fn component_edit_save_and_cancel() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "Edit me")
        .unwrap();
    assert!(ed.enter_component_edit(PROJECT_STEM, &key));
    assert_eq!(ed.doc().primitives.len(), 1);
    ed.set_tool(Tool::Select);
    ed.set_selected(vec![0]);
    ed.delete_selected();
    assert!(ed.doc().primitives.is_empty());
    assert!(ed.cancel_component_edit());
    let def = ed.libs().project().unwrap().find(&key).unwrap();
    assert_eq!(def.primitives.len(), 1);

    assert!(ed.enter_component_edit(PROJECT_STEM, &key));
    ed.set_selected(vec![0]);
    ed.delete_selected();
    assert!(ed.save_component_edit());
    let def = ed.libs().project().unwrap().find(&key).unwrap();
    assert!(def.primitives.is_empty());
}

#[test]
fn ds_lines_are_ignored() {
    let src = "\
[FIDOLIB project]
[C01 Named]
DS A note
LI 100 100 120 100
";
    let lib = parse_library(src).unwrap();
    assert_eq!(lib.components.len(), 1);
    assert_eq!(lib.components[0].name, "Named");
    assert_eq!(lib.components[0].primitives.len(), 1);
    let text = serialize_library(&lib);
    assert!(!text.contains("DS"), "{text}");
}

#[test]
fn rename_component_key_rewrites_refs() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(8, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "Named")
        .unwrap();
    assert!(ed.rename_component_key(PROJECT_STEM, &key, "R42"));
    assert!(ed.libs().project().unwrap().find("R42").is_some());
    assert!(ed.libs().project().unwrap().find(&key).is_none());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.R42"),
        other => panic!("expected component, got {other:?}"),
    }
}

#[test]
fn rename_component_key_rejects_invalid() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(4, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 4),
        Point::new(4, 4),
        LayerId(0),
    ));
    ed.set_selected(vec![1]);
    let (_, key2) = ed
        .create_component_from_selection(PROJECT_STEM, "B")
        .unwrap();
    assert!(!ed.rename_component_key(PROJECT_STEM, &key, ""));
    assert!(!ed.rename_component_key(PROJECT_STEM, &key, "a b"));
    assert!(!ed.rename_component_key(PROJECT_STEM, &key, "a.b"));
    assert!(!ed.rename_component_key(PROJECT_STEM, &key, "a[b]"));
    assert!(!ed.rename_component_key(PROJECT_STEM, &key, &key));
    assert!(!ed.rename_component_key(PROJECT_STEM, &key2, &key));
    assert_eq!(ed.libs().project().unwrap().find(&key).unwrap().key, key);
    assert_eq!(ed.libs().project().unwrap().find(&key2).unwrap().key, key2);
}

#[test]
fn create_preserves_body_layers_and_places_instance_on_current_layer() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 10),
        Point::new(10, 10),
        LayerId(1),
    ));
    ed.set_layer(2);
    ed.set_selected(vec![0, 1]);
    ed.create_component_from_selection(PROJECT_STEM, "Mix")
        .unwrap();
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => {
            assert_eq!(c.layer.0, 2);
            assert!(!c.use_component_layers);
        }
        _ => panic!("expected component instance"),
    }
    let def = ed.libs().project().unwrap().components.last().unwrap();
    let layers: Vec<u8> = def.primitives.iter().map(|p| p.layer().0).collect();
    assert_eq!(layers, vec![0, 1]);
}

#[test]
fn instance_expansion_uses_instance_layer() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    ed.set_selected(vec![0]);
    ed.set_layer(1);
    assert_eq!(ed.doc().primitives[0].layer().0, 1);
    let flat = fidorust_core::library::expand_primitive(&ed.doc().primitives[0], ed.libs());
    assert!(!flat.is_empty());
    assert!(flat.iter().all(|p| p.layer().0 == 1));
}

#[test]
fn instance_expansion_keeps_definition_layers_when_flag_set() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 10),
        Point::new(10, 10),
        LayerId(1),
    ));
    ed.set_selected(vec![0, 1]);
    ed.create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    match &mut ed.doc_mut().primitives[0] {
        Primitive::Component(c) => c.use_component_layers = true,
        _ => panic!(),
    }
    let flat = fidorust_core::library::expand_primitive(&ed.doc().primitives[0], ed.libs());
    let layers: Vec<u8> = flat.iter().map(|p| p.layer().0).collect();
    assert_eq!(layers, vec![0, 1]);
}

#[test]
fn set_layer_skips_instance_using_component_layers() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    match &mut ed.doc_mut().primitives[0] {
        Primitive::Component(c) => {
            c.use_component_layers = true;
            c.layer = LayerId(0);
        }
        _ => panic!(),
    }
    ed.set_selected(vec![0]);
    ed.set_layer(2);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => {
            assert!(c.use_component_layers);
            assert_eq!(c.layer.0, 0);
        }
        _ => panic!(),
    }
    assert_eq!(ed.layer().0, 2);
}

#[test]
fn component_edit_keeps_project_layers() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(1),
    ));
    ed.set_selected(vec![0]);
    let (_, key) = ed
        .create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    let n_layers = ed.doc().layers.len();
    assert!(ed.enter_component_edit(PROJECT_STEM, &key));
    assert_eq!(ed.doc().layers.len(), n_layers);
    assert!(ed.add_layer().is_some());
    ed.set_selected(vec![0]);
    ed.set_layer(2);
    assert_eq!(ed.doc().primitives[0].layer().0, 2);
    ed.set_selected(vec![0]);
    assert!(ed
        .selection_props_form()
        .iter()
        .any(|f| f.id == fidorust_core::properties::PropField::Layer));
}

#[test]
fn local_component_nonzero_layers_warns() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(1),
    ));
    ed.set_selected(vec![0]);
    let stem = ed.create_user_library("Mine");
    let (_, key) = ed.create_component_from_selection(&stem, "Box").unwrap();
    assert!(ed.local_component_uses_nonzero_layers(&stem, &key));

    ed.doc_mut().insert(Primitive::line(
        Point::new(20, 0),
        Point::new(30, 0),
        LayerId(1),
    ));
    ed.set_selected(vec![ed.doc().primitives.len() - 1]);
    let (_, pkey) = ed
        .create_component_from_selection(PROJECT_STEM, "Proj")
        .unwrap();
    assert!(!ed.local_component_uses_nonzero_layers(PROJECT_STEM, &pkey));

    ed.doc_mut().insert(Primitive::line(
        Point::new(40, 0),
        Point::new(50, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![ed.doc().primitives.len() - 1]);
    let (_, zkey) = ed.create_component_from_selection(&stem, "Zero").unwrap();
    assert!(!ed.local_component_uses_nonzero_layers(&stem, &zkey));

    assert!(ed.enter_component_edit(&stem, &key));
    assert!(ed.editing_local_component_uses_nonzero_layers());
}

#[test]
fn builtin_set_has_no_default_local_library() {
    let libs = builtin_libraries();
    assert!(libs.project().is_some());
    assert!(libs.local().is_none());
    assert_eq!(libs.user_libraries().count(), 0);
}

#[test]
fn create_user_library_unique_stem() {
    let mut ed = Editor::new(builtin_libraries());
    let a = ed.create_user_library("Mine");
    let b = ed.create_user_library("Mine");
    assert_eq!(a, "Mine");
    assert_eq!(b, "Mine 2");
    assert!(ed.libs().library(&a).is_some());
    assert!(ed.libs().library(&b).is_some());
}

#[test]
fn import_library_from_fcl() {
    let mut ed = Editor::new(builtin_libraries());
    let fcl = "\
[FIDOLIB symbols]
[C01 Box]
LI 100 100 120 100
";
    let lib = parse_library(fcl).unwrap();
    let stem = ed.import_library(lib);
    assert_eq!(stem, "symbols");
    let lib = ed.libs().library(&stem).unwrap();
    assert_eq!(lib.kind, LibraryKind::Local);
    assert_eq!(lib.components.len(), 1);
    assert_eq!(lib.components[0].name, "Box");
}

#[test]
fn rename_user_library_keeps_fcd_prefix() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(8, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let stem = ed.create_user_library("Mine");
    ed.create_component_from_selection(&stem, "Box").unwrap();
    let renamed = ed.rename_library(&stem, "Other").unwrap();
    assert_eq!(renamed, "Mine");
    let lib = ed.libs().library(&stem).unwrap();
    assert_eq!(lib.name, "Other");
    assert_eq!(lib.file_stem, "Mine");
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected project instance, got {other:?}"),
    }
    assert!(ed.libs().library(&stem).unwrap().find("C01").is_some());
}

#[test]
fn remove_user_library_explodes_and_drops_slot() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let stem = ed.create_user_library("Mine");
    ed.create_component_from_selection(&stem, "A").unwrap();
    assert!(ed.remove_user_library(&stem));
    assert!(ed.libs().library(&stem).is_none());
    assert_eq!(ed.doc().primitives.len(), 1);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("project copy must remain, got {other:?}"),
    }
}

#[test]
fn clear_project_library_explodes_and_keeps_slot() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(10, 0),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "A")
        .unwrap();
    assert!(ed.clear_project_library());
    assert!(ed.libs().project().unwrap().components.is_empty());
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(!ed.doc().primitives[0].is_component());
}

#[test]
fn save_policy_fold_copies_into_project() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(5, 5),
            Point::new(15, 5),
            LayerId(0),
        )],
    });
    ed.import_library(user);
    ed.doc_mut().insert(mc("Mine.C01"));
    assert!(ed.uses_user_library_components());
    let text =
        serialize_document_with_policy(ed.doc(), ed.libs(), SaveLibraryPolicy::FoldIntoProject);
    assert!(text.contains("project.C01"), "{text}");
    assert!(text.contains("[FIDOLIB project]"), "{text}");
    assert!(!text.contains("Mine.C01"), "{text}");
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "Mine.C01"),
        other => panic!("editor must stay local, got {other:?}"),
    }
    assert!(ed.libs().project().unwrap().components.is_empty());
}

#[test]
fn save_policy_explode_writes_primitives() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(5, 5),
            Point::new(15, 5),
            LayerId(0),
        )],
    });
    ed.import_library(user);
    ed.doc_mut().insert(mc("Mine.C01"));
    let text = serialize_document_with_policy(ed.doc(), ed.libs(), SaveLibraryPolicy::ExplodeUser);
    assert!(!text.contains("MC "), "{text}");
    assert!(text.contains("LI "), "{text}");
    match &ed.doc().primitives[0] {
        Primitive::Component(_) => {}
        other => panic!("editor must stay as instance, got {other:?}"),
    }
}

const SOLID_STATE_FCL: &str = "\
[FIDOLIB Componenti stato solido]
[CS11 Operazionale]
LI 108 100 110 100
PV 97 93 97 107 108 100
";

#[test]
fn import_preserves_spaced_fidolib_title_as_stem() {
    let mut ed = Editor::new(builtin_libraries());
    let lib = parse_library(SOLID_STATE_FCL).unwrap();
    let stem = ed.import_library(lib);
    assert_eq!(stem, "Componenti stato solido");
    let lib = ed.libs().library(&stem).unwrap();
    assert_eq!(lib.name, "Componenti stato solido");
    assert_eq!(lib.file_stem, "Componenti stato solido");
    let fcl = serialize_library(lib);
    assert!(fcl.contains("[FIDOLIB Componenti stato solido]"), "{fcl}");
}

#[test]
fn lookup_resolves_spaced_mc_prefix_from_imported_fcl() {
    let mut ed = Editor::new(builtin_libraries());
    let lib = parse_library(SOLID_STATE_FCL).unwrap();
    ed.import_library(lib);
    let found = ed
        .libs()
        .lookup("Componenti stato solido.CS11")
        .expect("CS11 should resolve");
    assert_eq!(found.1.key, "CS11");
    assert_eq!(found.1.name, "Operazionale");

    ed.load_text("[FIDOCAD]\nMC 145 80 2 1 Componenti stato solido.CS11\n")
        .unwrap();
    let expanded = fidorust_core::library::expand_primitive(&ed.doc().primitives[0], ed.libs());
    assert!(
        expanded.iter().all(|p| !p.is_component()),
        "CS11 must expand to drawing primitives"
    );
    assert!(expanded.len() >= 2, "got {} primitives", expanded.len());
    assert_eq!(ed.unresolved_component_count(), 0);
}

#[test]
fn lookup_resolves_spaced_prefix_against_already_sanitized_stem() {
    let mut ed = Editor::new(builtin_libraries());
    let mut lib = parse_library(SOLID_STATE_FCL).unwrap();
    lib.file_stem = fidorust_core::library::sanitize_stem("Componenti stato solido");
    assert_eq!(lib.file_stem, "Componentistatosolido");
    ed.import_library(lib);
    let found = ed
        .libs()
        .lookup("Componenti stato solido.CS11")
        .expect("normalized stem match");
    assert_eq!(found.0.file_stem, "Componentistatosolido");
    assert_eq!(found.1.key, "CS11");
}

#[test]
fn lookup_uses_fcl_filename_alias_when_it_differs_from_title() {
    let mut ed = Editor::new(builtin_libraries());
    let mut lib = parse_library(SOLID_STATE_FCL).unwrap();
    lib.add_filename_alias("ihjh.fcl");
    let stem = ed.import_library(lib);
    assert_eq!(stem, "Componenti stato solido");
    assert!(ed.libs().lookup("ihjh.CS11").is_some());
    assert!(ed.libs().lookup("Componenti stato solido.CS11").is_some());
}

#[test]
fn nested_mc_with_spaced_library_prefix_expands() {
    let mut ed = Editor::new(builtin_libraries());
    let dots = parse_library(
        "\
[FIDOLIB Cerchietti]
[M01 Dot]
LI 100 100 102 100
",
    )
    .unwrap();
    ed.import_library(dots);
    let relay = parse_library(
        "\
[FIDOLIB Componenti elettromeccanici]
[Ce1 Relè]
MC 100 100 0 0 Cerchietti.M01
",
    )
    .unwrap();
    ed.import_library(relay);
    let found = ed
        .libs()
        .lookup("Componenti elettromeccanici.Ce1")
        .expect("relay");
    let expanded = fidorust_core::library::expand_component(
        found.1,
        fidorust_core::Transform {
            origin: Point::new(50, 50),
            rotations: 0,
            mirrored: false,
        },
        ed.libs(),
        0,
    );
    assert_eq!(expanded.len(), 1);
    assert!(!expanded[0].is_component());
}

#[test]
fn unresolved_mc_is_counted_and_kept_as_instance() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\nMC 145 80 2 1 Componenti stato solido.CS11\nMC 170 95 2 1 Componenti stato solido.CS11\n")
        .unwrap();
    assert_eq!(ed.unresolved_component_count(), 2);
    assert_eq!(
        ed.unresolved_components(),
        vec![("Componenti stato solido.CS11".into(), 2)]
    );
    let expanded = fidorust_core::library::expand_primitive(&ed.doc().primitives[0], ed.libs());
    assert_eq!(expanded.len(), 1);
    assert!(expanded[0].is_component());
}

#[test]
fn create_user_library_keeps_spaces_in_stem() {
    let mut ed = Editor::new(builtin_libraries());
    let stem = ed.create_user_library("My Library");
    assert_eq!(stem, "My Library");
}

fn plus_terminal_component() -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    let src =
        "[FIDOCAD]\nLI 320 60 315 60 1\nPP 320 60 318 61 318 59 1\nTY 323 62 4 2 180 1 1 * +\n";
    let doc = parse_document(src).unwrap();
    for p in &doc.primitives {
        ed.doc_mut().insert(p.clone());
    }
    ed.set_selected(vec![0, 1, 2]);
    ed.create_component_from_selection(PROJECT_STEM, "Plus")
        .expect("created");
    ed
}

fn dump_doc_primitives(ed: &Editor) -> String {
    ed.doc()
        .primitives
        .iter()
        .map(serialize_primitive)
        .collect()
}

#[test]
fn rotating_a_component_matches_rotating_its_parts() {
    let mut as_component = plus_terminal_component();
    as_component.rotate_selected();
    as_component.split_selected_components();

    let mut as_parts = plus_terminal_component();
    as_parts.split_selected_components();
    as_parts.select_all();
    as_parts.rotate_selected();

    assert_eq!(
        dump_doc_primitives(&as_component),
        dump_doc_primitives(&as_parts)
    );
}

#[test]
fn rotating_a_component_twice_matches_rotating_its_parts_twice() {
    let mut as_component = plus_terminal_component();
    as_component.rotate_selected();
    as_component.rotate_selected();
    as_component.split_selected_components();

    let mut as_parts = plus_terminal_component();
    as_parts.split_selected_components();
    as_parts.select_all();
    as_parts.rotate_selected();
    as_parts.rotate_selected();

    assert_eq!(
        dump_doc_primitives(&as_component),
        dump_doc_primitives(&as_parts)
    );
}

fn rectangular_pad_component() -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::PcbPad(PcbPad {
        pos: Point::new(40, 10),
        dx: 12,
        dy: 20,
        hole: 4,
        style: PadStyle::Oval,
        layer: LayerId(1),
        access: PadAccess::Both,
        label_id: None,
    }));
    ed.set_selected(vec![0]);
    ed.create_component_from_selection(PROJECT_STEM, "Pad")
        .expect("created");
    ed
}

#[test]
fn rotating_a_component_swaps_pad_size_like_rotating_the_pad() {
    let mut as_component = rectangular_pad_component();
    as_component.rotate_selected();
    as_component.split_selected_components();

    let mut as_parts = rectangular_pad_component();
    as_parts.split_selected_components();
    as_parts.select_all();
    as_parts.rotate_selected();

    assert_eq!(
        dump_doc_primitives(&as_component),
        dump_doc_primitives(&as_parts)
    );
    match &as_parts.doc().primitives[0] {
        Primitive::PcbPad(pad) => assert_eq!((pad.dx, pad.dy), (20, 12)),
        _ => panic!("expected pad"),
    }
}

fn component_name(p: &Primitive) -> &str {
    match p {
        Primitive::Component(c) => c.name.as_str(),
        _ => panic!("expected component"),
    }
}

#[test]
fn import_fcd_appends_sheets_and_uniquifies_names() {
    let mut dest = Editor::new(builtin_libraries());
    dest.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(1, 0),
        LayerId(0),
    ));
    assert_eq!(dest.sheet_names(), vec!["Foglio 1".to_string()]);

    let incoming =
        "[FIDOCAD]\n[FIDOSHEET Foglio 1]\nLI 10 10 20 20\n[FIDOSHEET Schema]\nLI 30 30 40 40\n";
    let first = dest.import_fcd_sheets(incoming).unwrap();
    assert_eq!(first, 1);
    assert_eq!(
        dest.sheet_names(),
        vec![
            "Foglio 1".to_string(),
            "Foglio 1 2".to_string(),
            "Schema".to_string()
        ]
    );
    assert_eq!(dest.doc().sheets[0].primitives.len(), 1);
    assert_eq!(dest.doc().sheets[1].primitives.len(), 1);
    assert_eq!(dest.doc().sheets[2].primitives.len(), 1);
    assert_eq!(dest.doc().view_index(), 1);
}

#[test]
fn import_fcd_remaps_conflicting_project_components() {
    let mut dest = Editor::new(builtin_libraries());
    dest.doc_mut().insert(Primitive::line(
        Point::new(5, 5),
        Point::new(15, 5),
        LayerId(0),
    ));
    dest.set_selected(vec![0]);
    dest.create_component_from_selection(PROJECT_STEM, "Box")
        .unwrap();
    assert_eq!(component_name(&dest.doc().primitives[0]), "project.C01");

    let incoming = "\
[FIDOCAD]\n\
[FIDOSHEET Import]\n\
MC 0 0 0 0 project.C01\n\
[FIDOLIB project]\n\
[C01 Nested]\n\
LI 0 0 1 1\n\
[C02 Wrapper]\n\
MC 0 0 0 0 project.C01\n";

    dest.import_fcd_sheets(incoming).unwrap();
    assert_eq!(dest.sheet_count(), 2);
    assert_eq!(dest.sheet_names()[1], "Import");
    assert_eq!(
        component_name(&dest.doc().sheets[0].primitives[0]),
        "project.C01",
        "existing instances must keep the original key"
    );
    assert_eq!(
        component_name(&dest.doc().sheets[1].primitives[0]),
        "project.C03",
        "incoming C01 should skip dest C01 and incoming C02"
    );

    let project = dest.libs().project().unwrap();
    assert_eq!(project.components.len(), 3);
    assert_eq!(project.components[0].key, "C01");
    assert_eq!(project.components[0].name, "Box");
    assert_eq!(project.components[1].key, "C03");
    assert_eq!(project.components[1].name, "Nested");
    assert_eq!(project.components[2].key, "C02");
    assert_eq!(project.components[2].name, "Wrapper");
    assert_eq!(
        component_name(&project.components[2].primitives[0]),
        "project.C03"
    );
}

#[test]
fn import_fcd_uniquifies_component_display_names() {
    let mut dest = Editor::new(builtin_libraries());
    dest.doc_mut().insert(Primitive::line(
        Point::new(5, 5),
        Point::new(15, 5),
        LayerId(0),
    ));
    dest.set_selected(vec![0]);
    dest.create_component_from_selection(PROJECT_STEM, "Relay")
        .unwrap();

    let incoming = "\
[FIDOCAD]\n\
[FIDOSHEET Extra]\n\
LI 1 1 2 2\n\
[FIDOLIB project]\n\
[C99 Relay]\n\
LI 0 0 3 3\n";
    dest.import_fcd_sheets(incoming).unwrap();
    let project = dest.libs().project().unwrap();
    assert_eq!(project.find("C01").unwrap().name, "Relay");
    assert_eq!(project.find("C99").unwrap().name, "Relay 2");
}

#[test]
fn import_fcd_undo_restores_sheets_and_library() {
    let mut dest = Editor::new(builtin_libraries());
    dest.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(4, 0),
        LayerId(0),
    ));
    dest.import_fcd_sheets(
        "[FIDOCAD]\n[FIDOSHEET Extra]\nLI 9 9 8 8\n[FIDOLIB project]\n[C01 Imp]\nLI 0 0 1 1\n",
    )
    .unwrap();
    assert_eq!(dest.sheet_count(), 2);
    assert_eq!(dest.libs().project().unwrap().components.len(), 1);
    dest.undo();
    assert_eq!(dest.sheet_count(), 1);
    assert!(dest.libs().project().unwrap().components.is_empty());
    assert_eq!(dest.sheet_names()[0], "Foglio 1");
}

#[test]
fn import_fcd_refuses_while_editing_component() {
    let mut dest = Editor::new(builtin_libraries());
    dest.doc_mut().insert(Primitive::line(
        Point::new(5, 5),
        Point::new(15, 5),
        LayerId(0),
    ));
    dest.set_selected(vec![0]);
    let key = dest
        .create_component_from_selection(PROJECT_STEM, "Edit me")
        .unwrap()
        .1;
    assert!(dest.enter_component_edit(PROJECT_STEM, &key));
    let err = dest
        .import_fcd_sheets("[FIDOCAD]\nLI 0 0 1 1\n")
        .unwrap_err();
    assert_eq!(err.to_string(), "cannot import while editing a component");
    assert_eq!(dest.sheet_count(), 1);
}

#[test]
fn fold_sticks_and_reopen_does_not_use_user_library() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(5, 5),
            Point::new(15, 5),
            LayerId(0),
        )],
    });
    ed.import_library(user);
    ed.doc_mut().insert(mc("Mine.C01"));
    assert!(ed.uses_user_library_components());
    ed.apply_save_library_policy(SaveLibraryPolicy::FoldIntoProject);
    assert!(!ed.uses_user_library_components());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected project instance, got {other:?}"),
    }
    assert_eq!(ed.libs().project().unwrap().components.len(), 1);
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("project.C01"), "{text}");
    assert!(!text.contains("Mine.C01"), "{text}");

    let user = ed.libs().library("Mine").unwrap().clone();
    let mut reopened = Editor::new(builtin_libraries());
    reopened.import_library(user);
    reopened.load_text(&text).unwrap();
    assert!(
        !reopened.uses_user_library_components(),
        "project copy must win over the still-loaded user library"
    );
    match &reopened.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected project instance, got {other:?}"),
    }
}

#[test]
fn fold_rewrites_filename_alias_onto_project_library() {
    let mut ed = Editor::new(builtin_libraries());
    let mut lib = parse_library(SOLID_STATE_FCL).unwrap();
    lib.add_filename_alias("ihjh.fcl");
    ed.import_library(lib);
    ed.doc_mut().insert(Primitive::Component(ComponentRef {
        pos: Point::new(10, 10),
        rotations: 0,
        mirrored: false,
        name: "ihjh.CS11".into(),
        standard: false,
        layer: LayerId(0),
        use_component_layers: true,
        label_id: None,
    }));
    assert!(ed.uses_user_library_components());
    ed.apply_save_library_policy(SaveLibraryPolicy::FoldIntoProject);
    assert!(!ed.uses_user_library_components());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.CS11"),
        other => panic!("expected project instance, got {other:?}"),
    }
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("project.CS11"), "{text}");
    assert!(!text.contains("ihjh.CS11"), "{text}");
}

#[test]
fn lookup_prefers_project_library_when_prefix_matches_both() {
    let body_user = vec![Primitive::line(
        Point::new(0, 0),
        Point::new(1, 0),
        LayerId(0),
    )];
    let body_project = vec![Primitive::line(
        Point::new(0, 0),
        Point::new(9, 0),
        LayerId(0),
    )];
    let mut libs = LibrarySet::new();
    let mut user = Library::empty_user("Mine", "project");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "From user".into(),
        category: String::new(),
        primitives: body_user,
    });
    libs.add(user);
    let mut project = Library::empty_project();
    project.components.push(ComponentDef {
        key: "C01".into(),
        name: "From project".into(),
        category: String::new(),
        primitives: body_project,
    });
    libs.add(project);

    let (lib, def) = libs.lookup("project.C01").expect("resolved");
    assert_eq!(lib.kind, LibraryKind::Project);
    assert_eq!(def.name, "From project");
}

#[test]
fn lookup_prefers_equivalent_project_copy_over_user_library() {
    let body = vec![Primitive::line(
        Point::new(0, 0),
        Point::new(4, 0),
        LayerId(0),
    )];
    let mut libs = LibrarySet::new();
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: body.clone(),
    });
    libs.add(user);
    let mut project = Library::empty_project();
    project.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: body,
    });
    libs.add(project);

    let (lib, def) = libs.lookup("Mine.C01").expect("resolved");
    assert_eq!(lib.kind, LibraryKind::Project);
    assert_eq!(def.key, "C01");
}

#[test]
fn lookup_keeps_user_library_when_project_component_differs() {
    let mut libs = LibrarySet::new();
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(0, 0),
            Point::new(4, 0),
            LayerId(0),
        )],
    });
    libs.add(user);
    let mut project = Library::empty_project();
    project.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(0, 0),
            Point::new(40, 0),
            LayerId(0),
        )],
    });
    libs.add(project);

    let (lib, def) = libs.lookup("Mine.C01").expect("resolved");
    assert_eq!(lib.kind, LibraryKind::Local);
    assert_eq!(def.primitives.len(), 1);
}

#[test]
fn skipped_save_prompt_rewrites_user_names_onto_project() {
    let mut ed = Editor::new(builtin_libraries());
    let stem = ed.import_library(parse_library(SOLID_STATE_FCL).unwrap());
    let def = ed
        .libs()
        .library(&stem)
        .unwrap()
        .find("CS11")
        .unwrap()
        .clone();
    let mut project = ed.libs().project().cloned().unwrap();
    project.components.push(def);
    ed.set_project_library(Some(project));
    ed.doc_mut().insert(Primitive::Component(ComponentRef {
        pos: Point::new(10, 10),
        rotations: 0,
        mirrored: false,
        name: "Componenti stato solido.CS11".into(),
        standard: false,
        layer: LayerId(0),
        use_component_layers: true,
        label_id: None,
    }));
    assert!(
        !ed.uses_user_library_components(),
        "equivalent project copy must suppress the save prompt"
    );
    let before = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(
        before.contains("Componenti stato solido.CS11"),
        "keep-serialize still writes the user prefix: {before}"
    );

    assert!(ed.canonicalize_project_component_refs());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.CS11"),
        other => panic!("expected project instance, got {other:?}"),
    }
    let text = serialize_document(ed.doc(), Some(ed.libs()));
    assert!(text.contains("project.CS11"), "{text}");
    assert!(!text.contains("Componenti stato solido.CS11"), "{text}");

    let mut bare = Editor::new(builtin_libraries());
    bare.load_text(&text).unwrap();
    assert_eq!(bare.unresolved_component_count(), 0);
    assert!(!bare.canonicalize_project_component_refs());
}

#[test]
fn selected_library_component_resolves_stdlib() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\nMC 50 50 0 0 080\n").unwrap();
    assert!(ed.selected_library_component().is_none());
    ed.set_selected(vec![0]);
    let (stem, key, name) = ed.selected_library_component().expect("resolved");
    assert_eq!(stem, "stdlib");
    assert_eq!(key, "080");
    assert!(name.to_lowercase().contains("resist"), "{name}");
}

#[test]
fn selected_library_component_rejects_mixed_selection() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text("[FIDOCAD]\nMC 50 50 0 0 080\nLI 0 0 10 0 0\n")
        .unwrap();
    ed.set_selected(vec![0, 1]);
    assert!(ed.selected_library_component().is_none());
    ed.set_selected(vec![1]);
    assert!(ed.selected_library_component().is_none());
}

fn user_box_lib() -> Library {
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "C01".into(),
        name: "Box".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(0, 0),
            Point::new(4, 0),
            LayerId(0),
        )],
    });
    user
}

#[test]
fn create_from_selection_in_user_library_places_project_copy() {
    let mut ed = Editor::new(builtin_libraries());
    ed.doc_mut().insert(Primitive::line(
        Point::new(5, 5),
        Point::new(15, 5),
        LayerId(0),
    ));
    ed.set_selected(vec![0]);
    let stem = ed.create_user_library("Mine");
    let created = ed.create_component_from_selection(&stem, "Box").unwrap();
    assert_eq!(created.0, stem);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected project instance, got {other:?}"),
    }
    assert!(ed.libs().library(&stem).unwrap().find("C01").is_some());
    assert!(ed.libs().project().unwrap().find("C01").is_some());
    assert!(!ed.uses_user_library_components());
}

#[test]
fn place_user_component_copies_definition_and_nested_user_child() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "DOT".into(),
        name: "Dot".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(0, 0),
            Point::new(2, 0),
            LayerId(0),
        )],
    });
    user.components.push(ComponentDef {
        key: "PAR".into(),
        name: "Parent".into(),
        category: String::new(),
        primitives: vec![
            Primitive::Component(ComponentRef {
                pos: Point::new(100, 100),
                rotations: 0,
                mirrored: false,
                name: "Mine.DOT".into(),
                standard: false,
                layer: LayerId(0),
                use_component_layers: true,
                label_id: None,
            }),
            Primitive::Component(ComponentRef {
                pos: Point::new(120, 100),
                rotations: 0,
                mirrored: false,
                name: "080".into(),
                standard: true,
                layer: LayerId(0),
                use_component_layers: true,
                label_id: None,
            }),
        ],
    });
    ed.import_library(user);
    ed.set_pending_component(Some("Mine.PAR".into()));
    ed.insert_pending_component_at(Point::new(10, 10));
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.PAR"),
        other => panic!("expected project instance, got {other:?}"),
    }
    let user_par = ed.libs().library("Mine").unwrap().find("PAR").unwrap();
    match &user_par.primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "Mine.DOT"),
        other => panic!("user catalog must keep nested user ref, got {other:?}"),
    }
    match &user_par.primitives[1] {
        Primitive::Component(c) => assert_eq!(c.name, "080"),
        other => panic!("expected builtin child, got {other:?}"),
    }
    let project = ed.libs().project().unwrap();
    assert!(project.find("PAR").is_some());
    assert!(project.find("DOT").is_some());
    let project_par = project.find("PAR").unwrap();
    match &project_par.primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.DOT"),
        other => panic!("expected copied nested user child, got {other:?}"),
    }
    match &project_par.primitives[1] {
        Primitive::Component(c) => assert_eq!(c.name, "080"),
        other => panic!("builtin child must stay a reference, got {other:?}"),
    }
}

#[test]
fn editing_user_library_does_not_change_placed_copy() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.set_pending_component(Some("Mine.C01".into()));
    ed.insert_pending_component_at(Point::new(10, 10));
    let original = ed.libs().project().unwrap().find("C01").unwrap().clone();
    assert!(ed.enter_component_edit("Mine", "C01"));
    ed.set_selected(vec![0]);
    ed.delete_selected();
    ed.doc_mut().insert(Primitive::line(
        Point::new(0, 0),
        Point::new(40, 0),
        LayerId(0),
    ));
    assert!(ed.save_component_edit());
    let project_def = ed.libs().project().unwrap().find("C01").unwrap();
    assert_eq!(project_def.primitives, original.primitives);
    ed.set_pending_component(Some("Mine.C01".into()));
    ed.insert_pending_component_at(Point::new(40, 40));
    let names: Vec<_> = ed
        .doc()
        .primitives
        .iter()
        .filter_map(|p| match p {
            Primitive::Component(c) => Some(c.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["project.C01", "project.C02"]);
}

#[test]
fn open_legacy_user_ref_resolves_until_save_fold() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.load_text("[FIDOCAD]\nMC 10 10 0 0 Mine.C01\n").unwrap();
    assert_eq!(ed.unresolved_component_count(), 0);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "Mine.C01"),
        other => panic!("open must keep the user prefix, got {other:?}"),
    }
    assert!(ed.libs().project().unwrap().components.is_empty());
    ed.apply_save_library_policy(SaveLibraryPolicy::FoldIntoProject);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("save fold must rewrite, got {other:?}"),
    }
    assert!(ed.libs().project().unwrap().find("C01").is_some());
    let user_def = ed.libs().library("Mine").unwrap().find("C01").unwrap();
    assert_eq!(user_def.primitives.len(), 1);
}

#[test]
fn place_builtin_component_stays_reference() {
    let mut ed = Editor::new(builtin_libraries());
    ed.set_pending_component(Some("080".into()));
    ed.insert_pending_component_at(Point::new(50, 50));
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => {
            assert_eq!(c.name, "080");
            assert!(c.standard);
        }
        other => panic!("expected stdlib instance, got {other:?}"),
    }
    assert!(ed.libs().project().unwrap().components.is_empty());
}

#[test]
fn remove_user_library_explodes_legacy_refs() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.doc_mut().insert(mc("Mine.C01"));
    assert!(ed.remove_user_library("Mine"));
    assert!(ed.libs().library("Mine").is_none());
    assert_eq!(ed.doc().primitives.len(), 1);
    assert!(!ed.doc().primitives[0].is_component());
}

#[test]
fn move_user_component_between_libraries_rewrites_legacy_refs() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.doc_mut().insert(mc("Mine.C01"));
    let dest = ed.create_user_library("Other");
    let dest_key = move_one(&mut ed, "Mine", "C01", &dest);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, format!("{dest}.{dest_key}")),
        other => panic!("expected rewritten leftover ref, got {other:?}"),
    }
    assert!(ed.libs().library("Mine").unwrap().find("C01").is_none());
}

#[test]
fn edit_selected_legacy_user_instance_embeds_into_project() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.doc_mut().insert(mc("Mine.C01"));
    ed.set_selected(vec![0]);
    assert!(ed.edit_selected_component());
    assert_eq!(ed.editing_component(), Some(("project", "C01")));
    assert!(ed.cancel_component_edit());
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected embedded project instance, got {other:?}"),
    }
}

#[test]
fn paste_user_component_embeds_into_project() {
    let mut ed = Editor::new(builtin_libraries());
    ed.import_library(user_box_lib());
    ed.paste_primitives("[FIDOCAD]\nMC 10 10 0 0 Mine.C01\n")
        .unwrap();
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.C01"),
        other => panic!("expected pasted project copy, got {other:?}"),
    }
    assert!(ed.libs().project().unwrap().find("C01").is_some());
}

#[test]
fn fold_does_not_rewrite_user_catalog_nested_names() {
    let mut ed = Editor::new(builtin_libraries());
    let mut user = Library::empty_user("Mine", "Mine");
    user.components.push(ComponentDef {
        key: "DOT".into(),
        name: "Dot".into(),
        category: String::new(),
        primitives: vec![Primitive::line(
            Point::new(0, 0),
            Point::new(2, 0),
            LayerId(0),
        )],
    });
    user.components.push(ComponentDef {
        key: "PAR".into(),
        name: "Parent".into(),
        category: String::new(),
        primitives: vec![Primitive::Component(ComponentRef {
            pos: Point::new(100, 100),
            rotations: 0,
            mirrored: false,
            name: "Mine.DOT".into(),
            standard: false,
            layer: LayerId(0),
            use_component_layers: true,
            label_id: None,
        })],
    });
    ed.import_library(user);
    ed.doc_mut().insert(mc("Mine.PAR"));
    ed.apply_save_library_policy(SaveLibraryPolicy::FoldIntoProject);
    match &ed.doc().primitives[0] {
        Primitive::Component(c) => assert_eq!(c.name, "project.PAR"),
        other => panic!("expected project instance, got {other:?}"),
    }
    match &ed
        .libs()
        .library("Mine")
        .unwrap()
        .find("PAR")
        .unwrap()
        .primitives[0]
    {
        Primitive::Component(c) => assert_eq!(c.name, "Mine.DOT"),
        other => panic!("catalog nested ref must stay, got {other:?}"),
    }
}

fn line_at(y: i32) -> Primitive {
    Primitive::line(Point::new(0, y), Point::new(20, y), LayerId(0))
}

fn mc_at(name: &str, x: i32) -> Primitive {
    let mut p = mc(name);
    if let Primitive::Component(c) = &mut p {
        c.pos = Point::new(x, 10);
    }
    p
}

#[test]
fn select_same_picks_instances_of_one_component() {
    use fidorust_core::SameTarget;
    let mut ed = Editor::new(builtin_libraries());
    let a = ed.doc_mut().insert(mc_at("pcb.R11", 0));
    ed.doc_mut().insert(line_at(50));
    let b = ed.doc_mut().insert(mc_at("pcb.R11", 100));
    ed.doc_mut().insert(mc_at("pcb.R10", 200));
    ed.set_selected(vec![a]);
    assert_eq!(
        ed.select_same_target(),
        Some(SameTarget::Component("pcb.R11".into()))
    );
    assert!(ed.select_same());
    let mut sel = ed.selected().to_vec();
    sel.sort();
    assert_eq!(sel, vec![a, b]);
}

#[test]
fn select_same_picks_primitives_of_one_type() {
    let mut ed = Editor::new(builtin_libraries());
    let l1 = ed.doc_mut().insert(line_at(0));
    ed.doc_mut().insert(mc_at("pcb.R11", 0));
    let l2 = ed.doc_mut().insert(line_at(40));
    ed.doc_mut().insert(Primitive::pcb_pad(PcbPad {
        pos: Point::new(5, 5),
        dx: 10,
        dy: 10,
        hole: 4,
        style: PadStyle::Oval,
        layer: LayerId(1),
        access: PadAccess::Both,
        label_id: None,
    }));
    ed.set_selected(vec![l2]);
    assert_eq!(
        ed.select_same_target(),
        Some(fidorust_core::SameTarget::Kind("line"))
    );
    assert!(ed.select_same());
    let mut sel = ed.selected().to_vec();
    sel.sort();
    assert_eq!(sel, vec![l1, l2]);
}

#[test]
fn select_same_needs_one_kind_in_the_selection() {
    let mut ed = Editor::new(builtin_libraries());
    let l = ed.doc_mut().insert(line_at(0));
    let c = ed.doc_mut().insert(mc_at("pcb.R11", 0));
    let c2 = ed.doc_mut().insert(mc_at("pcb.R10", 50));
    ed.set_selected(vec![]);
    assert_eq!(ed.select_same_target(), None);
    assert!(!ed.select_same());
    ed.set_selected(vec![l, c]);
    assert_eq!(ed.select_same_target(), None);
    ed.set_selected(vec![c, c2]);
    assert_eq!(ed.select_same_target(), None, "two different components");
    assert!(!ed.select_same());
    assert_eq!(ed.selected().len(), 2, "selection unchanged");
}
