//! Components from the libraries to the sheet, and back to loose primitives.

use std::collections::HashSet;

use crate::editor::{Editor, Tool};
use crate::fcd::{parse_document, ParseError};
use crate::geom::{Point, Transform, WorldPos};
use crate::library::{expand_component, explode_where, Renames};
use crate::primitive::{component_names, ComponentRef, Primitive};

impl Editor {
    pub fn pending_component(&self) -> Option<&str> {
        self.pending_component.as_deref()
    }

    /// Take a component from the libraries. A draft in progress stays there.
    ///
    /// Returns `false`, with nothing in hand, when it cannot go inside the one being edited.
    pub fn pick_component(&mut self, name: &str) -> bool {
        if self.has_edited_component(name) {
            self.set_tool(Tool::Select);
            return false;
        }
        self.tool = Tool::Component;
        self.pending_component = Some(name.to_string());
        self.pending_rotations = 0;
        true
    }

    /// Whether the component called `name` is the one being edited, or has it inside.
    fn has_edited_component(&self, name: &str) -> bool {
        let edited = self.editing_component();
        let edited = edited.and_then(|(stem, key)| self.writable_def(stem, key));
        edited.is_some_and(|def| self.libs.leads_to(name, def))
    }

    /// Clockwise quarter turns of the component to place.
    pub fn pending_rotations(&self) -> u8 {
        self.pending_rotations
    }

    /// A library component follows the pointer until it is placed.
    pub(in crate::editor) fn placing_component(&self) -> bool {
        self.tool == Tool::Component && self.pending_component.is_some()
    }

    /// The component to place, on the pane under the pointer: it need not be the one in focus.
    pub fn pane_pending_component_preview(&self, pane: usize) -> Vec<Primitive> {
        let name = self
            .pending_component()
            .filter(|_| self.placing_component());
        let def = name.and_then(|name| self.libs.lookup(name));
        let (Some((_, def)), Some(origin)) = (def, self.pane_hover(pane)) else {
            return Vec::new();
        };
        let transform = Transform {
            rotations: self.pending_rotations,
            ..Transform::at(origin)
        };
        expand_component(def, transform, &self.libs)
    }

    /// Start an undo step that puts the components called `names` on the canvas. Those of the
    /// user libraries are copied into the project library, and are to be called as returned,
    /// unless they go inside another user component.
    fn push_undo_embedding(&mut self, names: &[String]) -> Renames {
        let is_user_component = |name: &String| self.libs.is_user_component(name);
        if self.is_editing_user_component() || !names.iter().any(is_user_component) {
            self.push_undo();
            return Renames::default();
        }
        self.push_project_undo();
        let renames = self.embed_user_components(names);
        self.bump_libs_rev();
        renames
    }

    pub(in crate::editor) fn insert_pending_component(&mut self, at: Point) -> Option<usize> {
        let name = self.pending_component.clone()?;
        let renames = self.push_undo_embedding(std::slice::from_ref(&name));
        let name = renames.get(&name).map_or(name.clone(), str::to_string);
        let instance = ComponentRef {
            rotations: self.pending_rotations,
            standard: self.libs.is_standard(&name),
            layer: self.layer,
            ..ComponentRef::new(name, self.snap_pt(at))
        };
        Some(self.doc.insert(Primitive::Component(instance)))
    }

    /// Place a component dragged from the libraries, select it and go back to the Select tool.
    /// It is turned as it was while following the pointer.
    ///
    /// Returns `false` when it cannot go inside the component being edited.
    pub fn drop_component(&mut self, name: &str, at: impl Into<WorldPos>) -> bool {
        if self.pending_component() != Some(name) && !self.pick_component(name) {
            return false;
        }
        if let Some(i) = self.insert_pending_component(at.into().rounded()) {
            self.view.selected = vec![i];
            self.set_tool(Tool::Select);
        }
        true
    }

    /// Add to the sheet what is on the first one of `text`, and select it.
    ///
    /// Returns `false`, with nothing added, when some of it cannot go inside the component being
    /// edited.
    pub fn paste_primitives(&mut self, text: &str) -> Result<bool, ParseError> {
        let first_sheet = parse_document(text)?.sheets.into_iter().next();
        let mut prims = first_sheet.map(|s| s.primitives).unwrap_or_default();
        if prims.is_empty() {
            return Ok(true);
        }
        if component_names(&prims).any(|name| self.has_edited_component(name)) {
            return Ok(false);
        }
        let names: Vec<String> = component_names(&prims).map(str::to_string).collect();
        self.push_undo_embedding(&names).apply(&mut prims);
        for p in &mut prims {
            p.set_layer(self.doc.layers.clamp_id(p.layer()));
        }
        self.view.selected = self.insert_copies(prims);
        Ok(true)
    }

    /// Replace the selected components with the primitives they are made of.
    pub fn split_selected_components(&mut self) {
        if !self.can_split_component() {
            return;
        }
        self.push_undo();
        let selected: HashSet<usize> = self.view.selected.iter().copied().collect();
        let from = explode_where(&mut self.doc.primitives, &self.libs, |i, _| {
            selected.contains(&i)
        });
        self.reindex_selections(&from);
    }
}
