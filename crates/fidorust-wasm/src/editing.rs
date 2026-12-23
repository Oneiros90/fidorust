//! Tools, selection and undo.

use fidorust_core::Tool;
use wasm_bindgen::prelude::*;

use crate::App;

#[wasm_bindgen]
impl App {
    /// Returns whether the key means something to the editor.
    pub fn key(&mut self, key: &str, meta: bool) -> bool {
        let ed = &mut self.editor;
        match key {
            "Delete" | "Backspace" => ed.delete_selected(),
            "Escape" => ed.cancel_draft(),
            "a" | "A" if meta => ed.select_all(),
            "z" | "Z" if meta => ed.undo(),
            "y" | "Y" if meta => ed.redo(),
            // Plain R, as the menu says: Ctrl+R reloads the page in a browser.
            "r" | "R" if !meta => ed.rotate_selected(),
            "s" | "S" if !meta => ed.mirror_selected(),
            "Enter" if meta => {}
            _ => return false,
        }
        true
    }

    pub fn set_tool(&mut self, id: &str) {
        self.editor.set_tool(Tool::from_id(id));
    }

    pub fn undo(&mut self) {
        self.editor.undo();
    }

    pub fn redo(&mut self) {
        self.editor.redo();
    }

    pub fn rotate(&mut self) {
        self.editor.rotate_selected();
    }

    pub fn mirror(&mut self) {
        self.editor.mirror_selected();
    }

    pub fn invert_selection(&mut self) {
        self.editor.invert_selection();
    }

    /// Select every instance of the selected component, or every primitive of the selected type.
    /// False when the selection mixes them.
    pub fn select_same(&mut self) -> bool {
        self.editor.select_same()
    }

    /// Attach to the pointer copies of the selection.
    pub fn duplicate_selection(&mut self) {
        self.editor.duplicate_selection();
    }

    pub fn toggle_common_nodes(&mut self) {
        self.editor.toggle_common_nodes_for_selection();
    }
}
