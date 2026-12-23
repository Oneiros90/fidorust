//! Component instances on the sheet, their definitions, and the libraries that hold them.

mod crud;
mod definition;
mod libs;
mod placing;
mod sections;

pub(super) use definition::{ComponentEditSession, EditedComponent};

use super::selection::all_same;
use super::Editor;
use crate::library::ComponentDef;
use crate::primitive::{macro_code, ComponentRef, Primitive};

impl Editor {
    fn selected_components(&self) -> impl Iterator<Item = &ComponentRef> {
        self.selected_primitives().filter_map(|p| match p {
            Primitive::Component(c) => Some(c),
            _ => None,
        })
    }

    pub fn selected_component_count(&self) -> usize {
        self.selected_components().count()
    }

    pub fn can_split_component(&self) -> bool {
        self.selected_components().next().is_some()
    }

    /// Names of the selected components, without repetitions.
    fn selected_component_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for c in self.selected_components() {
            if !names.contains(&c.name) {
                names.push(c.name.clone());
            }
        }
        names
    }

    /// Definition that can change.
    fn writable_def(&self, stem: &str, key: &str) -> Option<&ComponentDef> {
        let lib = self.libs.library(stem)?;
        lib.find(key).filter(|_| lib.writable())
    }

    /// Stem and key of the writable definition shared by the selected components.
    pub fn selected_editable_component(&self) -> Option<(String, String)> {
        if self.component_edit.is_some() {
            return None;
        }
        let definition = |c: &ComponentRef| {
            let (lib, def) = self.libs.lookup(&c.name)?;
            lib.writable()
                .then(|| (lib.file_stem.clone(), def.key.clone()))
        };
        all_same(self.selected_components().map(definition))
    }

    pub fn can_edit_component(&self) -> bool {
        self.selected_editable_component().is_some()
    }

    /// Stem, key and title of the definition shared by every selected primitive, if they are all
    /// instances of the same resolvable component.
    pub fn selected_library_component(&self) -> Option<(String, String, String)> {
        let definition = |&i: &usize| {
            let Primitive::Component(c) = self.doc.primitives.get(i)? else {
                return None;
            };
            let (lib, def) = self.libs.lookup(&c.name)?;
            Some((lib.file_stem.clone(), def.key.clone(), def.name.clone()))
        };
        all_same(self.view.selected.iter().map(definition))
    }

    /// Selected `MC` ids for menu copy (`project.Rif70` → `Rif70`).
    pub fn selected_common_node_names(&self) -> Vec<String> {
        self.selected_component_names()
            .iter()
            .map(|name| macro_code(name).to_string())
            .collect()
    }

    pub fn can_common_node(&self) -> bool {
        self.can_split_component()
    }

    pub fn common_node_on(&self) -> bool {
        self.doc
            .common_node_group_of(&self.selected_component_names())
            .is_some()
    }

    /// Toggle selected component types as one common node.
    /// Already the same group → remove those names; otherwise merge them (and any
    /// overlapping groups) into one node.
    pub fn toggle_common_nodes_for_selection(&mut self) -> bool {
        let names = self.selected_component_names();
        if names.is_empty() {
            return false;
        }
        self.push_project_undo();
        if self.doc.common_node_group_of(&names).is_some() {
            self.doc.remove_common_node_keys(&names);
        } else {
            self.doc.merge_common_node_keys(&names);
        }
        true
    }
}
