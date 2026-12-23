//! Components: placing, creating and changing them.

use fidorust_core::library::expand_component;
use fidorust_core::{Transform, COMPONENT_ORIGIN};
use fidorust_gpu::{cursor_svg, tessellate_primitives, thumb_svg, Scene};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::{to_json, App};

/// Pixels.
const PREVIEW_SIZE: f32 = 40.0;

/// A component definition: the library it is in and its key there.
#[derive(Serialize, Deserialize)]
struct ComponentId {
    stem: String,
    key: String,
}

impl From<(String, String)> for ComponentId {
    fn from((stem, key): (String, String)) -> Self {
        Self { stem, key }
    }
}

impl App {
    /// Artwork of a component, empty when no library has it.
    fn component_scene(&self, name: &str) -> Scene {
        let libs = self.editor.libs();
        let Some((_, def)) = libs.lookup(name) else {
            return Scene::default();
        };
        let artwork = expand_component(def, Transform::at(COMPONENT_ORIGIN), libs);
        tessellate_primitives(&artwork, &self.editor.doc().layers)
    }
}

#[wasm_bindgen]
impl App {
    pub fn component_preview_svg(&self, name: &str) -> String {
        thumb_svg(&self.component_scene(name), PREVIEW_SIZE)
    }

    /// `{ svg, ox, oy, w, h }` in LU: what follows the pointer, which is at `(ox, oy)`.
    pub fn component_cursor_json(&self, name: &str) -> String {
        to_json(&cursor_svg(&self.component_scene(name), COMPONENT_ORIGIN))
    }

    /// `[{ name, count }]` of the components that no library has.
    pub fn unresolved_components_json(&self) -> String {
        #[derive(Serialize)]
        struct Unresolved {
            name: String,
            count: usize,
        }
        let components = self.editor.unresolved_components().into_iter();
        let components = components.map(|(name, count)| Unresolved { name, count });
        to_json(&components.collect::<Vec<_>>())
    }

    /// Take a component from the libraries, to be placed with a click. One that cannot go inside
    /// the component being edited is not taken.
    pub fn pick_component(&mut self, name: &str) {
        self.editor.pick_component(name);
        self.editor.clear_hover();
    }

    /// Place a component dragged from the libraries on the pane in focus. Returns `false` when it
    /// cannot go inside the component being edited.
    pub fn drop_component(&mut self, name: &str, sx: f32, sy: f32) -> bool {
        let at = self.editor.screen_to_world(sx, sy);
        self.editor.drop_component(name, at)
    }

    pub fn split_selected_components(&mut self) {
        self.editor.split_selected_components();
    }

    /// Replace the selection with a new component of a library. Returns `{ stem, key }`, empty
    /// when it cannot be created.
    pub fn create_component_from_selection(&mut self, stem: &str, name: &str) -> String {
        let created = self.editor.create_component_from_selection(stem, name);
        created.map_or(String::new(), |id| to_json(&ComponentId::from(id)))
    }

    /// Open the definition of a component in place of the project.
    pub fn enter_component_edit(&mut self, stem: &str, key: &str) -> bool {
        let entered = self.editor.enter_component_edit(stem, key);
        if entered {
            self.fit();
        }
        entered
    }

    /// Like [`Self::enter_component_edit`], for the component selected.
    pub fn edit_selected_component(&mut self) -> bool {
        let entered = self.editor.edit_selected_component();
        if entered {
            self.fit();
        }
        entered
    }

    pub fn save_component_edit(&mut self) -> bool {
        self.editor.save_component_edit()
    }

    pub fn cancel_component_edit(&mut self) -> bool {
        self.editor.cancel_component_edit()
    }

    /// Whether a component of a user library is drawn on layers that another drawing may use for
    /// something else.
    pub fn local_component_uses_nonzero_layers(&self, stem: &str, key: &str) -> bool {
        self.editor.local_component_uses_nonzero_layers(stem, key)
    }

    /// Like [`Self::local_component_uses_nonzero_layers`], for the definition being edited.
    pub fn editing_local_component_uses_nonzero_layers(&self) -> bool {
        self.editor.editing_local_component_uses_nonzero_layers()
    }

    pub fn rename_component(&mut self, stem: &str, key: &str, name: &str) -> bool {
        self.editor.rename_component(stem, key, name)
    }

    pub fn rename_component_key(&mut self, stem: &str, key: &str, new_key: &str) -> bool {
        self.editor.rename_component_key(stem, key, new_key)
    }

    pub fn delete_component(&mut self, stem: &str, key: &str) -> bool {
        self.editor.delete_component(stem, key)
    }

    /// Move components, given as `[{ stem, key }]`, into a section of a library (empty: outside
    /// every section). Returns where the moved ones are now, in the same form.
    pub fn move_components(&mut self, items_json: &str, dest_stem: &str, section: &str) -> String {
        let items: Vec<ComponentId> = serde_json::from_str(items_json).unwrap_or_default();
        let items: Vec<_> = items.into_iter().map(|id| (id.stem, id.key)).collect();
        let moved = self.editor.move_components(&items, dest_stem, section);
        to_json(&moved.into_iter().map(ComponentId::from).collect::<Vec<_>>())
    }
}
