//! The editor and its canvases for the UI. Numbers, strings and JSON go in and out: the UI never
//! sees the primitives.

mod canvas;
mod components;
mod document;
mod editing;
mod layers;
mod libraries;
mod pointer;
mod properties;
mod sheets;
mod status;
mod text;

use fidorust_core::fcd::builtin_libraries;
use fidorust_core::Editor;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use canvas::Canvases;

#[wasm_bindgen]
pub struct App {
    editor: Editor,
    canvases: Canvases,
}

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new() -> App {
        fidorust_gpu::font::install_hit_hooks();
        App {
            editor: Editor::new(builtin_libraries()),
            canvases: Canvases::default(),
        }
    }

    /// Run a command of the optional extension, with JSON in and out. A command that fails, or
    /// that does not exist, returns `{"ok":false,"error":…}`.
    pub fn ext_command(&mut self, name: &str, payload: &str) -> String {
        fidorust_core::ext::dispatch(&mut self.editor, name, payload)
            .unwrap_or_else(|error| to_json(&serde_json::json!({ "ok": false, "error": error })))
    }

    pub fn capabilities_json(&self) -> String {
        fidorust_core::ext::capabilities()
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

fn to_json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("plain data")
}
