//! Snapshots in `tests/snapshots` of the crate under test. The other crates include this file.

use std::path::Path;

/// Compare with the snapshot, or write it when `UPDATE_SNAPSHOTS=1`.
pub fn assert_snapshot(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name);
    let actual = normalize_newlines(actual);
    if std::env::var("UPDATE_SNAPSHOTS").as_deref() == Ok("1") {
        std::fs::write(&path, actual).unwrap_or_else(|e| panic!("write {name}: {e}"));
        return;
    }
    let expected =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("missing snapshot {name}: {e}"));
    assert_eq!(
        normalize_newlines(&expected),
        actual,
        "snapshot mismatch: {name}"
    );
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}
