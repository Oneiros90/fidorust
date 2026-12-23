//! WASM façade: JSON glue around `fidorust-core::Editor` and the GPU backend.

mod components;
mod export;
mod json;
mod layers;
mod render_backend;
mod tessellate;

use fidorust_core::parse::builtin_libraries;
use fidorust_core::properties::{
    PropField, PropFieldKind, PropFieldValue, PropFormField, PropPatch,
};
use fidorust_core::serialize::{
    serialize_clipboard, serialize_document, serialize_document_with_policy, SaveLibraryPolicy,
};
use fidorust_core::{Editor, EditorError, Point, Tool};
use render_backend::Backend;
use std::str::FromStr;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use json::{dblclick_json, text_edit_json, to_json, StatusDto};

pub(crate) fn to_js(err: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&err.to_string())
}

#[allow(dead_code)]
fn screen_world(ed: &Editor, sx: f32, sy: f32) -> (f64, f64, Point) {
    screen_world_pane(ed, ed.active_pane(), sx, sy)
}

fn screen_world_pane(ed: &Editor, pane: usize, sx: f32, sy: f32) -> (f64, f64, Point) {
    let (x, y) = ed.screen_to_world_xy_pane(pane, sx, sy);
    (x, y, Point::new(x.round() as i32, y.round() as i32))
}

#[wasm_bindgen]
pub struct App {
    pub(crate) editor: Editor,
    backend: Backend,
    pub(crate) width: f32,
    pub(crate) height: f32,
    sizes: [(f32, f32); 2],
    #[allow(dead_code)]
    locale: String,
    theme: String,
    skip_draw: bool,
}

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new() -> App {
        fidorust_gpu::font::install_hit_hooks();
        App {
            editor: Editor::new(builtin_libraries()),
            backend: Backend::new(),
            width: 800.0,
            height: 600.0,
            sizes: [(800.0, 600.0), (800.0, 600.0)],
            locale: "it".into(),
            theme: "light".into(),
            skip_draw: false,
        }
    }

    #[wasm_bindgen]
    pub fn attach_canvas(&mut self, canvas: HtmlCanvasElement) -> Result<(), JsValue> {
        self.attach_pane_canvas(0, canvas)
    }

    #[wasm_bindgen]
    pub fn attach_pane_canvas(
        &mut self,
        pane: u32,
        canvas: HtmlCanvasElement,
    ) -> Result<(), JsValue> {
        self.backend.attach_pane_canvas(pane as usize, canvas)?;
        self.backend.apply_theme(&mut self.editor, &self.theme);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn detach_pane_canvas(&mut self, pane: u32) {
        self.backend.detach_pane(pane as usize);
    }

    #[wasm_bindgen]
    pub fn resize(&mut self, w: f32, h: f32) {
        self.resize_pane(0, w, h);
    }

    #[wasm_bindgen]
    pub fn resize_pane(&mut self, pane: u32, w: f32, h: f32) {
        let pane = (pane as usize).min(1);
        let size = (w.max(1.0), h.max(1.0));
        self.sizes[pane] = size;
        if pane == 0 {
            self.width = size.0;
            self.height = size.1;
        }
    }

    #[wasm_bindgen]
    pub fn render(&mut self) {
        if self.skip_draw {
            self.skip_draw = false;
            return;
        }
        let n = if self.editor.split() { 2 } else { 1 };
        for pane in 0..n {
            self.backend.draw_pane(
                pane,
                &self.editor,
                self.sizes[pane],
                self.editor.pane_sheet(pane).show_grid,
            );
        }
    }

    #[wasm_bindgen]
    pub fn load_fcd(&mut self, text: &str) -> Result<(), JsValue> {
        self.editor.load_text(text).map_err(to_js)?;
        self.editor.fit_view(self.width, self.height);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn load_fcd_bytes(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let text = fidorust_core::parse::decode_bytes(bytes);
        self.load_fcd(&text)
    }

    /// Append sheets and project-library components from another FCD into the current project.
    #[wasm_bindgen]
    pub fn import_fcd(&mut self, text: &str) -> Result<u32, JsValue> {
        let idx = self.editor.import_fcd_sheets(text).map_err(to_js)?;
        self.fit_pane(self.editor.active_pane() as u32);
        Ok(idx as u32)
    }

    #[wasm_bindgen]
    pub fn import_fcd_bytes(&mut self, bytes: &[u8]) -> Result<u32, JsValue> {
        let text = fidorust_core::parse::decode_bytes(bytes);
        self.import_fcd(&text)
    }

    #[wasm_bindgen]
    pub fn save_fcd(&self) -> String {
        serialize_document(self.editor.persistent_doc(), Some(self.editor.libs()))
    }

    #[wasm_bindgen]
    pub fn save_fcd_with_policy(&self, policy: &str) -> String {
        serialize_document_with_policy(
            self.editor.persistent_doc(),
            self.editor.libs(),
            SaveLibraryPolicy::from_str(policy).unwrap_or_default(),
        )
    }

    /// Fold or explode user-library components in the open document.
    pub fn apply_save_library_policy(&mut self, policy: &str) {
        let policy = SaveLibraryPolicy::from_str(policy).unwrap_or_default();
        self.editor.apply_save_library_policy(policy);
    }

    /// Point equivalent user-library refs at the project copy before a portable save.
    pub fn canonicalize_project_component_refs(&mut self) {
        self.editor.canonicalize_project_component_refs();
    }

    #[wasm_bindgen]
    pub fn uses_user_library_components(&self) -> bool {
        self.editor.uses_user_library_components()
    }

    #[wasm_bindgen]
    pub fn clipboard_fcd(&self) -> String {
        let prims: Vec<_> = self
            .editor
            .selected()
            .iter()
            .filter_map(|&i| self.editor.doc().primitives.get(i).cloned())
            .collect();
        if prims.is_empty() {
            serialize_document(
                &self.editor.isolate_active_sheet_doc(),
                Some(self.editor.libs()),
            )
        } else {
            serialize_clipboard(&prims)
        }
    }

    /// A click on `pane` gives it the focus. Returns the pane in focus.
    fn click_pane(&mut self, pane: u32) -> usize {
        self.editor.focus_pane(pane as usize);
        self.editor.active_pane()
    }

    /// Menus, keyboard and status refer to the sheet of the pane in focus. Moving, scrolling and
    /// zooming over the other pane do not change it.
    #[wasm_bindgen]
    pub fn focus_pane(&mut self, pane: u32) {
        self.skip_draw = false;
        self.editor.focus_pane(pane as usize);
    }

    #[wasm_bindgen]
    pub fn pointer_down(&mut self, sx: f32, sy: f32, shift: bool, pan: bool) {
        self.pointer_down_on(0, sx, sy, shift, pan);
    }

    #[wasm_bindgen]
    pub fn pointer_down_on(&mut self, pane: u32, sx: f32, sy: f32, shift: bool, pan: bool) {
        self.skip_draw = false;
        let pane = self.click_pane(pane);
        let (x, y, w) = screen_world_pane(&self.editor, pane, sx, sy);
        self.editor.pointer_down_at(x, y, w, (sx, sy), shift, pan);
    }

    #[wasm_bindgen]
    pub fn begin_marquee(&mut self, sx: f32, sy: f32, shift: bool) {
        self.begin_marquee_on(0, sx, sy, shift);
    }

    #[wasm_bindgen]
    pub fn begin_marquee_on(&mut self, pane: u32, sx: f32, sy: f32, shift: bool) {
        self.skip_draw = false;
        self.click_pane(pane);
        self.editor.begin_marquee((sx, sy), shift);
    }

    #[wasm_bindgen]
    pub fn pointer_move(&mut self, sx: f32, sy: f32) {
        self.pointer_move_on(0, sx, sy);
    }

    #[wasm_bindgen]
    pub fn pointer_move_on(&mut self, pane: u32, sx: f32, sy: f32) {
        let hovered = |ed: &Editor| [0, 1].map(|i| ed.pane_hover_index(i));
        let hover0 = hovered(&self.editor);
        let live = self.editor.scene_follows_pointer();
        self.editor.pointer_move_on_pane(pane as usize, (sx, sy));
        self.skip_draw = !live && hover0 == hovered(&self.editor);
    }

    #[wasm_bindgen]
    pub fn pointer_up(&mut self, sx: f32, sy: f32) {
        self.pointer_up_on(0, sx, sy);
    }

    #[wasm_bindgen]
    pub fn pointer_up_on(&mut self, pane: u32, sx: f32, sy: f32) {
        self.skip_draw = false;
        let pane = self.editor.pane_or_first(pane as usize);
        if pane != self.editor.active_pane() {
            // Not pressed here: there is nothing to finish on this pane.
            return;
        }
        let (x, y, w) = screen_world_pane(&self.editor, pane, sx, sy);
        self.editor.pointer_up_at(x, y, w);
    }

    #[wasm_bindgen]
    pub fn dblclick(&mut self, sx: f32, sy: f32) -> String {
        self.dblclick_on(0, sx, sy)
    }

    #[wasm_bindgen]
    pub fn dblclick_on(&mut self, pane: u32, sx: f32, sy: f32) -> String {
        let pane = self.click_pane(pane);
        let (x, y, _) = screen_world_pane(&self.editor, pane, sx, sy);
        let action = self.editor.handle_dblclick_at(x, y);
        dblclick_json(&self.editor, action)
    }

    #[wasm_bindgen]
    pub fn begin_selected_text_edit(&mut self) -> String {
        match self.editor.begin_text_edit_selected() {
            Some(session) => text_edit_json(&self.editor, session),
            None => "null".into(),
        }
    }

    /// Edit the selected text, or the label of the selected component, pad or pin, creating it
    /// when there is none.
    #[wasm_bindgen]
    pub fn begin_label_edit(&mut self) -> String {
        match self.editor.begin_label_edit() {
            Some(session) => text_edit_json(&self.editor, session),
            None => "null".into(),
        }
    }

    /// Draw `text` in place of the text being edited. False when there is none.
    #[wasm_bindgen]
    pub fn set_typed_text(&mut self, text: &str) -> bool {
        self.skip_draw = false;
        self.editor.set_typed_text(text.to_string())
    }

    #[wasm_bindgen]
    pub fn commit_text_edit(&mut self, text: &str) {
        self.editor.commit_text_edit(text.to_string());
    }

    #[wasm_bindgen]
    pub fn cancel_text_edit(&mut self) {
        self.editor.cancel_text_edit();
    }

    #[wasm_bindgen]
    pub fn world_to_screen_json(&self, wx: f32, wy: f32) -> String {
        self.world_to_screen_json_on(self.editor.active_pane() as u32, wx, wy)
    }

    #[wasm_bindgen]
    pub fn world_to_screen_json_on(&self, pane: u32, wx: f32, wy: f32) -> String {
        let pane = (pane as usize).min(1);
        let (x, y) = self.editor.world_to_screen_pane(pane, wx, wy);
        format!(
            "{{\"x\":{x},\"y\":{y},\"zoom\":{}}}",
            self.editor.pane_zoom(pane)
        )
    }

    #[wasm_bindgen]
    pub fn wheel(&mut self, sx: f32, sy: f32, delta: f32) {
        self.wheel_on(0, sx, sy, delta);
    }

    #[wasm_bindgen]
    pub fn wheel_on(&mut self, pane: u32, sx: f32, sy: f32, delta: f32) {
        self.skip_draw = false;
        self.editor
            .with_pane(pane as usize, |ed| ed.wheel_zoom((sx, sy), delta));
    }

    /// Continuous zoom around the pointer (trackpad pinch).
    #[wasm_bindgen]
    pub fn zoom_on(&mut self, pane: u32, sx: f32, sy: f32, factor: f32) {
        self.skip_draw = false;
        self.editor
            .with_pane(pane as usize, |ed| ed.zoom_at((sx, sy), factor));
    }

    /// Shift the view by canvas pixels (trackpad scroll). The sheet slides under a still
    /// pointer, so hover, drafts and drags are updated as if the pointer had moved.
    #[wasm_bindgen]
    pub fn pan_on(&mut self, pane: u32, sx: f32, sy: f32, dx: f32, dy: f32) {
        self.skip_draw = false;
        let pane = pane as usize;
        self.editor.with_pane(pane, |ed| ed.pan_by((dx, dy)));
        self.editor.pointer_move_on_pane(pane, (sx, sy));
    }

    #[wasm_bindgen]
    pub fn fit(&mut self) {
        self.fit_pane(self.editor.active_pane() as u32);
    }

    #[wasm_bindgen]
    pub fn fit_pane(&mut self, pane: u32) {
        let pane = (pane as usize).min(1);
        self.editor.set_active_pane(pane);
        let (w, h) = self.sizes[pane];
        self.editor.fit_view(w, h);
    }

    /// Fit a pane to its current canvas size without moving the active pane.
    #[wasm_bindgen]
    pub fn fit_pane_keeping_active(&mut self, pane: u32) {
        let pane = (pane as usize).min(1);
        let (w, h) = self.sizes[pane];
        self.editor.fit_pane_view(pane, w, h);
    }

    #[wasm_bindgen]
    pub fn key(&mut self, key: &str, meta: bool) -> bool {
        match key {
            "Delete" | "Backspace" => {
                self.editor.delete_selected();
                true
            }
            "Escape" => {
                self.editor.cancel_draft();
                true
            }
            "a" | "A" if meta => {
                self.editor.select_all();
                true
            }
            "z" | "Z" if meta => {
                self.editor.undo();
                true
            }
            "y" | "Y" if meta => {
                self.editor.redo();
                true
            }
            // Plain R, as the menu says: Ctrl+R reloads the page in a browser.
            "r" | "R" if !meta => {
                self.editor.rotate_selected();
                true
            }
            "s" | "S" if !meta => {
                self.editor.mirror_selected();
                true
            }
            "Enter" if meta => true,
            _ => false,
        }
    }

    #[wasm_bindgen]
    pub fn set_tool(&mut self, id: &str) {
        self.editor.set_tool(Tool::from_id(id));
    }

    #[wasm_bindgen]
    pub fn set_layer(&mut self, n: u8) {
        self.editor.set_layer(n);
    }

    #[wasm_bindgen]
    pub fn set_pcb_mode(&mut self, on: bool) {
        self.editor.set_pcb_mode(on);
    }

    #[wasm_bindgen]
    pub fn set_grid(&mut self, x: i32, y: i32) {
        self.editor.set_grid(x, y);
    }

    #[wasm_bindgen]
    pub fn set_snap(&mut self, x: i32, y: i32) {
        self.editor.set_snap(x, y);
    }

    /// Snap as if the pitch were 1 while `on` (Alt). Returns whether the scene must be redrawn.
    #[wasm_bindgen]
    pub fn set_snap_bypass(&mut self, on: bool) -> bool {
        let changed = self.editor.set_snap_bypass(on);
        if changed {
            self.skip_draw = false;
        }
        changed
    }

    /// Show the lines of every label while `on` (Alt). Returns whether the scene must be redrawn.
    #[wasm_bindgen]
    pub fn set_show_label_lines(&mut self, on: bool) -> bool {
        let changed = self.editor.set_show_label_lines(on);
        if changed {
            self.skip_draw = false;
        }
        changed
    }

    #[wasm_bindgen]
    pub fn set_snap_enable(&mut self, on: bool) {
        self.editor.set_snap_enable(on);
    }

    #[wasm_bindgen]
    pub fn set_hide_component_origin(&mut self, on: bool) {
        self.editor.set_hide_component_origin(on);
    }

    #[wasm_bindgen]
    pub fn set_show_grid(&mut self, on: bool) {
        self.editor.set_show_grid(on);
    }

    #[wasm_bindgen]
    pub fn apply_project_settings(&mut self, json: &str) -> Result<(), JsValue> {
        let s: fidorust_core::ProjectSettings = serde_json::from_str(json).map_err(to_js)?;
        self.editor.apply_project_settings(s);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn apply_drawing_defaults(&mut self, json: &str) -> Result<(), JsValue> {
        #[derive(serde::Deserialize)]
        struct DrawingDefaultsIn {
            hide_component_origin: bool,
            defaults: fidorust_core::PrimitiveDefaults,
        }
        let s: DrawingDefaultsIn = serde_json::from_str(json).map_err(to_js)?;
        self.editor
            .apply_drawing_defaults(s.hide_component_origin, s.defaults);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn apply_sheet_settings(&mut self, json: &str) -> Result<(), JsValue> {
        let s: fidorust_core::ProjectSettings = serde_json::from_str(json).map_err(to_js)?;
        self.editor.apply_sheet_settings(s);
        Ok(())
    }

    #[wasm_bindgen]
    pub fn set_filled(&mut self, on: bool) {
        self.editor.set_filled(on);
    }

    #[wasm_bindgen]
    pub fn set_track_width(&mut self, w: i32) {
        self.editor.set_track_width(w);
    }

    #[wasm_bindgen]
    pub fn register_font(&mut self, name: &str, data: &[u8]) -> bool {
        fidorust_gpu::font::register_font(name, data)
    }

    /// TTF/OTF bytes for a family. Courier Prime is always the bundled face.
    #[wasm_bindgen]
    pub fn font_file_bytes(&self, name: &str) -> Vec<u8> {
        fidorust_gpu::font::font_file_bytes(name)
    }

    #[wasm_bindgen]
    pub fn registered_fonts_json(&self) -> String {
        to_json(&fidorust_gpu::font::registered_families(), "[]")
    }

    #[wasm_bindgen]
    pub fn selection_props_form_json(&self) -> String {
        let mut fields = self.editor.selection_props_form();
        patch_font_face_choices(&mut fields);
        to_json(&fields, "[]")
    }

    #[wasm_bindgen]
    pub fn apply_selection_props(&mut self, patch_json: &str) -> Result<(), JsValue> {
        let patch: PropPatch = serde_json::from_str(patch_json)
            .map_err(|e| to_js(EditorError::InvalidPatch(e.to_string())))?;
        self.editor
            .apply_selection_props_patch(&patch)
            .map_err(to_js)?;
        Ok(())
    }

    #[wasm_bindgen]
    pub fn pointer_right(&mut self, sx: f32, sy: f32) -> bool {
        self.pointer_right_on(0, sx, sy)
    }

    #[wasm_bindgen]
    pub fn pointer_right_on(&mut self, pane: u32, sx: f32, sy: f32) -> bool {
        let pane = self.click_pane(pane);
        let w = {
            let (x, y, _) = screen_world_pane(&self.editor, pane, sx, sy);
            Point::new(x.round() as i32, y.round() as i32)
        };
        self.editor.right_click(w)
    }

    #[wasm_bindgen]
    pub fn prepare_context_menu(&mut self, sx: f32, sy: f32) {
        self.prepare_context_menu_on(0, sx, sy);
    }

    #[wasm_bindgen]
    pub fn prepare_context_menu_on(&mut self, pane: u32, sx: f32, sy: f32) {
        let pane = self.click_pane(pane);
        let (x, y, _) = screen_world_pane(&self.editor, pane, sx, sy);
        self.editor.prepare_context_menu_at(x, y);
    }

    #[wasm_bindgen]
    pub fn invert_selection(&mut self) {
        self.editor.invert_selection();
    }

    /// Select every instance of the selected component, or every primitive
    /// of the selected type. False when the selection mixes them.
    #[wasm_bindgen]
    pub fn select_same(&mut self) -> bool {
        self.editor.select_same()
    }

    #[wasm_bindgen]
    pub fn paste_selection(&mut self, text: &str) {
        let _ = self.editor.paste_primitives(text);
    }

    #[wasm_bindgen]
    pub fn duplicate_selection(&mut self) {
        self.editor.duplicate_selection();
    }

    #[wasm_bindgen]
    pub fn set_move_duplicate(&mut self, on: bool) {
        self.editor.set_move_duplicate(on);
    }

    #[wasm_bindgen]
    pub fn stamp_drag_copy(&mut self) -> bool {
        self.editor.stamp_drag_copy()
    }

    #[wasm_bindgen]
    pub fn clear_hover(&mut self) {
        self.skip_draw = false;
        self.editor.clear_hover();
    }

    #[wasm_bindgen]
    pub fn set_pending_text(&mut self, text: &str) {
        self.editor.set_pending_text(text.to_string());
        if !self.editor.selected().is_empty() {
            self.editor.replace_selected_text(text.to_string());
        }
    }

    #[wasm_bindgen]
    pub fn undo(&mut self) {
        self.editor.undo();
    }

    #[wasm_bindgen]
    pub fn redo(&mut self) {
        self.editor.redo();
    }

    #[wasm_bindgen]
    pub fn rotate(&mut self) {
        self.editor.rotate_selected();
    }

    #[wasm_bindgen]
    pub fn mirror(&mut self) {
        self.editor.mirror_selected();
    }

    #[wasm_bindgen]
    pub fn set_view(&mut self, zoom: f32, pan_x: f32, pan_y: f32) {
        self.editor.set_view(zoom, (pan_x, pan_y));
    }

    #[wasm_bindgen]
    pub fn set_pane_view(&mut self, pane: u32, zoom: f32, pan_x: f32, pan_y: f32) {
        self.editor
            .set_pane_view(pane as usize, zoom, (pan_x, pan_y));
    }

    #[wasm_bindgen]
    pub fn new_doc(&mut self) {
        let blob = crate::components::user_libraries_blob(self);
        self.editor = Editor::new(builtin_libraries());
        self.editor.set_locale(&self.locale);
        crate::components::load_user_libraries(self, &blob);
        self.backend.apply_theme(&mut self.editor, &self.theme);
    }

    #[wasm_bindgen]
    pub fn set_locale(&mut self, loc: &str) {
        self.locale = loc.to_string();
        self.editor.set_locale(loc);
    }

    #[wasm_bindgen]
    pub fn set_split(&mut self, on: bool) {
        self.editor.set_split(on);
    }

    #[wasm_bindgen]
    pub fn set_pane_sheet(&mut self, pane: u32, sheet: u32) {
        let pane_i = pane as usize;
        let prev = self.editor.pane_sheet_index(pane_i);
        self.editor.set_pane_sheet(pane_i, sheet as usize);
        if prev != self.editor.pane_sheet_index(pane_i) {
            self.fit_pane_keeping_active(pane);
        }
    }

    #[wasm_bindgen]
    pub fn add_sheet(&mut self) -> u32 {
        self.add_sheet_on(self.editor.active_pane() as u32)
    }

    #[wasm_bindgen]
    pub fn add_sheet_on(&mut self, pane: u32) -> u32 {
        let idx = self.editor.add_sheet_on(pane as usize) as u32;
        self.fit_pane(pane);
        idx
    }

    #[wasm_bindgen]
    pub fn duplicate_sheet(&mut self, index: u32) -> i32 {
        self.duplicate_sheet_on(self.editor.active_pane() as u32, index)
    }

    #[wasm_bindgen]
    pub fn duplicate_sheet_on(&mut self, pane: u32, index: u32) -> i32 {
        match self
            .editor
            .duplicate_sheet_on(pane as usize, index as usize)
        {
            Some(i) => {
                self.fit_pane(pane);
                i as i32
            }
            None => -1,
        }
    }

    #[wasm_bindgen]
    pub fn rename_sheet(&mut self, index: u32, name: &str) -> bool {
        self.editor.rename_sheet(index as usize, name)
    }

    #[wasm_bindgen]
    pub fn delete_sheet(&mut self, index: u32) -> bool {
        self.editor.delete_sheet(index as usize)
    }

    #[wasm_bindgen]
    pub fn reorder_sheets(&mut self, from: u32, to: u32) -> bool {
        self.editor.reorder_sheets(from as usize, to as usize)
    }

    #[wasm_bindgen]
    pub fn sheet_is_empty(&self, index: u32) -> bool {
        self.editor.sheet_is_empty(index as usize)
    }

    #[wasm_bindgen]
    pub fn set_theme(&mut self, theme: &str) {
        self.theme = theme.to_string();
        self.backend.apply_theme(&mut self.editor, &self.theme);
    }

    /// JSON in, JSON out. Unknown names return `{"ok":false,"error":...}`.
    #[wasm_bindgen]
    pub fn ext_command(&mut self, name: &str, payload: &str) -> String {
        match fidorust_core::ext::dispatch(&mut self.editor, name, payload) {
            Ok(body) => body,
            Err(err) => to_json(&serde_json::json!({ "ok": false, "error": err }), "{}"),
        }
    }

    #[wasm_bindgen]
    pub fn capabilities_json(&self) -> String {
        fidorust_core::ext::capabilities()
    }

    #[wasm_bindgen]
    pub fn status_json(&self) -> String {
        to_json(&StatusDto::from_editor(&self.editor), "{}")
    }

    #[wasm_bindgen]
    pub fn selection_props_json(&self) -> String {
        if let Some(&i) = self.editor.selected().first() {
            if let Some(p) = self.editor.doc().primitives.get(i) {
                return to_json(p, "null");
            }
        }
        "null".into()
    }

    /// `opts_json` is `{ margin_lu, bw, layers: [{ show, color }] }`. Empty / invalid JSON uses document layers.
    #[wasm_bindgen]
    pub fn export_svg(&self, opts_json: &str) -> String {
        crate::export::export_svg(self, opts_json)
    }

    #[wasm_bindgen]
    pub fn set_layer_show(&mut self, n: u8, show: bool) {
        crate::layers::set_layer_show(self, n, show);
    }

    #[wasm_bindgen]
    pub fn set_layer_name(&mut self, n: u8, name: &str) {
        crate::layers::set_layer_name(self, n, name);
    }

    #[wasm_bindgen]
    pub fn set_layer_color(&mut self, n: u8, r: u8, g: u8, b: u8, a: u8) {
        crate::layers::set_layer_color(self, n, r, g, b, a);
    }

    #[wasm_bindgen]
    pub fn add_layer(&mut self) {
        crate::layers::add_layer(self);
    }

    /// `mode` is `"objects"` (delete primitives) or `"move"` (relocate to `move_to`).
    #[wasm_bindgen]
    pub fn delete_layer(&mut self, n: u8, mode: &str, move_to: u8) {
        crate::layers::delete_layer(self, n, mode, move_to);
    }

    #[wasm_bindgen]
    pub fn reorder_layer(&mut self, from: u8, to: u8) {
        crate::layers::reorder_layer(self, from, to);
    }

    #[wasm_bindgen]
    pub fn layer_object_count(&self, n: u8) -> u32 {
        crate::layers::layer_object_count(self, n)
    }

    #[wasm_bindgen]
    pub fn layers_json(&self) -> String {
        crate::layers::layers_json(self)
    }

    #[wasm_bindgen]
    pub fn set_pending_component(&mut self, name: &str) {
        crate::components::set_pending_component(self, name);
    }

    #[wasm_bindgen]
    pub fn place_component_at(&mut self, name: &str, sx: f32, sy: f32) {
        crate::components::place_component_at(self, name, sx, sy);
    }

    #[wasm_bindgen]
    pub fn split_selected_components(&mut self) {
        crate::components::split_selected_components(self);
    }

    #[wasm_bindgen]
    pub fn toggle_common_nodes(&mut self) {
        self.editor.toggle_common_nodes_for_selection();
    }

    #[wasm_bindgen]
    pub fn component_preview_svg(&self, name: &str) -> String {
        crate::components::component_preview_svg(self, name)
    }

    #[wasm_bindgen]
    pub fn component_cursor_json(&self, name: &str) -> String {
        crate::components::component_cursor_json(self, name)
    }

    #[wasm_bindgen]
    pub fn unresolved_components_json(&self) -> String {
        crate::components::unresolved_components_json(self)
    }

    #[wasm_bindgen]
    pub fn library_json(&self) -> String {
        crate::components::library_json(self)
    }

    #[wasm_bindgen]
    pub fn user_libraries_json(&self) -> String {
        crate::components::user_libraries_json(self)
    }

    #[wasm_bindgen]
    pub fn create_component_from_selection(&mut self, target: &str, display_name: &str) -> String {
        crate::components::create_component_from_selection(self, target, display_name)
    }

    #[wasm_bindgen]
    pub fn enter_component_edit(&mut self, stem: &str, key: &str) -> bool {
        crate::components::enter_component_edit(self, stem, key)
    }

    #[wasm_bindgen]
    pub fn edit_selected_component(&mut self) -> bool {
        crate::components::edit_selected_component(self)
    }

    #[wasm_bindgen]
    pub fn save_component_edit(&mut self) -> bool {
        crate::components::save_component_edit(self)
    }

    #[wasm_bindgen]
    pub fn local_component_uses_nonzero_layers(&self, stem: &str, key: &str) -> bool {
        crate::components::local_component_uses_nonzero_layers(self, stem, key)
    }

    #[wasm_bindgen]
    pub fn editing_local_component_uses_nonzero_layers(&self) -> bool {
        crate::components::editing_local_component_uses_nonzero_layers(self)
    }

    #[wasm_bindgen]
    pub fn cancel_component_edit(&mut self) -> bool {
        crate::components::cancel_component_edit(self)
    }

    #[wasm_bindgen]
    pub fn rename_component(&mut self, stem: &str, key: &str, name: &str) -> bool {
        crate::components::rename_component(self, stem, key, name)
    }

    #[wasm_bindgen]
    pub fn rename_component_key(&mut self, stem: &str, key: &str, new_key: &str) -> bool {
        crate::components::rename_component_key(self, stem, key, new_key)
    }

    #[wasm_bindgen]
    pub fn delete_component(&mut self, stem: &str, key: &str) -> bool {
        crate::components::delete_component(self, stem, key)
    }

    /// Move components, given as `[{ stem, key }]`, into a section of a library (empty: outside
    /// every section). Returns where the moved ones are now, in the same form.
    #[wasm_bindgen]
    pub fn move_components(&mut self, items_json: &str, dest_stem: &str, section: &str) -> String {
        crate::components::move_components(self, items_json, dest_stem, section)
    }

    /// Add a section to the project library. Returns its name, empty when it cannot be added.
    #[wasm_bindgen]
    pub fn create_section(&mut self, name: &str) -> String {
        self.editor.create_section(name).unwrap_or_default()
    }

    #[wasm_bindgen]
    pub fn rename_section(&mut self, name: &str, new_name: &str) -> bool {
        self.editor.rename_section(name, new_name)
    }

    /// Remove a section; its components stay in the project library.
    #[wasm_bindgen]
    pub fn delete_section(&mut self, name: &str) -> bool {
        self.editor.delete_section(name)
    }

    #[wasm_bindgen]
    pub fn load_user_libraries(&mut self, json: &str) {
        crate::components::load_user_libraries(self, json);
    }

    #[wasm_bindgen]
    pub fn user_libraries_blob(&self) -> String {
        crate::components::user_libraries_blob(self)
    }

    #[wasm_bindgen]
    pub fn create_user_library(&mut self, title: &str) -> String {
        crate::components::create_user_library(self, title)
    }

    #[wasm_bindgen]
    pub fn import_library(&mut self, text: &str, filename: &str) -> Result<String, JsValue> {
        crate::components::import_library(self, text, filename)
    }

    #[wasm_bindgen]
    pub fn rename_library(&mut self, stem: &str, title: &str) -> String {
        crate::components::rename_library(self, stem, title)
    }

    #[wasm_bindgen]
    pub fn export_library_fcl(&self, stem: &str) -> String {
        crate::components::export_library_fcl(self, stem)
    }

    #[wasm_bindgen]
    pub fn clear_project_library(&mut self) -> bool {
        crate::components::clear_project_library(self)
    }

    #[wasm_bindgen]
    pub fn remove_user_library(&mut self, stem: &str) -> bool {
        crate::components::remove_user_library(self, stem)
    }
}

fn patch_font_face_choices(fields: &mut [PropFormField]) {
    let mut options = fidorust_gpu::font::registered_families();
    for f in fields.iter_mut() {
        if f.id != PropField::FontFace {
            continue;
        }
        if let PropFieldValue::String { value } = &f.value {
            if !value.is_empty() && !options.iter().any(|o| o.eq_ignore_ascii_case(value)) {
                options.push(value.clone());
            }
        }
        f.kind = PropFieldKind::Choice {
            options: options.clone(),
        };
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
