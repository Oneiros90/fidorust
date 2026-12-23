//! Layers of the project, by index.

use wasm_bindgen::prelude::*;

use crate::{to_json, App};

#[wasm_bindgen]
impl App {
    pub fn layers_json(&self) -> String {
        to_json(&self.editor.doc().layers)
    }

    /// Layer of what is drawn from now on, and of the selection.
    pub fn set_layer(&mut self, n: u8) {
        self.editor.set_layer(n);
    }

    pub fn set_layer_show(&mut self, n: usize, show: bool) {
        self.editor.set_layer_show(n, show);
    }

    pub fn set_layer_name(&mut self, n: usize, name: &str) {
        self.editor.set_layer_name(n, name.to_string());
    }

    pub fn set_layer_color(&mut self, n: usize, r: u8, g: u8, b: u8, a: u8) {
        self.editor.set_layer_color(n, [r, g, b, a]);
    }

    pub fn add_layer(&mut self) {
        self.editor.add_layer();
    }

    /// What is on the layer moves to `move_to`, or is deleted without one.
    pub fn delete_layer(&mut self, n: usize, move_to: Option<usize>) {
        self.editor.delete_layer(n, move_to);
    }

    pub fn reorder_layer(&mut self, from: usize, to: usize) {
        self.editor.reorder_layer(from, to);
    }

    /// Number of primitives on the layer, on every sheet.
    pub fn layer_object_count(&self, n: usize) -> usize {
        self.editor.layer_object_count(n)
    }
}
