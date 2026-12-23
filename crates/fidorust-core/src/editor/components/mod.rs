//! Component placement, split, library editing, and prefab-style definition editor.

mod crud;
mod libs;
mod sections;

use super::{history::HistoryOp, Drag, Editor, PaneState, Tool};
use crate::geom::{Point, Transform};
use crate::library::{explode_where, Library};
use crate::primitive::{ComponentRef, Primitive};

#[derive(Clone, Debug)]
pub(super) struct ComponentEditSession {
    pub stem: String,
    pub key: String,
    pub saved_doc: crate::document::Document,
    pub saved_selected: Vec<usize>,
    pub saved_zoom: f32,
    pub saved_pan: (f32, f32),
    pub saved_panes: [PaneState; 2],
    pub saved_split: bool,
    pub saved_active_pane: usize,
    pub saved_undo: Vec<HistoryOp>,
    pub saved_redo: Vec<HistoryOp>,
    pub saved_tool: Tool,
    pub saved_pending: Option<String>,
    pub saved_layer: crate::layers::LayerId,
    pub saved_project: Library,
    pub saved_user: Vec<Library>,
    pub original_primitives: Vec<Primitive>,
}

impl Editor {
    pub fn paste_primitives(&mut self, text: &str) -> Result<(), crate::parse::ParseError> {
        let incoming = crate::parse::parse_document(text)?;
        let mut prims = incoming
            .sheets
            .into_iter()
            .next()
            .map(|s| s.primitives)
            .unwrap_or_default();
        if prims.is_empty() {
            return Ok(());
        }
        if crate::library::primitives_have_raw_user_library_refs(&prims, &self.libs) {
            self.push_project_undo();
            if crate::library::embed_user_components_in_primitives(&mut prims, &mut self.libs) {
                self.bump_libs_rev();
            }
        } else {
            self.push_undo();
        }
        for p in &mut prims {
            p.set_layer(self.doc.layers.clamp_id(p.layer()));
        }
        self.selected = self.insert_copies(prims);
        Ok(())
    }

    pub fn split_selected_components(&mut self) {
        let set: std::collections::HashSet<usize> = self.selected.iter().copied().collect();
        let has_component = set
            .iter()
            .any(|&i| self.doc.primitives.get(i).is_some_and(|p| p.is_component()));
        if !has_component {
            return;
        }
        self.push_undo();
        let from = explode_where(&mut self.doc.primitives, &self.libs, |i, p| {
            p.is_component() && set.contains(&i)
        });
        self.reindex_selections(&from);
    }

    pub fn can_split_component(&self) -> bool {
        self.selected
            .iter()
            .any(|&i| self.doc.primitives.get(i).is_some_and(|p| p.is_component()))
    }

    pub fn can_create_component(&self) -> bool {
        !self.selected.is_empty()
    }

    /// Writable component definition shared by the current selection, if any.
    pub fn selected_editable_component(&self) -> Option<(String, String)> {
        if self.component_edit.is_some() {
            return None;
        }
        let mut found: Option<(String, String)> = None;
        for &i in &self.selected {
            let Some(Primitive::Component(c)) = self.doc.primitives.get(i) else {
                continue;
            };
            let (lib, def) = self.libs.lookup(&c.name)?;
            if !lib.writable() {
                return None;
            }
            let id = (lib.file_stem.clone(), def.key.clone());
            match &found {
                None => found = Some(id),
                Some(prev) if *prev != id => return None,
                Some(_) => {}
            }
        }
        found
    }

    pub fn can_edit_component(&self) -> bool {
        self.selected_editable_component().is_some()
    }

    fn selected_component_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for &i in &self.selected {
            let Some(Primitive::Component(c)) = self.doc.primitives.get(i) else {
                continue;
            };
            if !keys.iter().any(|k| k == &c.name) {
                keys.push(c.name.clone());
            }
        }
        keys
    }

    /// Unique selected MC ids for menu copy (`project.Rif70` → `Rif70`).
    pub fn selected_common_node_names(&self) -> Vec<String> {
        self.selected_component_keys()
            .into_iter()
            .map(|k| crate::primitive::Primitive::mc_id(&k).to_string())
            .collect()
    }

    /// Library definition shared by every selected primitive, if they are all
    /// instances of the same resolvable component.
    pub fn selected_library_component(&self) -> Option<(String, String, String)> {
        if self.selected.is_empty() {
            return None;
        }
        let mut found: Option<(String, String, String)> = None;
        for &i in &self.selected {
            let Primitive::Component(c) = self.doc.primitives.get(i)? else {
                return None;
            };
            let (lib, def) = self.libs.lookup(&c.name)?;
            let id = (lib.file_stem.clone(), def.key.clone(), def.name.clone());
            match &found {
                None => found = Some(id),
                Some(prev) if prev.0 != id.0 || prev.1 != id.1 => return None,
                Some(_) => {}
            }
        }
        found
    }

    pub fn selected_component_count(&self) -> usize {
        self.selected
            .iter()
            .filter(|&&i| matches!(self.doc.primitives.get(i), Some(Primitive::Component(_))))
            .count()
    }

    pub fn can_common_node(&self) -> bool {
        !self.selected_component_keys().is_empty()
    }

    pub fn common_node_on(&self) -> bool {
        let keys = self.selected_component_keys();
        self.doc.common_node_group_of(&keys).is_some()
    }

    /// Toggle selected component types as one common node.
    /// Already the same group → remove those names; otherwise merge them (and any
    /// overlapping groups) into one node.
    pub fn toggle_common_nodes_for_selection(&mut self) -> bool {
        let keys = self.selected_component_keys();
        if keys.is_empty() {
            return false;
        }
        self.push_project_undo();
        if self.doc.common_node_group_of(&keys).is_some() {
            self.doc.remove_common_node_keys(&keys);
        } else {
            self.doc.merge_common_node_keys(&keys);
        }
        true
    }

    /// Right-click: rotate while dragging/placing, otherwise the caller shows the context menu.
    pub fn right_click(&mut self, world: Point) -> bool {
        match &self.drag {
            Some(Drag::Move { .. }) => {
                let pt = self.snap_pt(world);
                self.hover = Some(pt);
                self.rotate_at(pt);
                return true;
            }
            Some(Drag::PlaceClone { .. }) => {
                let pt = self.snap_pt(world);
                self.hover = Some(pt);
                self.rotate_place_clone(pt);
                return true;
            }
            Some(Drag::Marquee { kept, .. }) => {
                let kept = kept.clone();
                self.drag = None;
                self.selected = kept;
                return true;
            }
            Some(Drag::Handle { .. } | Drag::Pan { .. }) => return true,
            None => {}
        }
        if self.tool == Tool::Ruler {
            self.cancel_draft();
            self.ruler_segments.clear();
            return true;
        }
        if self.draft.is_some() {
            self.cancel_draft();
            return true;
        }
        if self.placing_component() {
            self.pending_rotations = (self.pending_rotations + 1) % 4;
            true
        } else {
            false
        }
    }

    pub fn prepare_context_menu(&mut self, world: Point) {
        self.prepare_context_menu_at(world.x as f64, world.y as f64);
    }

    pub fn prepare_context_menu_at(&mut self, x: f64, y: f64) {
        self.hover = Some(self.snap_pt(Point::new(x.round() as i32, y.round() as i32)));
        if let Some(hit) = self.pick_at(x, y) {
            if !self.selected.contains(&hit.index) {
                self.selected.clear();
                self.selected.push(hit.index);
            }
        } else {
            self.selected.clear();
        }
    }

    pub fn pending_component_preview(&self) -> Vec<Primitive> {
        self.pane_pending_component_preview(self.active_pane())
    }

    /// The component to place, on the pane under the pointer: it need not be the one in focus.
    pub fn pane_pending_component_preview(&self, pane: usize) -> Vec<Primitive> {
        if !self.placing_component() {
            return Vec::new();
        }
        let Some(name) = self.pending_component.as_deref() else {
            return Vec::new();
        };
        let Some(pos) = self.pane_hover(pane) else {
            return Vec::new();
        };
        let Some((_, def)) = self.libs.lookup(name) else {
            return Vec::new();
        };
        crate::library::expand_component(
            def,
            Transform {
                origin: pos,
                rotations: self.pending_rotations,
                mirrored: false,
            },
            &self.libs,
            0,
        )
    }

    /// The pointer left the canvas.
    pub fn clear_hover(&mut self) {
        for pane in &mut self.panes {
            pane.clear_hover();
        }
        self.pointer = None;
        self.hover = None;
        self.hover_hit = false;
        self.hover_index = None;
    }

    pub fn insert_pending_component_at(&mut self, world: Point) -> Option<usize> {
        let mut name = self.pending_component.clone()?;
        if crate::library::is_raw_user_library_ref(&name, &self.libs) {
            self.push_project_undo();
            if let Some(folded) = crate::library::embed_user_component(&name, &mut self.libs) {
                name = folded;
                self.bump_libs_rev();
            }
        } else {
            self.push_undo();
        }
        let pt = self.snap_pt(world);
        let standard = self.libs.is_standard(&name);
        Some(self.doc.insert(Primitive::Component(ComponentRef {
            pos: pt,
            rotations: self.pending_rotations,
            mirrored: false,
            name,
            standard,
            layer: self.layer,
            use_component_layers: true,
            label_id: None,
        })))
    }

    /// Drag-and-drop from the library: place, select the instance, return to Select.
    pub fn place_dropped_component(&mut self, world: Point) {
        let Some(i) = self.insert_pending_component_at(world) else {
            return;
        };
        self.selected = vec![i];
        self.set_tool(Tool::Select);
    }

    pub fn set_pending_component(&mut self, name: Option<String>) {
        self.pending_component = name;
        self.pending_rotations = 0;
    }

    /// A library component follows the pointer until it is placed.
    pub(super) fn placing_component(&self) -> bool {
        self.tool == Tool::Component && self.pending_component.is_some()
    }

    pub fn edit_selected_component(&mut self) -> bool {
        if self.component_edit.is_some() {
            return false;
        }
        let names = self.selected_component_keys();
        if names.is_empty() {
            return false;
        }
        let embed_names: Vec<String> = names
            .into_iter()
            .filter(|name| crate::library::is_raw_user_library_ref(name, &self.libs))
            .collect();
        if !embed_names.is_empty() {
            self.push_project_undo();
            let mut doc = self.doc.clone();
            for name in &embed_names {
                crate::library::embed_user_component_in_document(&mut doc, &mut self.libs, name);
            }
            self.doc = doc;
            self.bump_libs_rev();
        }
        let Some((stem, key)) = self.selected_editable_component() else {
            return false;
        };
        self.enter_component_edit(&stem, &key)
    }

    pub fn enter_component_edit(&mut self, stem: &str, key: &str) -> bool {
        if self.component_edit.is_some() {
            return false;
        }
        let Some(lib) = self.libs.library(stem) else {
            return false;
        };
        if !lib.writable() {
            return false;
        }
        let Some(def) = lib.find(key) else {
            return false;
        };
        let primitives = def.primitives.clone();
        let def_name = def.name.clone();
        self.cancel_draft();
        self.store_active_pane();
        let mut work = self.doc.clone();
        let mut sheet = work.sheet(work.view_index()).cloned().unwrap_or_default();
        sheet.primitives = primitives.clone();
        sheet.name = def_name;
        work.sheets = vec![sheet];
        work.set_view_index(0);
        let session = ComponentEditSession {
            stem: stem.to_string(),
            key: key.to_string(),
            saved_doc: self.doc.clone(),
            saved_selected: self.selected.clone(),
            saved_zoom: self.zoom,
            saved_pan: self.pan,
            saved_panes: self.panes.clone(),
            saved_split: self.split,
            saved_active_pane: self.active_pane(),
            saved_undo: std::mem::take(&mut self.undo),
            saved_redo: std::mem::take(&mut self.redo),
            saved_tool: self.tool,
            saved_pending: self.pending_component.clone(),
            saved_layer: self.layer,
            saved_project: self
                .libs
                .project()
                .cloned()
                .unwrap_or_else(Library::empty_project),
            saved_user: self.libs.user_libraries_cloned(),
            original_primitives: primitives,
        };
        self.doc = work;
        self.selected.clear();
        self.pending_component = None;
        self.tool = Tool::Select;
        self.drag = None;
        self.draft = None;
        self.drag_checkpoint = None;
        self.split = false;
        self.active_pane = 0;
        self.panes = [PaneState::new(), PaneState::new()];
        self.component_edit = Some(session);
        self.fit_view(800.0, 600.0);
        true
    }

    pub fn save_component_edit(&mut self) -> bool {
        let Some(session) = self.component_edit.take() else {
            return false;
        };
        let primitives = self.doc.primitives.clone();
        let layers = self.doc.layers.clone();
        let layer = self.layer;
        let stem = session.stem.clone();
        let key = session.key.clone();
        self.restore_from_component_edit(session);
        self.push_project_undo();
        self.doc.layers = layers;
        self.layer = layer;
        self.clamp_current_layer();
        if let Some(def) = self.libs.library_mut(&stem).and_then(|l| l.find_mut(&key)) {
            def.primitives = primitives;
            self.bump_libs_rev();
            true
        } else {
            false
        }
    }

    pub fn cancel_component_edit(&mut self) -> bool {
        let Some(session) = self.component_edit.take() else {
            return false;
        };
        self.libs.set_project(session.saved_project.clone());
        self.libs.replace_user_libraries(session.saved_user.clone());
        self.bump_libs_rev();
        self.restore_from_component_edit(session);
        true
    }

    fn restore_from_component_edit(&mut self, session: ComponentEditSession) {
        self.doc = session.saved_doc;
        self.panes = session.saved_panes;
        self.split = session.saved_split;
        self.active_pane = session.saved_active_pane;
        self.undo = session.saved_undo;
        self.redo = session.saved_redo;
        self.tool = session.saved_tool;
        self.pending_component = session.saved_pending;
        self.layer = session.saved_layer;
        self.drag = None;
        self.draft = None;
        self.drag_checkpoint = None;
        self.clamp_current_layer();
        self.restore_active_pane();
        // The pointer has moved since.
        self.clear_hover();
        let _ = (
            session.saved_selected,
            session.saved_zoom,
            session.saved_pan,
        );
    }

    pub fn editing_component(&self) -> Option<(&str, &str)> {
        self.component_edit
            .as_ref()
            .map(|s| (s.stem.as_str(), s.key.as_str()))
    }

    pub fn editing_component_name(&self) -> Option<String> {
        let (stem, key) = self.editing_component()?;
        self.libs.library(stem)?.find(key).map(|d| d.name.clone())
    }

    pub fn editing_component_dirty(&self) -> bool {
        self.component_edit
            .as_ref()
            .is_some_and(|s| s.original_primitives != self.doc.primitives || !self.undo.is_empty())
    }

    /// Document used when writing FCD (the main sheet, even while editing a definition).
    pub fn persistent_doc(&self) -> &crate::document::Document {
        self.component_edit
            .as_ref()
            .map(|s| &s.saved_doc)
            .unwrap_or(&self.doc)
    }

    pub(super) fn bump_libs_rev(&mut self) {
        self.libs_rev = self.libs_rev.wrapping_add(1);
        let pending = self.pending_component.as_deref();
        if pending.is_some_and(|name| self.libs.lookup(name).is_none()) {
            // The component to place is gone from the libraries.
            self.set_tool(Tool::Select);
        }
    }
}

pub(super) fn is_valid_component_key(key: &str) -> bool {
    !key.is_empty() && !key.contains(['.', '[', ']']) && !key.chars().any(char::is_whitespace)
}
