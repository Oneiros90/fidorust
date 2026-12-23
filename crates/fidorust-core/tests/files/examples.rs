//! Whole drawings.

use fidorust_core::fcd::parse_library;
use fidorust_core::parse_document;

use crate::snapshot::assert_snapshot;
use crate::{assert_roundtrip, fcd_lines, read, write};

/// From the site of FidoCAD.
const WEBSITE_SAMPLE: &str = "\
MC 65 35 0 0 410
MC 65 55 0 0 420
LI 65 35 65 55
LI 80 45 95 45
LI 65 45 50 45
MC 80 65 0 0 040
SA 80 45
LI 95 43 95 47
LI 95 47 102 47
SA 65 45
TE 40 35 IN
TE 95 35 OUT
MC 80 25 3 0 010
";

/// One line of every kind and with every optional part.
const EVERY_LINE: &str = "\
[FIDOCAD Matrix]
LI 1 2 3 4
LI 1 2 3 4 2
SA 5 6
SA 5 6 1
BE 0 0 1 2 3 2 4 0
BE 0 0 1 2 3 2 4 0 3
RP 0 0 10 10
RV 1 1 8 8 1
BV 2 2 12 12
BP 2 2 12 12 1
EP 0 0 10 6
EV 0 0 10 6 2
PP 0 0 4 0 4 4 0 4
PV 0 0 4 0 4 4 1
PL 0 0 20 0 4
PL 0 0 20 0 4 2
PA 10 10 18 18 8 0
PA 10 10 18 12 8 2 1
MC 10 20 1 1 080
TE 0 0 HELLO
TX 0 0 5 3 0 0 * WORLD
TY 0 0 5 3 90 3 1 Lucida++Console HI
";

#[test]
fn a_plain_drawing_is_written_as_it_was() {
    let doc = read(WEBSITE_SAMPLE);
    assert_eq!(
        fcd_lines(&doc.primitives),
        WEBSITE_SAMPLE.lines().collect::<Vec<_>>()
    );
}

#[test]
fn drawings_are_written_as_in_the_snapshots() {
    for (snapshot, text) in [
        ("alimentatore.fcd", include_str!("../Alimentatore.fcd")),
        (
            "sample.fcd",
            include_str!("../../../../apps/ui/src/lib/sample.fcd"),
        ),
        ("opcode_matrix.fcd", EVERY_LINE),
    ] {
        let doc = parse_document(text).unwrap();
        assert_snapshot(snapshot, &assert_roundtrip(&doc));
    }
}

#[test]
fn the_examples_of_the_guide_are_right() {
    let guide = include_str!("../../../../docs/fcd-format.md");
    let blocks = guide.split("```text\n").skip(1);
    let blocks: Vec<&str> = blocks.map(|b| b.split("```").next().unwrap()).collect();
    let drawings: Vec<&str> = blocks
        .iter()
        .copied()
        .filter(|b| b.starts_with("[FIDOCAD"))
        .collect();
    for text in &drawings {
        let doc = parse_document(text).unwrap();
        assert_eq!(doc.warnings, 0, "{text}");
        assert_roundtrip(&doc);
    }
    let complete = parse_document(drawings[0]).unwrap();
    assert_eq!(write(&complete), drawings[0]);

    let library = blocks.iter().find(|b| b.starts_with("[FIDOLIB")).unwrap();
    let library = parse_library(library).unwrap();
    assert_eq!(library.sections, ["Power supply", "Empty section"]);
}
