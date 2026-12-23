//! User and project libraries as a whole.

use crate::editor::{Editor, Tool};
use crate::layers::LayerId;
use crate::library::{
    component_full_name, embed_user_components, placed_names, unresolved_components, Library,
    LibraryKind, MissingComponents, Renames, PROJECT_STEM,
};
use crate::primitive::{component_names, Primitive};

fn use_other_layers(prims: &[Primitive]) -> bool {
    prims
        .iter()
        .any(|p| p.assigned_layer().is_some_and(|layer| layer != LayerId(0)))
}

impl Editor {
    /// To be called after every change to the libraries.
    pub(in crate::editor) fn bump_libs_rev(&mut self) {
        self.libs_rev = self.libs_rev.wrapping_add(1);
        let is_gone = |name: &str| self.libs.lookup(name).is_none();
        if self.pending_component().is_some_and(is_gone) {
            self.set_tool(Tool::Select);
        }
    }

    pub(in crate::editor) fn set_project_library(&mut self, lib: Option<Library>) {
        self.libs
            .set_project(lib.unwrap_or_else(Library::empty_project));
        self.bump_libs_rev();
    }

    fn user_library(&self, stem: &str) -> Option<&Library> {
        let lib = self.libs.library(stem)?;
        (lib.kind == LibraryKind::Local).then_some(lib)
    }

    /// The canvas then belongs to a user library: what is put on it does not go through the
    /// project library, which other projects do not have.
    pub(super) fn is_editing_user_component(&self) -> bool {
        self.editing_component()
            .is_some_and(|(stem, _)| self.user_library(stem).is_some())
    }

    /// Replace every user library.
    pub fn load_user_libraries(&mut self, libs: Vec<Library>) {
        self.libs.clear_user_libraries();
        for lib in libs {
            self.libs.add_user_library(lib);
        }
        self.bump_libs_rev();
    }

    /// Returns the stem of the new library.
    pub fn create_user_library(&mut self, title: &str) -> String {
        self.push_project_undo();
        let title = self.libs.unique_library_title(title.trim());
        let stem = self.libs.unique_stem(&title);
        self.libs.add(Library::empty_user(&stem, title));
        self.bump_libs_rev();
        stem
    }

    /// Returns the stem given to the library.
    pub fn import_library(&mut self, lib: Library) -> String {
        self.push_project_undo();
        let stem = self.libs.add_user_library(lib);
        self.bump_libs_rev();
        stem
    }

    /// Change the title of a user library. Its stem stays, and with it the names of the
    /// components.
    pub fn rename_library(&mut self, stem: &str, title: &str) -> bool {
        let title = title.trim();
        let lib = self.user_library(stem);
        if title.is_empty() || lib.is_none_or(|lib| lib.name == title) {
            return false;
        }
        self.push_project_undo();
        if let Some(lib) = self.libs.library_mut(stem) {
            lib.name = title.to_string();
        }
        self.bump_libs_rev();
        true
    }

    /// Empty the project library. The instances of its components become loose primitives.
    pub fn clear_project_library(&mut self) -> bool {
        if self.libs.project().is_none_or(Library::is_empty) {
            return false;
        }
        self.explode_library(PROJECT_STEM);
        if let Some(project) = self.libs.project_mut() {
            project.components.clear();
            project.sections.clear();
        }
        self.bump_libs_rev();
        true
    }

    /// Remove a user library. The instances of its components become loose primitives.
    pub fn remove_user_library(&mut self, stem: &str) -> bool {
        if self.user_library(stem).is_none() {
            return false;
        }
        self.explode_library(stem);
        self.libs.remove(stem);
        self.bump_libs_rev();
        true
    }

    /// Start the undo step of an edit that takes the components of a library away.
    fn explode_library(&mut self, stem: &str) {
        self.push_undo_of_removal(|edited| edited.stem.eq_ignore_ascii_case(stem));
        let defs = self.libs.library(stem).into_iter();
        let names: Vec<String> = defs
            .flat_map(|lib| &lib.components)
            .map(|def| component_full_name(stem, &def.key))
            .collect();
        self.explode_everywhere(&names);
    }

    /// Copy into the project library the components of the user libraries called `names`, with
    /// those inside them. Returns the names of the copies.
    pub(super) fn embed_user_components(&mut self, names: &[String]) -> Renames {
        let missing = self.missing_components();
        embed_user_components(&mut self.libs, names, &missing)
    }

    /// Components that no library has, among those on the sheets, inside others and in the common
    /// nodes.
    pub(super) fn missing_components(&self) -> MissingComponents {
        let sheets = self.docs().flat_map(|doc| &doc.sheets);
        let sheets = sheets.map(|sheet| &sheet.primitives);
        let defs = self.libs.libraries.iter().flat_map(|lib| &lib.components);
        let placed = sheets.chain(defs.map(|def| &def.primitives));
        let placed = placed.flat_map(|prims| component_names(prims));
        let common = self.docs().flat_map(|doc| &doc.common_node_groups);
        let common = common.flatten().map(String::as_str);
        MissingComponents::among(placed.chain(common), &self.libs)
    }

    /// Copy into the project library the components of the user libraries that the project uses,
    /// so that its file can be opened where those libraries are not. False when there are none.
    pub fn fold_user_library_components(&mut self) -> bool {
        let names: Vec<String> = placed_names(self.persistent_doc(), &self.libs)
            .map(str::to_string)
            .collect();
        if !names.iter().any(|name| self.libs.is_user_component(name)) {
            return false;
        }
        self.push_project_undo();
        let renames = self.embed_user_components(&names);
        self.persistent_doc_mut().rename_components(&renames);
        self.bump_libs_rev();
        true
    }

    /// Whether a component of a user library is drawn on layers that another drawing may use for
    /// something else.
    pub fn local_component_uses_nonzero_layers(&self, stem: &str, key: &str) -> bool {
        self.user_library(stem)
            .and_then(|lib| lib.find(key))
            .is_some_and(|def| use_other_layers(&def.primitives))
    }

    /// Like [`Self::local_component_uses_nonzero_layers`], for the definition being edited.
    pub fn editing_local_component_uses_nonzero_layers(&self) -> bool {
        self.is_editing_user_component() && use_other_layers(&self.doc.primitives)
    }

    /// Names on each sheet that no library has, with the number of instances.
    pub fn unresolved_components(&self) -> Vec<(String, usize)> {
        let sheets = self.doc.sheets.iter();
        sheets
            .flat_map(|s| unresolved_components(&s.primitives, &self.libs))
            .collect()
    }
}
