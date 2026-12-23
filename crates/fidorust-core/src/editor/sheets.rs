//! Sheets of the project.

use super::panes::Hover;
use super::{Editor, EditorError};
use crate::consts::{FIT_MARGIN, ZOOM_DEFAULT};
use crate::document::{
    default_sheet_name, sanitize_sheet_name, Document, Sheet, DEFAULT_SHEET_NAME,
};
use crate::fcd::parse_document_with_project_library;
use crate::layers::remap_layers;
use crate::library::Library;
use crate::primitive::Primitive;
use crate::reorder::{index_after_move, index_after_remove};

impl Editor {
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Language of the names given to new sheets. The one of an empty project follows it.
    pub fn set_locale(&mut self, locale: &str) {
        self.locale = if locale.eq_ignore_ascii_case("en") {
            "en".into()
        } else {
            "it".into()
        };
        if let [only] = self.doc.sheets.as_mut_slice() {
            let has_default_name =
                only.name == DEFAULT_SHEET_NAME || only.name == default_sheet_name("en", 0);
            if has_default_name && only.primitives.is_empty() {
                only.name = default_sheet_name(&self.locale, 0);
            }
        }
    }

    pub fn sheet_names(&self) -> Vec<String> {
        self.doc.sheets.iter().map(|s| s.name.clone()).collect()
    }

    pub fn sheet_count(&self) -> usize {
        self.doc.sheets.len()
    }

    pub fn sheet_is_empty(&self, index: usize) -> bool {
        let sheet = self.doc.sheets.get(index);
        sheet.is_none_or(|s| s.primitives.is_empty())
    }

    /// Give the focus to `pane` and show there a sheet just added.
    fn open_sheet_on(&mut self, pane: usize, index: usize) {
        self.set_active_pane(pane);
        self.view.sheet_index = index;
        self.view.selected.clear();
        self.sync_view_sheet();
    }

    /// Add a sheet with the grid of the one in view. Returns its index.
    pub fn add_sheet_on(&mut self, pane: usize) -> usize {
        if self.component_edit.is_some() {
            return self.doc.view_index();
        }
        self.push_project_undo();
        let name = default_sheet_name(&self.locale, self.doc.sheets.len());
        let sheet = Sheet::new(name, self.doc.grid_settings());
        let index = self.doc.push_sheet(sheet);
        self.open_sheet_on(pane, index);
        (self.view.zoom, self.view.pan) = (ZOOM_DEFAULT, (FIT_MARGIN, FIT_MARGIN));
        index
    }

    pub fn duplicate_sheet_on(&mut self, pane: usize, index: usize) -> Option<usize> {
        if self.component_edit.is_some() || index >= self.doc.sheets.len() {
            return None;
        }
        self.push_project_undo();
        let copy = self.doc.duplicate_sheet(index, &self.locale)?;
        self.open_sheet_on(pane, copy);
        Some(copy)
    }

    pub fn rename_sheet(&mut self, index: usize, name: &str) -> bool {
        let name = sanitize_sheet_name(name);
        if self.component_edit.is_some()
            || name.is_empty()
            || index >= self.doc.sheets.len()
            || self.doc.sheet_name_taken(&name, Some(index))
        {
            return false;
        }
        if self.doc.sheets[index].name != name {
            self.push_project_undo();
            self.doc.sheets[index].name = name;
        }
        true
    }

    pub fn delete_sheet(&mut self, index: usize) -> bool {
        let count = self.doc.sheets.len();
        if self.component_edit.is_some() || count <= 1 || index >= count {
            return false;
        }
        self.push_project_undo();
        self.doc.remove_sheet(index);
        for pane in self.view.panes_mut() {
            pane.sheet_index = index_after_remove(pane.sheet_index, index);
            if pane.sheet_index == index {
                pane.selected.clear();
            }
        }
        self.clamp_pane_sheets();
        true
    }

    pub fn reorder_sheets(&mut self, from: usize, to: usize) -> bool {
        let count = self.doc.sheets.len();
        if self.component_edit.is_some() || from == to || from >= count || to >= count {
            return false;
        }
        self.push_project_undo();
        self.doc.reorder_sheets(from, to);
        for pane in self.view.panes_mut() {
            pane.sheet_index = index_after_move(pane.sheet_index, from, to);
        }
        self.sync_view_sheet();
        true
    }

    /// The sheet in view alone, as a project of its own.
    pub fn isolate_active_sheet_doc(&self) -> Document {
        self.doc.isolate_view_sheet()
    }

    /// Append every sheet from `text` into this project, uniquifying names, and merge
    /// the incoming layers, common nodes and `[FIDOLIB project]` into those of the project.
    /// Returns the index of the first one, which goes on the pane in focus.
    pub fn import_fcd_sheets(&mut self, text: &str) -> Result<usize, EditorError> {
        if self.component_edit.is_some() {
            return Err(EditorError::EditingComponent);
        }
        let (mut incoming, mut library) = parse_document_with_project_library(text)?;
        self.push_project_undo();
        self.merge_layers(&mut incoming, library.as_mut());
        self.libs.ensure_project();
        if let Some(library) = library.filter(|lib| !lib.is_empty()) {
            if let Some(project) = self.libs.project_mut() {
                let renames = project.merge(library);
                incoming.rename_components(&renames);
            }
            self.bump_libs_rev();
        }
        for group in &incoming.common_node_groups {
            self.doc.merge_common_node_keys(group);
        }

        let sheets = incoming.sheets.iter().map(|sheet| &sheet.primitives);
        let project = self.libs.project().into_iter();
        let defs = project.flat_map(|lib| lib.components.iter().map(|def| &def.primitives));
        for prims in sheets.chain(defs) {
            self.doc.layers.cover_used(prims, &self.libs);
        }

        let first = self.doc.sheets.len();
        for sheet in incoming.sheets {
            self.doc.push_sheet(sheet);
        }
        self.doc.pcb_ext_lines.extend(incoming.pcb_ext_lines);
        self.open_sheet_on(self.active_pane(), first);
        self.view.hover = Hover::default();
        Ok(first)
    }

    /// Move what is in another project onto the layers of this one, which gets those it does not
    /// have. Without layers of its own, the other project refers to them by position.
    fn merge_layers(&mut self, incoming: &mut Document, library: Option<&mut Library>) {
        if incoming.inferred_layers {
            return;
        }
        let sheets = incoming
            .sheets
            .iter_mut()
            .map(|sheet| &mut sheet.primitives);
        let defs = library.into_iter().flat_map(|lib| &mut lib.components);
        let mut parts: Vec<&mut Vec<Primitive>> =
            sheets.chain(defs.map(|def| &mut def.primitives)).collect();
        let prims = parts.iter().flat_map(|prims| prims.iter());
        let used = prims.filter_map(Primitive::assigned_layer).collect();
        let places = self.doc.layers.merge(&incoming.layers, &used);
        for prims in &mut parts {
            remap_layers(prims, |i| places.get(i).map_or(0, |id| id.index()));
        }
    }
}
