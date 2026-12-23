//! `[FIDOSHEET]` headers and what comes after the sheets.

use fidorust_core::parse_document_with_project_library;

use crate::{assert_roundtrip, fcd_lines, read, write};

#[test]
fn one_sheet_is_written_without_a_header() {
    for (header, name) in [("", "Foglio 1"), ("[FIDOSHEET Power]\n", "Power")] {
        let doc = read(&format!("{header}LI 0 0 10 10\n"));
        assert_eq!(doc.sheets.len(), 1);
        assert_eq!(doc.sheets[0].name, name);
        assert!(!write(&doc).contains("FIDOSHEET"));
    }
}

#[test]
fn every_sheet_has_its_grid_and_objects() {
    let sheets = "[FIDOSHEET Foglio 1]\nPS 5 5 5 5 1 1 1\nLI 0 0 10 10\n\
                  [FIDOSHEET Schema]\nPS 10 8 4 2 0 0 1\nLI 20 20 30 30\n";
    let doc = read(sheets);
    let names: Vec<_> = doc.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Foglio 1", "Schema"]);
    assert_eq!(doc.sheets[1].grid, 10);
    assert_eq!(fcd_lines(&doc.sheets[1].primitives), ["LI 20 20 30 30"]);
    assert!(assert_roundtrip(&doc).ends_with(sheets));
}

#[test]
fn the_board_block_is_kept_after_the_sheets() {
    let doc = read("LI 0 0 1 1\n[FIDOEXT pcb]\nNOTE keep this\n");
    assert_eq!(doc.pcb_ext_lines, ["NOTE keep this"]);
    assert!(assert_roundtrip(&doc).ends_with("LI 0 0 1 1\n[FIDOEXT pcb]\nNOTE keep this\n"));
    assert!(!write(&read("LI 0 0 1 1\n")).contains("FIDOEXT"));
}

#[test]
fn the_project_library_is_not_part_of_the_drawing() {
    let text = "[FIDOCAD]\nLI 0 0 10 0\n[FIDOLIB project]\n[C01 Extra]\nLI 100 100 120 100\n";
    let (doc, project) = parse_document_with_project_library(text).unwrap();
    assert_eq!(fcd_lines(&doc.primitives), ["LI 0 0 10 0"]);
    let project = project.unwrap();
    assert_eq!(project.components.len(), 1);
    assert_eq!(
        fcd_lines(&project.components[0].primitives),
        ["LI 100 100 120 100"]
    );
    let (_, none) = parse_document_with_project_library("[FIDOCAD]\nLI 0 0 10 0\n").unwrap();
    assert!(none.is_none());
}
