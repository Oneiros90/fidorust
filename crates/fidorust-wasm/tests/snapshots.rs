#[path = "../../fidorust-core/tests/common/snapshot.rs"]
mod snapshot;

use fidorust_wasm::App;
use snapshot::assert_snapshot;

fn assert_json_snapshot(name: &str, json: &str) {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_snapshot(name, &serde_json::to_string_pretty(&value).unwrap());
}

#[test]
fn empty_project() {
    let app = App::new();
    assert_json_snapshot("status.json", &app.status_json());
    assert_json_snapshot("layers.json", &app.layers_json());
    assert_json_snapshot("library.json", &app.library_json());
}

#[test]
fn alimentatore() {
    let mut app = App::new();
    app.load_fcd(include_str!("../../fidorust-core/tests/Alimentatore.fcd"))
        .unwrap();
    assert_json_snapshot("alimentatore_status.json", &app.status_json());
    assert_json_snapshot("alimentatore_layers.json", &app.layers_json());
}
