//! What the library panel lists.

use super::{Library, LibraryKind, LibrarySet};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct LibTreeNode {
    pub stem: String,
    pub title: String,
    pub standard: bool,
    pub kind: LibraryKind,
    pub writable: bool,
    pub categories: Vec<LibCategory>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LibCategory {
    pub name: String,
    pub components: Vec<LibComponentItem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LibComponentItem {
    pub key: String,
    pub name: String,
}

impl LibCategory {
    fn new(name: &str, lib: &Library, section: &str) -> Self {
        let components = lib.components_in(section).map(|c| LibComponentItem {
            key: c.key.clone(),
            name: c.name.clone(),
        });
        Self {
            name: name.to_string(),
            components: components.collect(),
        }
    }
}

impl LibTreeNode {
    fn new(lib: &Library) -> Self {
        // Any name can be a section of the project, so its loose components have none.
        let loose_name = match lib.kind {
            LibraryKind::Project => "",
            _ => lib.name.as_str(),
        };
        let loose = LibCategory::new(loose_name, lib, "");
        let sections = lib.section_names();
        let sections = sections.into_iter().map(|s| LibCategory::new(s, lib, s));
        Self {
            stem: lib.file_stem.clone(),
            title: lib.name.clone(),
            standard: lib.standard,
            kind: lib.kind,
            writable: lib.writable(),
            categories: Some(loose)
                .filter(|loose| !loose.components.is_empty())
                .into_iter()
                .chain(sections)
                .collect(),
        }
    }
}

impl LibrarySet {
    pub fn tree(&self) -> Vec<LibTreeNode> {
        self.libraries.iter().map(LibTreeNode::new).collect()
    }
}
