//! Layers of the project.

use super::Editor;
use crate::hit::primitive_selectable;
use crate::layers::{remap_layers, LayerId, LayerInfo, MAX_LAYERS};
use crate::reorder::{index_after_move, index_after_remove};

impl Editor {
    pub fn layer(&self) -> LayerId {
        self.layer
    }

    /// Draw on layer `n` from now on, and move there what is selected.
    pub fn set_layer(&mut self, n: u8) {
        self.layer = LayerId(n.min(self.doc.layers.last_id().0));
        if !self.view.selected.is_empty() {
            self.set_selected_layer(self.layer);
            self.view.selected.clear();
        }
    }

    pub(super) fn clamp_current_layer(&mut self) {
        self.layer = LayerId(self.layer.0.min(self.doc.layers.last_id().0));
    }

    pub fn layer_object_count(&self, index: usize) -> usize {
        let layer = LayerId(index as u8);
        let sheets = self.docs().flat_map(|doc| &doc.sheets);
        let prims = sheets.flat_map(|s| &s.primitives);
        prims.filter(|p| p.assigned_layer() == Some(layer)).count()
    }

    pub fn add_layer(&mut self) -> Option<LayerId> {
        if self.doc.layers.len() >= MAX_LAYERS {
            return None;
        }
        self.push_project_undo();
        self.layer = self.doc.layers.add()?;
        Some(self.layer)
    }

    /// Remove layer `index`. `move_to` relocates its objects; `None` deletes them, but the
    /// components of the project library keep all their parts: these go to the first layer.
    pub fn delete_layer(&mut self, index: usize, move_to: Option<usize>) -> bool {
        let count = self.doc.layers.len();
        if count <= 1 || index >= count || move_to.is_some_and(|to| to >= count || to == index) {
            return false;
        }
        self.push_project_undo();
        if move_to.is_none() {
            let removed = Some(LayerId(index as u8));
            for doc in self.docs_mut() {
                doc.for_each_primitives_mut(|prims| {
                    prims.retain(|p| p.assigned_layer() != removed);
                });
            }
        }
        self.doc.layers.remove(index);
        let heir = move_to.map_or(0, |to| index_after_remove(to, index));
        self.follow_layers(|i| {
            if i == index {
                heir
            } else {
                index_after_remove(i, index)
            }
        });
        self.layer = LayerId(index_after_remove(self.layer.index(), index) as u8);
        self.clamp_current_layer();
        self.clear_all_selections();
        true
    }

    pub fn reorder_layer(&mut self, from: usize, to: usize) -> bool {
        let count = self.doc.layers.len();
        if from >= count || to >= count || from == to {
            return false;
        }
        self.push_project_undo();
        self.doc.layers.move_item(from, to);
        self.follow_layers(|i| index_after_move(i, from, to));
        self.layer = LayerId(index_after_move(self.layer.index(), from, to) as u8);
        true
    }

    /// What was on layer `i` is now on layer `f(i)`, in the project and in its library.
    fn follow_layers(&mut self, f: impl Fn(usize) -> usize) {
        if let Some(session) = &mut self.component_edit {
            session.edited.project.layers.clone_from(&self.doc.layers);
        }
        for doc in self.docs_mut() {
            doc.for_each_primitives_mut(|prims| remap_layers(prims, &f));
        }
        if let Some(project) = self.libs.project_mut() {
            for def in &mut project.components {
                remap_layers(&mut def.primitives, &f);
            }
        }
        self.bump_libs_rev();
    }

    fn update_layer(&mut self, index: usize, f: impl FnOnce(&mut LayerInfo)) -> bool {
        let Some(layer) = self.doc.layers.get(index) else {
            return false;
        };
        let mut updated = layer.clone();
        f(&mut updated);
        if updated == *layer {
            return false;
        }
        self.push_project_undo();
        if let Some(layer) = self.doc.layers.get_mut(index) {
            *layer = updated;
        }
        true
    }

    pub fn set_layer_name(&mut self, index: usize, name: String) -> bool {
        self.update_layer(index, |l| l.name = name)
    }

    /// The colours given in a row to one layer, as while dragging a slider, are one undo step.
    pub fn set_layer_color(&mut self, index: usize, color: [u8; 4]) -> bool {
        if self.layer_color_edit != Some(index) {
            let changed = self.update_layer(index, |l| l.color = color);
            if changed {
                self.layer_color_edit = Some(index);
            }
            return changed;
        }
        match self.doc.layers.get_mut(index) {
            Some(layer) if layer.color != color => {
                layer.color = color;
                true
            }
            _ => false,
        }
    }

    pub fn set_layer_show(&mut self, index: usize, show: bool) -> bool {
        let changed = self.update_layer(index, |l| l.show = show);
        if changed && !show {
            self.let_go_of_hidden();
        }
        changed
    }

    /// What is on hidden layers can be neither selected nor edited.
    fn let_go_of_hidden(&mut self) {
        let (doc, libs) = (&self.doc, &self.libs);
        let is_visible = |sheet: usize, i: usize| {
            let p = doc.sheets.get(sheet).and_then(|s| s.primitives.get(i));
            p.is_some_and(|p| primitive_selectable(p, libs, &doc.layers))
        };
        let sheet = doc.view_index();
        self.editing_text = self.editing_text.filter(|&i| is_visible(sheet, i));
        for pane in self.view.panes_mut() {
            let sheet = pane.sheet_index;
            pane.selected.retain(|&i| is_visible(sheet, i));
            if !pane.hover.index.is_some_and(|i| is_visible(sheet, i)) {
                pane.hover.forget_hit();
            }
        }
    }
}
