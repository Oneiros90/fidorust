//! Files, clipboard and export.

use fidorust_core::fcd::{builtin_libraries, decode_bytes, serialize_clipboard};
use fidorust_core::{serialize_document, Editor, ExportLayerOverlay, Primitive};
use fidorust_gpu::export_svg;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::App;

#[derive(Default, Deserialize)]
#[serde(default)]
struct ExportOptions {
    margin_lu: f32,
    bw: bool,
    layers: Vec<ExportLayerOverlay>,
}

#[wasm_bindgen]
impl App {
    /// Start an empty project. Language, theme and user libraries stay.
    pub fn new_doc(&mut self) {
        let old = std::mem::replace(&mut self.editor, Editor::new(builtin_libraries()));
        self.editor.set_locale(old.locale());
        self.editor.set_canvas_theme(old.canvas_theme());
        self.editor
            .load_user_libraries(old.libs().user_libraries().cloned().collect());
    }

    pub fn load_fcd(&mut self, text: &str) -> Result<(), String> {
        self.editor.load_text(text).map_err(|e| e.to_string())?;
        self.fit();
        Ok(())
    }

    pub fn load_fcd_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.load_fcd(&decode_bytes(bytes))
    }

    /// Add the sheets of another file, with its layers, common nodes and project library.
    /// Returns the first new sheet.
    pub fn import_fcd(&mut self, text: &str) -> Result<usize, String> {
        let first = self.editor.import_fcd_sheets(text);
        let first = first.map_err(|e| e.to_string())?;
        self.fit();
        Ok(first)
    }

    pub fn import_fcd_bytes(&mut self, bytes: &[u8]) -> Result<usize, String> {
        self.import_fcd(&decode_bytes(bytes))
    }

    pub fn save_fcd(&self) -> String {
        serialize_document(self.editor.persistent_doc(), Some(self.editor.libs()))
    }

    /// Language of the names given to new sheets.
    pub fn set_locale(&mut self, locale: &str) {
        self.editor.set_locale(locale);
    }

    /// The selection, or the whole sheet when nothing is selected.
    pub fn clipboard_fcd(&self) -> String {
        let selected: Vec<Primitive> = self.editor.selected_primitives().cloned().collect();
        if selected.is_empty() {
            let sheet = self.editor.isolate_active_sheet_doc();
            serialize_document(&sheet, Some(self.editor.libs()))
        } else {
            serialize_clipboard(&selected)
        }
    }

    /// Text that is not a drawing is ignored. Returns `false` when some of it cannot go inside the
    /// component being edited.
    pub fn paste_selection(&mut self, text: &str) -> bool {
        self.editor.paste_primitives(text).unwrap_or(true)
    }

    /// The sheet as SVG. Options: `{ margin_lu, bw, layers: [{ show, invert, color }] }`. What is
    /// missing or wrong is as on the canvas.
    pub fn export_svg(&self, options_json: &str) -> String {
        let options: ExportOptions = serde_json::from_str(options_json).unwrap_or_default();
        let doc = self.editor.doc();
        let mut layers = doc.layers.clone();
        layers.apply_export_overlay(options.bw, &options.layers);
        export_svg(
            &doc.primitives,
            &layers,
            self.editor.libs(),
            options.margin_lu,
            &doc.defaults,
        )
    }
}
