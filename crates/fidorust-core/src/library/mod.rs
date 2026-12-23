//! FidoCAD library (.fcl) model and component expansion.

mod expand;
mod rewrite;
mod save;

pub use expand::{
    expand_component, expand_primitive, expanded_aabb, max_used_layer_index, paint_primitives,
    primitives_use_nonzero_layers, unresolved_component_count, unresolved_components,
};
pub(crate) use expand::{explode_where, labelled_parts};
pub use rewrite::{
    explode_library_instances, explode_named, explode_named_everywhere, rewrite_component_names,
    rewrite_component_names_in_libs, rewrite_component_names_map, rewrite_library_stem,
    translate_primitives,
};
pub(crate) use save::has_equivalent_user_refs_to_rewrite;
pub use save::{
    document_has_raw_user_library_refs, document_uses_user_library_components,
    drawing_uses_user_library_components, embed_user_component, embed_user_component_in_document,
    embed_user_components_in_primitives, explode_user_components_for_save,
    explode_user_components_in_document, fold_user_components_in_document,
    fold_user_components_into_project, is_raw_user_library_ref,
    primitives_have_raw_user_library_refs, rewrite_equivalent_user_refs_to_project,
};

use crate::primitive::Primitive;
use serde::{Deserialize, Serialize};

pub const PROJECT_STEM: &str = "project";
pub const LOCAL_STEM: &str = "local";

const RESERVED_STEMS: &[&str] = &[PROJECT_STEM, "stdlib", "PCB", "lib1"];

pub fn sanitize_stem(raw: &str) -> String {
    let mut out: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if out.is_empty() {
        return "user".into();
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, 'L');
    }
    out
}

/// Alphanumeric-only key used to compare FidoCAD library prefixes that may contain spaces.
fn stem_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// `base`, or `base 2`, `base 3`… when it is taken.
fn unique_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(base) {
        return base.to_string();
    }
    let mut n = 2u32;
    loop {
        let name = format!("{base} {n}");
        if !taken(&name) {
            return name;
        }
        n += 1;
    }
}

/// Section names are written as `{name}` lines.
pub fn sanitize_section_name(raw: &str) -> String {
    raw.replace(|c: char| matches!(c, '{' | '}') || c.is_control(), "")
        .trim()
        .to_string()
}

fn normalized_stems_eq(a: &str, b: &str) -> bool {
    let ka = stem_key(a);
    !ka.is_empty() && ka == stem_key(b)
}

/// Filename without directory or `.fcl`, as used by FidoCadJ as the MC prefix.
pub fn fcl_filename_stem(filename: &str) -> String {
    let name = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(filename)
        .trim();
    if name.len() >= 4 && name[name.len() - 4..].eq_ignore_ascii_case(".fcl") {
        name[..name.len() - 4].trim().to_string()
    } else {
        name.to_string()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LibraryKind {
    #[default]
    Builtin,
    Project,
    Local,
}

impl LibraryKind {
    pub fn writable(self) -> bool {
        !matches!(self, Self::Builtin)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComponentDef {
    pub key: String,
    pub name: String,
    pub category: String,
    pub primitives: Vec<Primitive>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    pub file_stem: String,
    pub standard: bool,
    #[serde(default)]
    pub kind: LibraryKind,
    pub components: Vec<ComponentDef>,
    /// Categories in file order, including those with no component yet.
    #[serde(default)]
    pub sections: Vec<String>,
    /// Extra MC prefixes (typically the original `.fcl` filename when it differs from the title).
    #[serde(default)]
    pub aliases: Vec<String>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            name: String::new(),
            file_stem: String::new(),
            standard: false,
            kind: LibraryKind::Builtin,
            components: Vec::new(),
            sections: Vec::new(),
            aliases: Vec::new(),
        }
    }
}

impl Library {
    pub fn empty_project() -> Self {
        Self {
            name: "Project library".into(),
            file_stem: PROJECT_STEM.into(),
            standard: false,
            kind: LibraryKind::Project,
            components: Vec::new(),
            sections: Vec::new(),
            aliases: Vec::new(),
        }
    }

    pub fn empty_user(stem: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            file_stem: stem.into(),
            standard: false,
            kind: LibraryKind::Local,
            components: Vec::new(),
            sections: Vec::new(),
            aliases: Vec::new(),
        }
    }

    pub fn empty_local() -> Self {
        Self::empty_user(LOCAL_STEM, "Local library")
    }

    pub fn writable(&self) -> bool {
        self.kind.writable()
    }

    pub fn next_key(&self) -> String {
        let mut n = 1u32;
        loop {
            let key = format!("C{n:02}");
            if !self
                .components
                .iter()
                .any(|c| c.key.eq_ignore_ascii_case(&key))
            {
                return key;
            }
            n += 1;
        }
    }

    pub fn unique_display_name(&self, base: &str) -> String {
        unique_name(base, |name| self.components.iter().any(|c| c.name == name))
    }

    pub fn unique_section_name(&self, base: &str) -> String {
        unique_name(base, |name| self.has_section(name))
    }

    /// Every section, empty ones included. Components outside all of them have no category.
    pub fn section_names(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.sections.iter().map(String::as_str).collect();
        for c in &self.components {
            if !c.category.is_empty() && !out.contains(&c.category.as_str()) {
                out.push(&c.category);
            }
        }
        out
    }

    pub fn has_section(&self, name: &str) -> bool {
        self.section_names().contains(&name)
    }

    /// Components of one section, or outside every section when `section` is empty.
    pub fn components_in<'a>(
        &'a self,
        section: &'a str,
    ) -> impl Iterator<Item = &'a ComponentDef> + 'a {
        self.components
            .iter()
            .filter(move |c| c.category == section)
    }

    pub fn find(&self, key: &str) -> Option<&ComponentDef> {
        self.components
            .iter()
            .find(|c| c.key.eq_ignore_ascii_case(key))
    }

    pub fn find_mut(&mut self, key: &str) -> Option<&mut ComponentDef> {
        self.components
            .iter_mut()
            .find(|c| c.key.eq_ignore_ascii_case(key))
    }

    /// Record the `.fcl` filename as an extra lookup prefix when it differs from title/stem.
    pub fn add_filename_alias(&mut self, filename: &str) {
        let stem = fcl_filename_stem(filename);
        if stem.is_empty() {
            return;
        }
        if self.file_stem.eq_ignore_ascii_case(&stem) || self.name.eq_ignore_ascii_case(&stem) {
            return;
        }
        if self.aliases.iter().any(|a| a.eq_ignore_ascii_case(&stem)) {
            return;
        }
        self.aliases.push(stem);
    }

    fn prefix_candidates(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.file_stem.as_str())
            .chain(std::iter::once(self.name.as_str()))
            .chain(self.aliases.iter().map(String::as_str))
            .filter(|s| !s.is_empty())
    }

    /// MC prefixes this library answers to (stem, title, filename aliases).
    pub fn mc_prefixes(&self) -> Vec<String> {
        let mut out = Vec::new();
        for prefix in self.prefix_candidates() {
            if !out
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(prefix))
            {
                out.push(prefix.to_string());
            }
        }
        out
    }

    fn matches_mc_prefix_exact(&self, prefix: &str) -> bool {
        self.prefix_candidates()
            .any(|s| s.eq_ignore_ascii_case(prefix))
    }

    fn matches_mc_prefix_normalized(&self, prefix: &str) -> bool {
        self.prefix_candidates()
            .any(|s| normalized_stems_eq(s, prefix))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LibrarySet {
    pub libraries: Vec<Library>,
}

impl LibrarySet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, lib: Library) {
        self.libraries.push(lib);
    }

    pub fn ensure_user_libraries(&mut self) {
        if !self.has_stem(PROJECT_STEM) {
            self.add(Library::empty_project());
        }
    }

    pub fn has_stem(&self, stem: &str) -> bool {
        self.libraries
            .iter()
            .any(|l| l.file_stem.eq_ignore_ascii_case(stem))
    }

    pub fn library(&self, stem: &str) -> Option<&Library> {
        self.libraries
            .iter()
            .find(|l| l.file_stem.eq_ignore_ascii_case(stem))
    }

    pub fn library_mut(&mut self, stem: &str) -> Option<&mut Library> {
        self.libraries
            .iter_mut()
            .find(|l| l.file_stem.eq_ignore_ascii_case(stem))
    }

    pub fn project(&self) -> Option<&Library> {
        self.library(PROJECT_STEM)
    }

    pub fn project_mut(&mut self) -> Option<&mut Library> {
        self.library_mut(PROJECT_STEM)
    }

    pub fn local(&self) -> Option<&Library> {
        self.library(LOCAL_STEM)
    }

    pub fn local_mut(&mut self) -> Option<&mut Library> {
        self.library_mut(LOCAL_STEM)
    }

    pub fn set_project(&mut self, mut lib: Library) {
        lib.file_stem = PROJECT_STEM.into();
        lib.kind = LibraryKind::Project;
        lib.standard = false;
        if let Some(slot) = self.library_mut(PROJECT_STEM) {
            *slot = lib;
        } else {
            self.add(lib);
        }
    }

    pub fn set_local(&mut self, mut lib: Library) {
        lib.file_stem = LOCAL_STEM.into();
        lib.kind = LibraryKind::Local;
        lib.standard = false;
        if let Some(slot) = self.library_mut(LOCAL_STEM) {
            *slot = lib;
        } else {
            self.add(lib);
        }
    }

    pub fn user_libraries(&self) -> impl Iterator<Item = &Library> {
        self.libraries
            .iter()
            .filter(|l| l.kind == LibraryKind::Local)
    }

    pub fn user_libraries_cloned(&self) -> Vec<Library> {
        self.user_libraries().cloned().collect()
    }

    pub fn replace_user_libraries(&mut self, libs: Vec<Library>) {
        self.libraries.retain(|l| l.kind != LibraryKind::Local);
        for mut lib in libs {
            lib.kind = LibraryKind::Local;
            lib.standard = false;
            self.add(lib);
        }
    }

    pub fn remove_library(&mut self, stem: &str) -> bool {
        if stem.eq_ignore_ascii_case(PROJECT_STEM) {
            return false;
        }
        let before = self.libraries.len();
        self.libraries
            .retain(|l| !l.file_stem.eq_ignore_ascii_case(stem));
        before != self.libraries.len()
    }

    pub fn unique_library_title(&self, base: &str) -> String {
        unique_name(base, |name| self.libraries.iter().any(|l| l.name == name))
    }

    pub fn unique_stem(&self, desired: &str) -> String {
        self.unique_stem_excluding(desired, "")
    }

    pub fn unique_stem_excluding(&self, desired: &str, allow: &str) -> String {
        let base = desired.trim();
        let base = if base.is_empty() { "user" } else { base };
        if !self.stem_taken(base, allow) {
            return base.to_string();
        }
        let mut n = 2u32;
        loop {
            let candidate = format!("{base} {n}");
            if !self.stem_taken(&candidate, allow) {
                return candidate;
            }
            n += 1;
        }
    }

    fn stem_taken(&self, stem: &str, allow: &str) -> bool {
        if !allow.is_empty() && stem.eq_ignore_ascii_case(allow) {
            return false;
        }
        RESERVED_STEMS.iter().any(|r| r.eq_ignore_ascii_case(stem)) || self.has_stem(stem)
    }

    pub fn add_user_library(&mut self, mut lib: Library) -> String {
        lib.kind = LibraryKind::Local;
        lib.standard = false;
        let old_stem = if lib.file_stem.is_empty() {
            if lib.name.trim().is_empty() {
                "user".into()
            } else {
                lib.name.clone()
            }
        } else {
            lib.file_stem.clone()
        };
        let stem = self.unique_stem(&old_stem);
        if stem != old_stem {
            rewrite::rewrite_component_names_in_lib(&mut lib, &old_stem, &stem);
        }
        lib.file_stem = stem.clone();
        if lib.name.trim().is_empty() {
            lib.name = stem.clone();
        }
        self.add(lib);
        stem
    }

    pub fn lookup(&self, mc_name: &str) -> Option<(&Library, &ComponentDef)> {
        self.lookup_inner(mc_name, true)
    }

    /// Resolve `mc_name` without substituting an equivalent project-library copy.
    /// Prefix ties still prefer the project library.
    pub(super) fn lookup_raw(&self, mc_name: &str) -> Option<(&Library, &ComponentDef)> {
        self.lookup_inner(mc_name, false)
    }

    fn lookup_inner(
        &self,
        mc_name: &str,
        prefer_equivalent_project: bool,
    ) -> Option<(&Library, &ComponentDef)> {
        let name = mc_name.trim_start_matches('~');
        if let Some((lib_stem, key)) = name.split_once('.') {
            return self.lookup_prefixed(lib_stem, key, prefer_equivalent_project);
        }
        if let Some(idx) = self.unprefixed_index("stdlib", name) {
            return self.def_at(idx, name);
        }
        if let Some(idx) = self
            .libraries
            .iter()
            .position(|lib| lib.kind == LibraryKind::Project && lib.find(name).is_some())
        {
            return self.def_at(idx, name);
        }
        let idx = self.libraries.iter().position(|lib| {
            lib.kind != LibraryKind::Project
                && lib.file_stem != "stdlib"
                && lib.find(name).is_some()
        })?;
        let idx = self.maybe_equivalent_project(idx, name, prefer_equivalent_project);
        self.def_at(idx, name)
    }

    fn lookup_prefixed(
        &self,
        lib_stem: &str,
        key: &str,
        prefer_equivalent_project: bool,
    ) -> Option<(&Library, &ComponentDef)> {
        if let Some(idx) = self.prefixed_index(lib_stem, key, true, true) {
            return self.def_at(idx, key);
        }
        if let Some(idx) = self.prefixed_index(lib_stem, key, true, false) {
            let idx = self.maybe_equivalent_project(idx, key, prefer_equivalent_project);
            return self.def_at(idx, key);
        }
        if let Some(idx) = self.prefixed_index(lib_stem, key, false, true) {
            return self.def_at(idx, key);
        }
        if let Some(idx) = self.prefixed_index(lib_stem, key, false, false) {
            let idx = self.maybe_equivalent_project(idx, key, prefer_equivalent_project);
            return self.def_at(idx, key);
        }
        None
    }

    fn unprefixed_index(&self, stem: &str, key: &str) -> Option<usize> {
        self.libraries
            .iter()
            .position(|lib| lib.file_stem == stem && lib.find(key).is_some())
    }

    /// `exact` selects prefix equality vs alphanumeric normalization.
    /// `project_only` keeps libraries whose kind is [`LibraryKind::Project`].
    fn prefixed_index(
        &self,
        lib_stem: &str,
        key: &str,
        exact: bool,
        project_only: bool,
    ) -> Option<usize> {
        self.libraries.iter().position(|lib| {
            if project_only && lib.kind != LibraryKind::Project {
                return false;
            }
            let matches = if exact {
                lib.matches_mc_prefix_exact(lib_stem)
            } else {
                lib.matches_mc_prefix_normalized(lib_stem)
            };
            matches && lib.find(key).is_some()
        })
    }

    fn maybe_equivalent_project(&self, idx: usize, key: &str, prefer: bool) -> usize {
        if !prefer {
            return idx;
        }
        self.equivalent_project_index(idx, key).unwrap_or(idx)
    }

    /// When `idx` is a non-project hit, return the project library if it stores the same component.
    fn equivalent_project_index(&self, idx: usize, key: &str) -> Option<usize> {
        if self.libraries.get(idx)?.kind == LibraryKind::Project {
            return None;
        }
        let project_idx = self
            .libraries
            .iter()
            .position(|lib| lib.kind == LibraryKind::Project)?;
        if project_idx == idx {
            return None;
        }
        let (left, right) = if idx < project_idx {
            (idx, project_idx)
        } else {
            (project_idx, idx)
        };
        let (head, tail) = self.libraries.split_at(right);
        let left_def = head.get(left)?.find(key)?;
        let right_def = tail.first()?.find(key)?;
        let (user_def, project_def) = if idx < project_idx {
            (left_def, right_def)
        } else {
            (right_def, left_def)
        };
        if save::same_saved_component(user_def, project_def) {
            Some(project_idx)
        } else {
            None
        }
    }

    fn def_at(&self, idx: usize, key: &str) -> Option<(&Library, &ComponentDef)> {
        let lib = self.libraries.get(idx)?;
        Some((lib, lib.find(key)?))
    }

    pub fn is_standard(&self, mc_name: &str) -> bool {
        self.lookup(mc_name)
            .map(|(lib, _)| lib.standard)
            .unwrap_or(false)
    }

    pub fn is_writable_ref(&self, mc_name: &str) -> bool {
        self.lookup(mc_name)
            .map(|(lib, _)| lib.writable())
            .unwrap_or(false)
    }

    pub fn tree(&self) -> Vec<LibTreeNode> {
        self.libraries
            .iter()
            .map(|lib| {
                let category = |name: &str, section: &str| LibCategory {
                    name: name.to_string(),
                    components: lib
                        .components_in(section)
                        .map(|c| LibComponentItem {
                            key: c.key.clone(),
                            name: c.name.clone(),
                        })
                        .collect(),
                };
                // Any name can be a section of the project, so its loose components have none.
                let loose_name = match lib.kind {
                    LibraryKind::Project => "",
                    _ => lib.name.as_str(),
                };
                let loose = category(loose_name, "");
                let mut categories = Vec::new();
                if !loose.components.is_empty() {
                    categories.push(loose);
                }
                categories.extend(lib.section_names().into_iter().map(|s| category(s, s)));
                LibTreeNode {
                    stem: lib.file_stem.clone(),
                    title: lib.name.clone(),
                    standard: lib.standard,
                    kind: lib.kind,
                    writable: lib.writable(),
                    categories,
                }
            })
            .collect()
    }

    pub fn user_library_list(&self) -> Vec<UserLibraryInfo> {
        self.libraries
            .iter()
            .filter(|l| l.writable())
            .map(|l| UserLibraryInfo {
                stem: l.file_stem.clone(),
                title: l.name.clone(),
            })
            .collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibTreeNode {
    pub stem: String,
    pub title: String,
    pub standard: bool,
    pub kind: LibraryKind,
    pub writable: bool,
    pub categories: Vec<LibCategory>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibCategory {
    pub name: String,
    pub components: Vec<LibComponentItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibComponentItem {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserLibraryInfo {
    pub stem: String,
    pub title: String,
}

pub fn component_full_name(stem: &str, key: &str) -> String {
    if stem == "stdlib" {
        key.to_string()
    } else {
        format!("{stem}.{key}")
    }
}
