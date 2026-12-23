//! Texts and labels edited in place, and the fonts they are drawn with.

use wasm_bindgen::prelude::*;

use crate::{to_json, App};

#[wasm_bindgen]
impl App {
    /// Edit the selected text, or the label of the selected component, pad or pin, creating it
    /// when there is none. Returns `null` when the selection is not one of these.
    pub fn begin_label_edit(&mut self) -> String {
        to_json(&self.editor.begin_label_edit())
    }

    /// Draw `text` in place of the text being edited. False when there is none.
    pub fn set_typed_text(&mut self, text: &str) -> bool {
        self.editor.set_typed_text(text.to_string())
    }

    pub fn commit_text_edit(&mut self, text: &str) {
        self.editor.commit_text_edit(text.to_string());
    }

    pub fn cancel_text_edit(&mut self) {
        self.editor.cancel_text_edit();
    }

    /// What the Text tool writes. The selected texts change to it too.
    pub fn set_pending_text(&mut self, text: &str) {
        self.editor.set_pending_text(text.to_string());
    }

    /// Returns `false` if the font is not monospace.
    pub fn register_font(&self, name: &str, data: &[u8]) -> bool {
        fidorust_gpu::font::register_font(name, data)
    }

    /// Font file for `name`: the bundled one for Courier Prime, nothing for unknown fonts.
    pub fn font_file_bytes(&self, name: &str) -> Vec<u8> {
        fidorust_gpu::font::font_file_bytes(name)
    }
}
