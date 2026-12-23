mod common;

use fidorust_wasm::App;

#[test]
fn snapshot_empty_status_layers_library() {
    let app = App::new();
    common::assert_snapshot("status.json", &pretty(&app.status_json()));
    common::assert_snapshot("layers.json", &pretty(&app.layers_json()));
    common::assert_snapshot("library.json", &pretty(&app.library_json()));
    common::assert_snapshot(
        "world_to_screen.json",
        &pretty(&app.world_to_screen_json(10.0, 20.0)),
    );
}

#[test]
fn snapshot_alimentatore_status_and_dblclick() {
    let mut app = App::new();
    app.load_fcd(include_str!("../../fidorust-core/tests/Alimentatore.fcd"))
        .unwrap();
    common::assert_snapshot("alimentatore_status.json", &pretty(&app.status_json()));
    common::assert_snapshot("alimentatore_layers.json", &pretty(&app.layers_json()));
    let click = app.dblclick(0.0, 0.0);
    common::assert_snapshot("alimentatore_dblclick.json", &click);
}

fn pretty(raw: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(raw).unwrap_or(serde_json::Value::Null);
    serde_json::to_string_pretty(&v).unwrap()
}

#[test]
fn set_view_roundtrip() {
    let mut app = App::new();
    app.set_view(8.0, 12.0, 34.0);
    let status: serde_json::Value = serde_json::from_str(&app.status_json()).unwrap();
    assert_eq!(status["zoom"].as_f64(), Some(8.0));
    assert_eq!(status["pan_x"].as_f64(), Some(12.0));
    assert_eq!(status["pan_y"].as_f64(), Some(34.0));
}

#[test]
fn registered_fonts_start_with_courier_prime() {
    let app = App::new();
    let fonts: Vec<String> = serde_json::from_str(&app.registered_fonts_json()).unwrap();
    assert_eq!(fonts.first().map(String::as_str), Some("Courier Prime"));
    assert_eq!(
        app.font_file_bytes("Courier Prime").len(),
        app.font_file_bytes("").len()
    );
    assert!(app.font_file_bytes("Courier Prime").len() > 1000);
}

fn status(app: &App) -> serde_json::Value {
    serde_json::from_str(&app.status_json()).unwrap()
}

#[test]
fn only_a_click_moves_the_focus_to_the_other_pane() {
    let mut app = App::new();
    app.load_fcd("[FIDOCAD]\n[FIDOSHEET A]\nLI 0 0 9 9\n[FIDOSHEET B]\nLI 0 0 9 9\nLI 9 0 0 9\n")
        .unwrap();
    app.set_split(true);
    app.pointer_move_on(1, 100.0, 100.0);
    app.pointer_up_on(1, 100.0, 100.0);
    app.wheel_on(1, 100.0, 100.0, -1.0);
    app.pan_on(1, 100.0, 100.0, 10.0, 10.0);
    app.zoom_on(1, 100.0, 100.0, 1.1);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&0.into(), &1.into()));
    assert_ne!(s["pane_zoom"][0], s["pane_zoom"][1]);

    app.pointer_down_on(1, 100.0, 100.0, false, false);
    app.pointer_up_on(1, 100.0, 100.0);
    app.pointer_move_on(0, 100.0, 100.0);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&1.into(), &2.into()));

    app.prepare_context_menu_on(0, 100.0, 100.0);
    assert_eq!(status(&app)["active_pane"], 0);
}

#[test]
fn a_component_is_placed_on_the_pane_that_is_clicked() {
    let mut app = App::new();
    app.load_fcd("[FIDOCAD]\n[FIDOSHEET A]\n[FIDOSHEET B]\n")
        .unwrap();
    app.set_split(true);
    app.set_tool("component");
    app.set_pending_component("080");
    app.pointer_move_on(1, 100.0, 100.0);
    assert_eq!(status(&app)["active_pane"], 0);
    app.pointer_down_on(1, 100.0, 100.0, false, false);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&1.into(), &1.into()));
    assert!(!app.sheet_is_empty(1) && app.sheet_is_empty(0));
}
