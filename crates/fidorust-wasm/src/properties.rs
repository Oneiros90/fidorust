//! Properties of the selection, and settings of the sheet and of the project.

use fidorust_core::properties::{PropField, PropFieldKind, PropFieldValue, PropFormField};
use fidorust_core::{GridSettings, PrimitiveDefaults, PropPatch};
use fidorust_gpu::font::registered_families;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::{to_json, App};

fn from_json<T: DeserializeOwned>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

#[wasm_bindgen]
impl App {
    /// The fields shared by the selected primitives.
    pub fn selection_props_form_json(&self) -> String {
        let mut fields = self.editor.selection_props_form();
        for field in fields.iter_mut().filter(|f| f.id == PropField::FontFace) {
            field.kind = PropFieldKind::Choice {
                options: font_choices(field),
            };
        }
        to_json(&fields)
    }

    pub fn apply_selection_props(&mut self, patch_json: &str) -> Result<(), String> {
        let patch: PropPatch = from_json(patch_json)?;
        self.editor.apply_selection_props_patch(&patch);
        Ok(())
    }

    pub fn set_grid(&mut self, x: i32, y: i32) {
        self.editor.set_grid(x, y);
    }

    pub fn set_show_grid(&mut self, on: bool) {
        self.editor.set_show_grid(on);
    }

    pub fn set_snap(&mut self, x: i32, y: i32) {
        self.editor.set_snap(x, y);
    }

    pub fn set_snap_enable(&mut self, on: bool) {
        self.editor.set_snap_enable(on);
    }

    pub fn apply_sheet_settings(&mut self, json: &str) -> Result<(), String> {
        let settings: GridSettings = from_json(json)?;
        self.editor.apply_sheet_settings(settings);
        Ok(())
    }

    pub fn set_hide_component_origin(&mut self, on: bool) {
        self.editor.set_hide_component_origin(on);
    }

    pub fn apply_drawing_defaults(&mut self, json: &str) -> Result<(), String> {
        #[derive(Deserialize)]
        struct DrawingDefaults {
            hide_component_origin: bool,
            defaults: PrimitiveDefaults,
        }
        let new: DrawingDefaults = from_json(json)?;
        self.editor
            .apply_drawing_defaults(new.hide_component_origin, new.defaults);
        Ok(())
    }
}

/// The fonts available, and the one in use even if it is not.
fn font_choices(field: &PropFormField) -> Vec<String> {
    let mut options = registered_families();
    if let PropFieldValue::String { value } = &field.value {
        if !value.is_empty() && !options.iter().any(|o| o.eq_ignore_ascii_case(value)) {
            options.push(value.clone());
        }
    }
    options
}
