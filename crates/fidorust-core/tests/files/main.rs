//! `.fcd` and `.fcl` files: what is read, and what is written back.

mod examples;
mod labels;
mod layers;
mod libraries;
mod settings;
mod sheets;
#[path = "../common/snapshot.rs"]
mod snapshot;

use fidorust_core::fcd::serialize_primitive;
use fidorust_core::{parse_document, serialize_document, Document, Primitive};

/// Read a drawing that has only lines this program knows.
fn read(lines: &str) -> Document {
    let doc = parse_document(&format!("[FIDOCAD]\n{lines}")).unwrap();
    assert_eq!(doc.warnings, 0, "{lines}");
    doc
}

fn write(doc: &Document) -> String {
    serialize_document(doc, None).replace("\r\n", "\n")
}

/// Written and read again, a drawing is the same. Returns its file.
fn assert_roundtrip(doc: &Document) -> String {
    let text = write(doc);
    let again = parse_document(&text).unwrap();
    assert_eq!(again.sheets, doc.sheets);
    assert_eq!(again.defaults, doc.defaults);
    assert_eq!(again.common_node_groups, doc.common_node_groups);
    assert_eq!(write(&again), text);
    text
}

fn fcd_lines(prims: &[Primitive]) -> Vec<String> {
    let lines = prims.iter().map(serialize_primitive);
    lines.map(|line| line.trim_end().to_string()).collect()
}
