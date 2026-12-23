//! Sheets of the project, by index.

use wasm_bindgen::prelude::*;

use crate::App;

#[wasm_bindgen]
impl App {
    /// Show another sheet on a pane.
    pub fn set_pane_sheet(&mut self, pane: usize, sheet: usize) {
        let before = self.editor.pane_sheet_index(pane);
        self.editor.set_pane_sheet(pane, sheet);
        if self.editor.pane_sheet_index(pane) != before {
            self.fit_pane(pane);
        }
    }

    /// Add an empty sheet and show it on `pane`, which gets the focus. Returns its index.
    pub fn add_sheet_on(&mut self, pane: usize) -> usize {
        let index = self.editor.add_sheet_on(pane);
        self.editor.set_active_pane(pane);
        self.fit();
        index
    }

    /// Like [`Self::add_sheet_on`], with a copy of a sheet. `undefined` when it cannot be made.
    pub fn duplicate_sheet_on(&mut self, pane: usize, index: usize) -> Option<usize> {
        let copy = self.editor.duplicate_sheet_on(pane, index)?;
        self.fit();
        Some(copy)
    }

    pub fn rename_sheet(&mut self, index: usize, name: &str) -> bool {
        self.editor.rename_sheet(index, name)
    }

    pub fn delete_sheet(&mut self, index: usize) -> bool {
        self.editor.delete_sheet(index)
    }

    pub fn reorder_sheets(&mut self, from: usize, to: usize) -> bool {
        self.editor.reorder_sheets(from, to)
    }

    pub fn sheet_is_empty(&self, index: usize) -> bool {
        self.editor.sheet_is_empty(index)
    }
}
