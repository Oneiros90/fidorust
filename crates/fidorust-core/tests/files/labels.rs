//! `LB` lines, which tie a label to the object that it names.

use fidorust_core::fcd::{serialize_clipboard, serialize_library};
use fidorust_core::labels::{label_ties, object_name};
use fidorust_core::{
    parse_document, parse_document_with_project_library, parse_library, Primitive,
};

use crate::{read, write};

const NAMED: &str = "MC 40 30 0 0 080\nLB 1\nPA 100 100 18 18 8 0 1\nLB 2\n\
                     TY 60 28 4 3 0 0 0 * R1\nLB 1\nTY 112 98 4 3 0 0 3 * Uscita à\nLB 2\n\
                     PN 200 100\nLI 0 0 10 10\n";

/// `(object, label)` indices.
fn ties(prims: &[Primitive]) -> Vec<(usize, usize)> {
    let ties = label_ties(prims).into_iter();
    ties.map(|t| (t.object, t.label)).collect()
}

#[test]
fn ties_have_lines_of_their_own() {
    let doc = read(NAMED);
    assert_eq!(ties(&doc.primitives), [(0, 2), (1, 3)]);
    assert_eq!(object_name(&doc.primitives, 1), Some("Uscita à"));
    assert!(write(&doc).ends_with(NAMED));
    let copied = serialize_clipboard(&doc.primitives).replace("\r\n", "\n");
    assert_eq!(copied, format!("[FIDOCAD]\n{NAMED}"));
}

#[test]
fn a_program_that_skips_them_reads_the_same_drawing() {
    let without_ties = |line: &&str| !line.starts_with("LB");
    let classic: String = NAMED.split_inclusive('\n').filter(without_ties).collect();
    let plain = read(&classic);
    let mut tied = read(NAMED);
    for p in &mut tied.primitives {
        p.set_label_id(None);
    }
    assert_eq!(tied.primitives, plain.primitives);
    assert!(!write(&plain).contains("LB"));
}

#[test]
fn unpaired_repeated_and_misplaced_ids_are_dropped() {
    let text = "[FIDOCAD]\n\
                LB 7\nLI 0 0 9 9\nLB 7\n\
                PN 1 1\nLB 5\n\
                PN 2 2\nLB 7\nTY 0 0 4 3 0 0 0 * a\nLB 7\n\
                TY 0 9 4 3 0 0 0 * b\nLB 7\nPN 3 3\nLB 7\nPN 4 4\nLB x\n\
                [FIDOSHEET Two]\nTY 0 0 4 3 0 0 0 * c\nLB 5\n";
    let doc = parse_document(text).unwrap();
    let ids = doc.sheets.iter().map(|sheet| {
        let ids = sheet.primitives.iter().map(Primitive::label_id);
        ids.collect::<Vec<_>>()
    });
    assert_eq!(
        ids.collect::<Vec<_>>(),
        [
            // On a line, unpaired, a pair, a second label, a second object, unreadable.
            vec![None, None, Some(1), Some(1), None, None, None],
            // Of another sheet.
            vec![None]
        ]
    );
}

#[test]
fn library_definitions_keep_them() {
    let text = "[FIDOLIB x]\r\n[A One]\r\nPA 100 100 5 5 2 0\r\nLB 1\r\nTY 110 100 4 3 0 0 0 * 1\r\nLB 1\r\n\
                [B Two]\r\nTY 110 100 4 3 0 0 0 * U\r\nLB 1\r\nMC 100 100 0 0 080\r\nLB 1\r\n";
    let lib = parse_library(text).unwrap();
    assert_eq!(ties(&lib.components[0].primitives), [(0, 1)]);
    assert_eq!(ties(&lib.components[1].primitives), [(1, 0)]);
    assert_eq!(serialize_library(&lib), text);
    let file = format!("[FIDOCAD]\r\n{text}");
    let (_, project) = parse_document_with_project_library(&file).unwrap();
    assert_eq!(project.unwrap().components, lib.components);
}
