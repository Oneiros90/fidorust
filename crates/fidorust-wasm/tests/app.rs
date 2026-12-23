//! What the UI relies on: coordinates, focus of the panes, JSON in and out.

use fidorust_wasm::App;
use serde_json::{json, Value};

const TWO_SHEETS: &str = "[FIDOCAD]\r\n\
    [FIDOSHEET A]\nLI 0 0 9 9\n\
    [FIDOSHEET B]\nLI 0 0 9 9\nLI 9 0 0 9\n";

fn open(fcd: &str) -> App {
    let mut app = App::new();
    app.load_fcd(fcd).unwrap();
    app
}

/// One LU is ten pixels, and the origin is in the corner.
fn open_at_scale(fcd: &str) -> App {
    let mut app = open(fcd);
    app.set_pane_view(0, 10.0, 0.0, 0.0);
    app
}

fn parse(json: &str) -> Value {
    serde_json::from_str(json).unwrap()
}

fn status(app: &App) -> Value {
    parse(&app.status_json())
}

fn click(app: &mut App, pane: usize, sx: f32, sy: f32) {
    app.pointer_down_on(pane, sx, sy, false, false);
    app.pointer_up_on(pane, sx, sy);
}

/// What is on the sheet, selected or not.
fn drawing(app: &mut App) -> String {
    app.key("a", true);
    app.clipboard_fcd().trim_end().to_string()
}

#[test]
fn view_of_a_pane() {
    let mut app = open(TWO_SHEETS);
    app.set_split(true);
    app.set_pane_view(1, 8.0, 12.0, 34.0);
    let s = status(&app);
    assert_eq!(s["pane_zoom"][1], 8.0);
    assert_eq!(s["pane_pan_x"][1], 12.0);
    assert_eq!(s["pane_pan_y"][1], 34.0);
    assert_ne!(s["zoom"], 8.0, "the pane in focus is the other one");
}

#[test]
fn a_sheet_fits_the_canvas_of_its_pane() {
    let mut app = open("[FIDOCAD]\nLI 0 0 100 100\n");
    app.set_split(true);
    app.resize_pane(0, 400.0, 400.0);
    app.resize_pane(1, 800.0, 800.0);
    app.fit_pane(0);
    app.fit_pane(1);
    let zoom = &status(&app)["pane_zoom"];
    assert!(zoom[1].as_f64() > zoom[0].as_f64(), "{zoom}");
    assert_eq!(status(&app)["active_pane"], 0);
}

#[test]
fn only_a_click_moves_the_focus_to_the_other_pane() {
    let mut app = open(TWO_SHEETS);
    app.set_split(true);
    app.set_pane_sheet(1, 1);
    app.pointer_move_on(1, 100.0, 100.0);
    app.pointer_up_on(1, 100.0, 100.0);
    app.wheel_on(1, 100.0, 100.0, -1.0);
    app.pan_on(1, 100.0, 100.0, 10.0, 10.0);
    app.zoom_on(1, 100.0, 100.0, 1.1);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&json!(0), &json!(1)));
    assert_ne!(s["pane_zoom"][0], s["pane_zoom"][1]);

    click(&mut app, 1, 100.0, 100.0);
    app.pointer_move_on(0, 100.0, 100.0);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&json!(1), &json!(2)));

    app.prepare_context_menu_on(0, 100.0, 100.0);
    assert_eq!(status(&app)["active_pane"], 0);
}

#[test]
fn a_component_is_placed_on_the_pane_that_is_clicked() {
    let mut app = open("[FIDOCAD]\n[FIDOSHEET A]\n[FIDOSHEET B]\n");
    app.set_split(true);
    app.pick_component("080");
    let s = status(&app);
    assert_eq!(s["tool"], "component");
    assert_eq!(s["pending_component"], "080");
    app.pointer_move_on(1, 100.0, 100.0);
    assert_eq!(status(&app)["active_pane"], 0);
    app.pointer_down_on(1, 100.0, 100.0, false, false);
    let s = status(&app);
    assert_eq!((&s["active_pane"], &s["n"]), (&json!(1), &json!(1)));
    assert!(!app.sheet_is_empty(1) && app.sheet_is_empty(0));
}

#[test]
fn a_component_dropped_is_selected() {
    let mut app = open_at_scale("[FIDOCAD]\n");
    assert!(app.drop_component("080", 200.0, 300.0));
    let s = status(&app);
    assert_eq!((&s["selected"], &s["tool"]), (&json!(1), &json!("select")));
    assert_eq!(
        app.clipboard_fcd().trim_end(),
        "[FIDOCAD]\r\nMC 20 30 0 0 080"
    );
}

#[test]
fn moving_the_pointer_redraws_only_what_changes() {
    let mut app = open_at_scale("[FIDOCAD]\nLI 10 10 50 10\n");
    assert!(!app.pointer_move_on(0, 700.0, 500.0), "nothing there");
    assert!(app.pointer_move_on(0, 300.0, 100.0), "on the line");
    assert!(!app.pointer_move_on(0, 310.0, 100.0), "still on it");
    assert!(app.pointer_move_on(0, 700.0, 500.0), "off the line");
    app.set_tool("line");
    app.pointer_down_on(0, 100.0, 300.0, false, false);
    assert!(app.pointer_move_on(0, 200.0, 300.0), "drawing");
}

#[test]
fn double_click() {
    let mut app = open_at_scale("[FIDOCAD]\nLI 10 10 50 10\nTY 10 20 4 3 0 0 0 * abc\n");
    assert_eq!(app.dblclick_on(0, 700.0, 500.0), "null");
    assert_eq!(
        parse(&app.dblclick_on(0, 300.0, 100.0)),
        json!({ "action": "properties" })
    );
    assert_eq!(
        parse(&app.dblclick_on(0, 115.0, 220.0)),
        json!({
            "index": 1, "text": "abc", "wx": 10, "wy": 20, "sx": 3, "sy": 4, "angle": 0, "style": 0,
        })
    );
}

#[test]
fn text_edited_in_place() {
    let mut app = open_at_scale("[FIDOCAD]\nTY 10 20 4 3 0 0 0 * abc\n");
    assert_eq!(app.begin_label_edit(), "null");
    app.key("a", true);
    assert_eq!(parse(&app.begin_label_edit())["text"], "abc");
    assert!(app.set_typed_text("abcd"));
    app.cancel_text_edit();
    assert!(!app.set_typed_text("abcd"));
    app.begin_label_edit();
    app.commit_text_edit("xyz");
    assert_eq!(drawing(&mut app), "[FIDOCAD]\r\nTY 10 20 4 3 0 0 0 * xyz");
}

#[test]
fn keys() {
    let mut app = open_at_scale("[FIDOCAD]\nLI 10 10 50 10\n");
    assert!(app.key("a", true));
    assert!(!app.key("r", true), "the browser reloads the page");
    assert!(app.key("Delete", false));
    assert_eq!(status(&app)["n"], 0);
    assert!(app.key("z", true));
    assert_eq!(status(&app)["n"], 1);
    assert!(app.key("y", true));
    assert_eq!(status(&app)["n"], 0);
    assert!(!app.key("q", false));
}

#[test]
fn properties_of_the_selection() {
    let mut app = open_at_scale("[FIDOCAD]\nRV 10 10 50 50\n");
    app.key("a", true);
    let field = |app: &App, id: &str| {
        let form = parse(&app.selection_props_form_json());
        let mut fields = form.as_array().unwrap().iter();
        fields.find(|f| f["id"] == id).cloned().unwrap()
    };
    assert_eq!(field(&app, "filled")["value"]["value"], false);
    app.apply_selection_props(r#"{ "filled": true }"#).unwrap();
    assert_eq!(drawing(&mut app), "[FIDOCAD]\r\nRP 10 10 50 50");
    assert!(app.apply_selection_props("{").is_err());
}

#[test]
fn fonts_to_choose_from() {
    let mut app = open("[FIDOCAD]\nTY 10 20 4 3 0 0 0 Unknown++Font abc\n");
    app.key("a", true);
    let form = parse(&app.selection_props_form_json());
    let mut fields = form.as_array().unwrap().iter();
    let font = fields.find(|f| f["id"] == "fontFace").unwrap();
    assert_eq!(
        font["kind"],
        json!({ "kind": "choice", "options": ["Courier Prime", "Unknown Font"] })
    );
    assert!(!app.register_font("Not a font", b"abc"));
    assert!(app.font_file_bytes("Unknown Font").is_empty());
    assert!(app.font_file_bytes("Courier Prime").len() > 1000);
}

#[test]
fn settings() {
    let mut app = App::new();
    app.apply_sheet_settings(
        r#"{ "grid": 7, "grid_y": 8, "snap": 3, "snap_y": 4, "show_grid": false, "snap_enable": false }"#,
    )
    .unwrap();
    let mut defaults = status(&app)["defaults"].clone();
    defaults["line_stroke_hundredths"] = json!(50);
    app.apply_drawing_defaults(
        &json!({ "hide_component_origin": true, "defaults": defaults }).to_string(),
    )
    .unwrap();
    let s = status(&app);
    for (name, value) in [
        ("grid", json!(7)),
        ("grid_y", json!(8)),
        ("snap", json!(3)),
        ("snap_y", json!(4)),
        ("show_grid", json!(false)),
        ("snap_enable", json!(false)),
        ("hide_component_origin", json!(true)),
        ("defaults", defaults),
    ] {
        assert_eq!(s[name], value, "{name}");
    }
    assert!(app.apply_drawing_defaults("{}").is_err());
}

#[test]
fn a_new_project_keeps_language_and_user_libraries() {
    let mut app = open("[FIDOCAD]\nLI 0 0 9 9\n");
    app.set_locale("en");
    let stem = app.create_user_library("Mine");
    app.new_doc();
    let s = status(&app);
    assert_eq!((&s["n"], &s["can_undo"]), (&json!(0), &json!(false)));
    assert_eq!(s["sheets"], json!(["Sheet 1"]));
    let tree = parse(&app.library_json());
    assert!(tree.as_array().unwrap().iter().any(|l| l["stem"] == *stem));
}

#[test]
fn user_libraries_are_stored_and_loaded() {
    let mut app = App::new();
    let fcl = "[FIDOLIB Parts]\n{Section}\n[R1 Resistor]\nLI 100 100 110 100\n";
    let stem = app.import_library(fcl, "parts.fcl").unwrap();
    app.create_user_library("Empty");
    let blob = app.user_libraries_blob();
    let mut other = App::new();
    other.load_user_libraries(&blob);
    assert_eq!(other.user_libraries_blob(), blob);
    assert_eq!(
        other.export_library_fcl(&stem),
        app.export_library_fcl(&stem)
    );
    assert!(app.import_library("LI 0 0 1 1", "x.fcl").is_err());
    assert_eq!(app.export_library_fcl("nothing"), "");
}

#[test]
fn a_component_made_of_the_selection_moves_to_another_library() {
    let mut app = open_at_scale("[FIDOCAD]\nLI 10 10 50 10\n");
    assert_eq!(app.create_component_from_selection("project", "Wire"), "");
    app.key("a", true);
    let id = parse(&app.create_component_from_selection("project", "Wire"));
    assert_eq!(id, json!({ "stem": "project", "key": "C01" }));
    let stem = app.create_user_library("Mine");
    let moved = app.move_components(&json!([id]).to_string(), &stem, "");
    assert_eq!(parse(&moved), json!([{ "stem": stem, "key": "C01" }]));
}

#[test]
fn export_options() {
    let app = open("[FIDOCAD]\nLI 0 0 10 10 1\n");
    let plain = app.export_svg("");
    assert!(plain.contains("rgb(0,0,192)"), "{plain}");
    let black = app.export_svg(r#"{ "bw": true }"#);
    assert!(black.contains("rgb(0,0,0)"), "{black}");
    assert_ne!(app.export_svg(r#"{ "margin_lu": 5 }"#), plain);
    let hidden = r#"{ "layers": [{ "show": true }, { "show": false }] }"#;
    assert_ne!(app.export_svg(hidden), plain);
}

#[test]
fn a_component_is_not_placed_inside_itself() {
    let mut app = open_at_scale("[FIDOCAD]\n[FIDOLIB project]\n[C01 A]\nLI 0 0 9 9\n");
    assert!(app.enter_component_edit("project", "C01"));
    assert!(!app.drop_component("project.C01", 200.0, 300.0));
    assert!(!app.paste_selection("[FIDOCAD]\nMC 0 0 0 0 project.C01\n"));
    assert_eq!(status(&app)["n"], 1);
}

#[test]
fn clipboard_is_the_selection_or_the_sheet() {
    let mut app = open_at_scale(TWO_SHEETS);
    let sheet = app.clipboard_fcd();
    assert!(sheet.contains("LI 0 0 9 9") && !sheet.contains("LI 9 0 0 9"));
    app.key("a", true);
    let selection = app.clipboard_fcd();
    assert!(app.paste_selection("not a drawing"), "nothing to say");
    assert_eq!(status(&app)["n"], 1);
    assert!(app.paste_selection(&selection));
    assert_eq!(status(&app)["n"], 2);
}

#[test]
fn unresolved_components() {
    let app = open("[FIDOCAD]\nMC 0 0 0 0 Gone.X\nMC 9 9 0 0 Gone.X\nMC 0 0 0 0 080\n");
    assert_eq!(
        parse(&app.unresolved_components_json()),
        json!([{ "name": "Gone.X", "count": 2 }])
    );
}

#[test]
fn without_the_extension() {
    let mut app = App::new();
    assert_eq!(
        parse(&app.capabilities_json()),
        json!({ "pro": false, "commands": [] })
    );
    assert_eq!(parse(&app.ext_command("x", "{}"))["ok"], false);
}
