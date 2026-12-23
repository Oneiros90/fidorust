//! Component libraries, by stem.

use fidorust_core::fcd::{parse_library, serialize_library};
use fidorust_core::{Library, LibraryKind};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::{to_json, App};

/// User library as the UI stores it.
#[derive(Serialize, Deserialize)]
struct StoredLibrary {
    stem: String,
    title: String,
    /// Empty for a library with no components.
    fcl: String,
    #[serde(default)]
    aliases: Vec<String>,
}

impl StoredLibrary {
    fn new(lib: &Library) -> Self {
        Self {
            stem: lib.file_stem.clone(),
            title: lib.name.clone(),
            fcl: serialize_library(lib),
            aliases: lib.aliases.clone(),
        }
    }

    /// `None` when it is not a library.
    fn read(self) -> Option<Library> {
        let mut lib = if self.fcl.trim().is_empty() {
            if self.stem.is_empty() {
                return None;
            }
            Library::empty_user("", "Library")
        } else {
            parse_library(&self.fcl).ok()?
        };
        if !self.stem.is_empty() {
            lib.file_stem = self.stem;
        }
        if !self.title.is_empty() {
            lib.name = self.title;
        }
        Some(Library {
            aliases: self.aliases,
            kind: LibraryKind::Local,
            standard: false,
            ..lib
        })
    }
}

#[wasm_bindgen]
impl App {
    /// What the library panel lists.
    pub fn library_json(&self) -> String {
        to_json(&self.editor.libs().tree())
    }

    /// Replace the user libraries with those of [`Self::user_libraries_blob`].
    pub fn load_user_libraries(&mut self, json: &str) {
        let stored: Vec<StoredLibrary> = serde_json::from_str(json).unwrap_or_default();
        let libs = stored.into_iter().filter_map(StoredLibrary::read);
        self.editor.load_user_libraries(libs.collect());
    }

    pub fn user_libraries_blob(&self) -> String {
        let libs = self.editor.libs().user_libraries();
        to_json(&libs.map(StoredLibrary::new).collect::<Vec<_>>())
    }

    /// Returns the stem of the new library.
    pub fn create_user_library(&mut self, title: &str) -> String {
        self.editor.create_user_library(title)
    }

    /// Add the library in a `.fcl` file. Returns its stem.
    pub fn import_library(&mut self, text: &str, filename: &str) -> Result<String, String> {
        let mut lib = parse_library(text).map_err(|e| e.to_string())?;
        lib.add_filename_alias(filename);
        Ok(self.editor.import_library(lib))
    }

    /// Content of a `.fcl` file, empty when there is no such library.
    pub fn export_library_fcl(&self, stem: &str) -> String {
        let lib = self.editor.libs().library(stem);
        lib.map(serialize_library).unwrap_or_default()
    }

    pub fn rename_library(&mut self, stem: &str, title: &str) -> bool {
        self.editor.rename_library(stem, title)
    }

    pub fn remove_user_library(&mut self, stem: &str) -> bool {
        self.editor.remove_user_library(stem)
    }

    pub fn clear_project_library(&mut self) -> bool {
        self.editor.clear_project_library()
    }

    /// Copy into the project library the components of the user libraries that the project uses,
    /// so that its file can be opened where those libraries are not. False when there are none.
    pub fn fold_user_library_components(&mut self) -> bool {
        self.editor.fold_user_library_components()
    }

    /// Add a section to the project library. Returns its name, empty when it cannot be added.
    pub fn create_section(&mut self, name: &str) -> String {
        self.editor.create_section(name).unwrap_or_default()
    }

    pub fn rename_section(&mut self, name: &str, new_name: &str) -> bool {
        self.editor.rename_section(name, new_name)
    }

    /// Remove a section; its components stay in the project library.
    pub fn delete_section(&mut self, name: &str) -> bool {
        self.editor.delete_section(name)
    }
}
