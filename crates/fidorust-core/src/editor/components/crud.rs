//! Create, rename, delete, and move component definitions.

use std::collections::HashSet;

use crate::editor::Editor;
use crate::labels::compact_label_ids;
use crate::library::{
    component_full_name, explode_components, placed_names, ComponentDef, LibraryKind, Renames,
};
use crate::primitive::{component_names, translate, ComponentRef, Primitive};
use crate::COMPONENT_ORIGIN;

/// The key ends an `MC` name and comes first in the `[key title]` line of a library.
fn is_valid_component_key(key: &str) -> bool {
    !key.is_empty() && !key.contains(|c: char| matches!(c, '.' | '[' | ']') || c.is_whitespace())
}

impl Editor {
    /// Turn the selection into a component of the library `stem`, with an instance in its place.
    /// Returns stem and key.
    pub fn create_component_from_selection(
        &mut self,
        stem: &str,
        title: &str,
    ) -> Option<(String, String)> {
        self.libs.ensure_project();
        let is_user_library = match self.libs.library(stem)?.kind {
            LibraryKind::Builtin => return None,
            kind => kind == LibraryKind::Local,
        };
        let is_editing_user_component = self.is_editing_user_component();
        let bb = self.doc.aabb_at(&self.view.selected, &self.libs);
        if bb.is_empty() {
            return None;
        }
        let key = self
            .libs
            .library(stem)?
            .next_key(&self.missing_components());
        self.push_project_undo();
        let (mut primitives, from) = self.take_selected();
        // A label left on one side of the new component is no longer tied.
        compact_label_ids(&mut primitives);
        compact_label_ids(&mut self.doc.primitives);
        translate(&mut primitives, COMPONENT_ORIGIN - bb.min);

        let lib = self.libs.library_mut(stem)?;
        let name = component_full_name(stem, &key);
        let to_embed: Vec<String> = if !is_user_library {
            component_names(&primitives).map(str::to_string).collect()
        } else if is_editing_user_component {
            Vec::new()
        } else {
            vec![name.clone()]
        };
        lib.components.push(ComponentDef {
            key: key.clone(),
            name: lib.unique_display_name(title),
            category: String::new(),
            primitives,
        });
        self.bump_libs_rev();
        let renames = self.embed_user_components(&to_embed);
        let instance = ComponentRef {
            layer: self.layer,
            use_component_layers: false,
            ..ComponentRef::new(renames.get(&name).unwrap_or(&name), bb.min)
        };
        self.reindex_selections(&from);
        self.view.selected = vec![self.doc.insert(Primitive::Component(instance))];
        Some((stem.to_string(), key))
    }

    /// Take the selection off the sheet. Returns it, and the indices that the primitives left
    /// there had.
    fn take_selected(&mut self) -> (Vec<Primitive>, Vec<usize>) {
        let selected: HashSet<usize> = self.view.selected.iter().copied().collect();
        let mut taken = Vec::new();
        let mut from = Vec::new();
        let prims = std::mem::take(&mut self.doc.primitives);
        for (i, p) in prims.into_iter().enumerate() {
            if selected.contains(&i) {
                taken.push(p);
            } else {
                self.doc.primitives.push(p);
                from.push(i);
            }
        }
        (taken, from)
    }

    /// Change the title of a component.
    pub fn rename_component(&mut self, stem: &str, key: &str, title: &str) -> bool {
        let title = title.trim();
        let def = self.writable_def(stem, key);
        if title.is_empty() || def.is_none_or(|def| def.name == title) {
            return false;
        }
        self.push_project_undo();
        let lib = self.libs.library_mut(stem);
        if let Some(def) = lib.and_then(|lib| lib.find_mut(key)) {
            def.name = title.to_string();
        }
        self.bump_libs_rev();
        true
    }

    /// Change the key of a component, and with it the name in every `MC` line.
    pub fn rename_component_key(&mut self, stem: &str, key: &str, new_key: &str) -> bool {
        let new_key = new_key.trim();
        let Some(def) = self.writable_def(stem, key) else {
            return false;
        };
        let is_taken =
            !key.eq_ignore_ascii_case(new_key) && self.writable_def(stem, new_key).is_some();
        if !is_valid_component_key(new_key) || def.key == new_key || is_taken {
            return false;
        }
        self.push_project_undo();
        let lib = self.libs.library_mut(stem);
        if let Some(def) = lib.and_then(|lib| lib.find_mut(key)) {
            def.key = new_key.to_string();
        }
        let new_name = component_full_name(stem, new_key);
        let renames = Renames::one(&component_full_name(stem, key), &new_name);
        self.rename_everywhere(&renames);
        let rename_pending = |pending: &mut Option<String>| {
            if pending.as_deref().is_some_and(|p| renames.get(p).is_some()) {
                *pending = Some(new_name.clone());
            }
        };
        rename_pending(&mut self.pending_component);
        if let Some(session) = &mut self.component_edit {
            rename_pending(&mut session.pending_component);
        }
        self.follow_edited((stem, key), (stem, new_key));
        self.bump_libs_rev();
        true
    }

    /// The component `from` is now called `to`: if it is being edited, it goes on being so. Both
    /// are a stem and a key.
    fn follow_edited(&mut self, from: (&str, &str), to: (&str, &str)) {
        if let Some(session) = &mut self.component_edit {
            if session.edited.is(from.0, from.1) {
                (session.edited.stem, session.edited.key) = (to.0.to_string(), to.1.to_string());
            }
        }
    }

    /// Rename the instances in the project and inside every library.
    fn rename_everywhere(&mut self, renames: &Renames) {
        for doc in self.docs_mut() {
            doc.rename_components(renames);
        }
        for lib in &mut self.libs.libraries {
            renames.apply_to_library(lib);
        }
    }

    /// Make loose primitives of the instances of the components called `names`, in the project
    /// and inside every library. The common nodes forget those names.
    pub(super) fn explode_everywhere(&mut self, names: &[String]) {
        let known = self.libs.clone();
        for doc in self.docs_mut() {
            doc.for_each_primitives_mut(|prims| explode_components(prims, &known, names));
        }
        self.forget_common_nodes(names);
        let libraries = self.libs.libraries.iter_mut();
        for def in libraries.flat_map(|lib| &mut lib.components) {
            explode_components(&mut def.primitives, &known, names);
        }
        self.clear_all_selections();
    }

    fn forget_common_nodes(&mut self, names: &[String]) {
        for doc in self.docs_mut() {
            doc.remove_common_node_keys(names);
        }
    }

    /// Remove a component. Its instances become loose primitives.
    pub fn delete_component(&mut self, stem: &str, key: &str) -> bool {
        if self.writable_def(stem, key).is_none() {
            return false;
        }
        self.push_undo_of_removal(|edited| edited.is(stem, key));
        self.explode_everywhere(&[component_full_name(stem, key)]);
        if let Some(lib) = self.libs.library_mut(stem) {
            lib.remove(key);
        }
        self.bump_libs_rev();
        true
    }

    /// Move components into `section` of `dest_stem` (empty: outside every section), as one undo
    /// step. Each item is a stem and a key. Returns where the moved ones are now.
    pub fn move_components(
        &mut self,
        items: &[(String, String)],
        dest_stem: &str,
        section: &str,
    ) -> Vec<(String, String)> {
        let dest = self.libs.library(dest_stem);
        let accepts = dest.is_some_and(|dest| {
            dest.writable() && (section.is_empty() || dest.has_section(section))
        });
        if !accepts {
            return Vec::new();
        }
        let is_elsewhere = |(stem, key): &&(String, String)| {
            self.writable_def(stem, key)
                .is_some_and(|def| !stem.eq_ignore_ascii_case(dest_stem) || def.category != section)
        };
        let movable: Vec<&(String, String)> = items.iter().filter(is_elsewhere).collect();
        if movable.is_empty() {
            return Vec::new();
        }
        self.push_project_undo();
        let mut moved = Vec::new();
        for (stem, key) in movable {
            let key = if stem.eq_ignore_ascii_case(dest_stem) {
                self.move_to_section(stem, key, section)
            } else {
                self.move_to_library(stem, key, dest_stem, section)
            };
            moved.extend(key.map(|key| (dest_stem.to_string(), key)));
        }
        self.bump_libs_rev();
        moved
    }

    fn move_to_section(&mut self, stem: &str, key: &str, section: &str) -> Option<String> {
        let def = self.libs.library_mut(stem)?.find_mut(key)?;
        def.category = section.to_string();
        Some(def.key.clone())
    }

    /// Returns the key of the component in the library it is moved to.
    fn move_to_library(
        &mut self,
        stem: &str,
        key: &str,
        dest_stem: &str,
        section: &str,
    ) -> Option<String> {
        let source = self.libs.library(stem)?;
        let dest = self.libs.library(dest_stem)?;
        let def = source.find(key)?;
        let dest_key = dest.key_for_copy(&def.key, &self.missing_components());
        let moved = ComponentDef {
            key: dest_key.clone(),
            category: section.to_string(),
            ..def.clone()
        };
        let old_name = component_full_name(stem, key);
        let new_name = component_full_name(dest_stem, &dest_key);
        let (leaves_project, enters_project) = (
            source.kind == LibraryKind::Project,
            dest.kind == LibraryKind::Project,
        );
        // The drawing goes on using the components of the project library.
        let is_needed = leaves_project
            && self.docs().any(|doc| {
                placed_names(doc, &self.libs).any(|name| name.eq_ignore_ascii_case(&old_name))
            });

        if !is_needed {
            self.libs.library_mut(stem)?.remove(key);
            self.follow_edited((stem, key), (dest_stem, &dest_key));
        }
        if leaves_project && !is_needed {
            self.forget_common_nodes(std::slice::from_ref(&old_name));
        }
        let nested: Vec<String> = component_names(&moved.primitives)
            .map(str::to_string)
            .collect();
        self.libs.library_mut(dest_stem)?.components.push(moved);
        if !leaves_project {
            let renames = Renames::one(&old_name, &new_name);
            self.rename_everywhere(&renames);
            if enters_project {
                self.embed_user_components(&nested);
            }
        }
        Some(dest_key)
    }
}

#[cfg(test)]
mod tests {
    use super::is_valid_component_key;

    #[test]
    fn keys_fit_in_names_and_titles() {
        assert!(is_valid_component_key("Rif70"));
        for key in ["", "a.b", "a b", "a]", "[a", "a\tb"] {
            assert!(!is_valid_component_key(key), "{key:?}");
        }
    }
}
