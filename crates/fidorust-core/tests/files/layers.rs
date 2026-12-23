//! `LD` lines, and the layers of files without them.

use fidorust_core::fcd::builtin_libraries;
use fidorust_core::{Document, Editor};

use crate::{assert_roundtrip, fcd_lines, read, write};

/// Name, colour and visibility.
type Layer<'a> = (&'a str, [u8; 4], bool);

fn layers(doc: &Document) -> Vec<Layer<'_>> {
    let layers = doc.layers.iter();
    layers.map(|l| (l.name.as_str(), l.color, l.show)).collect()
}

#[test]
fn files_without_layers_have_those_of_fidocad() {
    let doc = read("LI 0 0 10 10\nLI 0 0 10 10 1\n");
    assert_eq!(doc.layers.len(), 4);
    assert_eq!(layers(&doc)[1], ("PCB copper side", [0, 0, 192, 255], true));
    assert!(write(&doc).starts_with("[FIDOCAD]\nLD 0 0 0 1 Schematic\n"));
}

#[test]
fn files_without_layers_get_one_for_every_object() {
    let doc = read("LI 0 0 10 10 6\n");
    assert_eq!(doc.layers.len(), 7);
    assert_eq!(layers(&doc)[6], ("Layer 7", [192, 128, 0, 255], true));
    assert_eq!(fcd_lines(&doc.primitives), ["LI 0 0 10 10 6"]);

    let mut ed = Editor::new(builtin_libraries());
    let used_by_a_component =
        "[FIDOCAD]\nMC 10 20 0 0 project.C01\n[FIDOLIB project]\n[C01 Box]\nLI 0 0 10 10 6\n";
    ed.load_text(used_by_a_component).unwrap();
    assert_eq!(ed.doc().layers.len(), 7);
}

#[test]
fn the_layers_of_the_file_replace_the_standard_ones() {
    let text = "LD 10 20 30 0 Bottom copper\nLD 255 0 0 1 Top\nLD 1 2 3 1 128 Overlay\n";
    let doc = read(&format!("{text}LI 0 0 10 10 1\nLI 0 0 20 20 9\n"));
    assert_eq!(
        layers(&doc),
        [
            ("Bottom copper", [10, 20, 30, 255], false),
            ("Top", [255, 0, 0, 255], true),
            ("Overlay", [1, 2, 3, 128], true),
        ]
    );
    assert_eq!(
        fcd_lines(&doc.primitives),
        ["LI 0 0 10 10 1", "LI 0 0 20 20"],
        "an object on an unknown layer goes to the first one"
    );
    assert!(assert_roundtrip(&doc).starts_with(&format!("[FIDOCAD]\n{text}")));
}

#[test]
fn colours_are_clamped() {
    let doc = read("LD 300 -5 7 1 a\n");
    assert_eq!(layers(&doc), [("a", [255, 0, 7, 255], true)]);
}
