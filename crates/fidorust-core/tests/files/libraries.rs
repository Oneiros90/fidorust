//! `.fcl` files, and the libraries that come with the program.

use fidorust_core::fcd::{
    builtin_libraries, decode_bytes, parse_library, serialize_library, serialize_primitive,
};
use fidorust_core::library::expand_primitive;

use crate::snapshot::assert_snapshot;

#[test]
fn titles_categories_and_components_are_written_back() {
    let text =
        "[FIDOLIB My parts]\r\n[A1 Loose one]\r\nLI 0 0 1 1\r\n{One}\r\n[B1 In]\r\n{Two}\r\n";
    let lib = parse_library(text).unwrap();
    assert_eq!(lib.name, "My parts");
    assert_eq!(lib.components[0].name, "Loose one");
    assert_eq!(lib.components[1].category, "One");
    assert_eq!(serialize_library(&lib), text);
}

#[test]
fn unknown_lines_are_skipped() {
    let lib = parse_library("[FIDOLIB x]\n[C01 Named]\nDS A note\nLI 0 0 1 1\n").unwrap();
    assert_eq!(
        serialize_library(&lib),
        "[FIDOLIB x]\r\n[C01 Named]\r\nLI 0 0 1 1\r\n"
    );
    assert!(parse_library("LI 0 0 1 1\n").is_err());
}

#[test]
fn the_tree_of_the_standard_libraries() {
    let tree = builtin_libraries().tree();
    let json = serde_json::to_string_pretty(&tree).unwrap();
    assert_snapshot("library_tree.json", &json);
}

#[test]
fn the_parts_of_the_standard_components() {
    let libs = builtin_libraries();
    for (snapshot, file) in [
        (
            "stdlib_expanded.fcd",
            &include_bytes!("../../libraries/stdlib.fcl")[..],
        ),
        (
            "pcb_expanded.fcd",
            include_bytes!("../../libraries/PCB.fcl"),
        ),
        (
            "lib1_expanded.fcd",
            include_bytes!("../../libraries/lib1.fcl"),
        ),
    ] {
        let mut parts = String::new();
        for def in parse_library(&decode_bytes(file)).unwrap().components {
            parts.push_str(&format!("# {}\n", def.key));
            let expanded = def
                .primitives
                .iter()
                .flat_map(|p| expand_primitive(p, &libs));
            parts.extend(expanded.map(|p| serialize_primitive(&p)));
        }
        assert_snapshot(snapshot, &parts);
    }
}
