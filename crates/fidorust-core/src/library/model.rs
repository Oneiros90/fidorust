//! One library and its components.

use super::{MissingComponents, PROJECT_STEM};
use crate::naming::unique_name;
use crate::primitive::{macro_code, Primitive};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LibraryKind {
    /// Comes with the program.
    #[default]
    Builtin,
    /// Saved in the drawing.
    Project,
    /// Saved on the computer of the user.
    Local,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentDef {
    pub key: String,
    pub name: String,
    /// Section, empty when the component is outside all of them.
    pub category: String,
    pub primitives: Vec<Primitive>,
}

impl ComponentDef {
    /// Same key, name and body. Nested `MC` names compare by macro code, so `Lib.C01` and
    /// `project.C01` match.
    pub(super) fn is_copy_of(&self, other: &Self) -> bool {
        self.key.eq_ignore_ascii_case(&other.key)
            && self.name == other.name
            && self.primitives.len() == other.primitives.len()
            && self
                .primitives
                .iter()
                .zip(&other.primitives)
                .all(|(a, b)| same_but_for_prefix(a, b))
    }
}

fn same_but_for_prefix(a: &Primitive, b: &Primitive) -> bool {
    let (Primitive::Component(a), Primitive::Component(b)) = (a, b) else {
        return a == b;
    };
    macro_code(&a.name).eq_ignore_ascii_case(macro_code(&b.name))
        && a.pos == b.pos
        && a.rotations == b.rotations
        && a.mirrored == b.mirrored
        && a.standard == b.standard
        && a.layer == b.layer
        && a.use_component_layers == b.use_component_layers
        && a.label_id == b.label_id
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// Title.
    pub name: String,
    /// Identifies the library, and is the usual prefix of its components.
    pub file_stem: String,
    pub standard: bool,
    pub kind: LibraryKind,
    pub components: Vec<ComponentDef>,
    /// Categories in file order, including those with no component yet.
    pub sections: Vec<String>,
    /// Extra `MC` prefixes (typically the original `.fcl` filename when it differs from the title).
    pub aliases: Vec<String>,
}

impl Library {
    pub fn empty_project() -> Self {
        let name = "Project library".into();
        Self {
            name,
            ..Self::default()
        }
        .into_project()
    }

    pub fn empty_user(stem: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            file_stem: stem.into(),
            kind: LibraryKind::Local,
            ..Self::default()
        }
    }

    pub fn into_project(self) -> Self {
        Self {
            file_stem: PROJECT_STEM.into(),
            kind: LibraryKind::Project,
            standard: false,
            ..self
        }
    }

    pub fn writable(&self) -> bool {
        self.kind != LibraryKind::Builtin
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty() && self.sections.is_empty()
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

    pub(crate) fn remove(&mut self, key: &str) {
        self.components.retain(|c| !c.key.eq_ignore_ascii_case(key));
    }

    /// First free key of `C01`, `C02`, …
    pub fn next_key(&self, missing: &MissingComponents) -> String {
        (1u32..)
            .map(|n| format!("C{n:02}"))
            .find(|key| self.is_free(key, missing))
            .expect("fewer components than keys")
    }

    /// Key for a component that comes from another library: `key`, when it is free.
    pub fn key_for_copy(&self, key: &str, missing: &MissingComponents) -> String {
        if self.is_free(key, missing) {
            key.to_string()
        } else {
            self.next_key(missing)
        }
    }

    fn is_free(&self, key: &str, missing: &MissingComponents) -> bool {
        self.find(key).is_none() && !missing.has(self, key)
    }

    pub fn unique_display_name(&self, base: &str) -> String {
        unique_name(base, |name| self.components.iter().any(|c| c.name == name))
    }

    pub fn unique_section_name(&self, base: &str) -> String {
        unique_name(base, |name| self.has_section(name))
    }

    /// Every section, empty ones included.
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

    /// `MC` prefixes this library answers to: stem, title, filenames.
    pub(super) fn prefixes(&self) -> impl Iterator<Item = &str> {
        [&self.file_stem, &self.name]
            .into_iter()
            .chain(&self.aliases)
            .map(String::as_str)
            .filter(|prefix| !prefix.is_empty())
    }

    /// Record the `.fcl` filename as an extra prefix when it differs from the others.
    pub fn add_filename_alias(&mut self, filename: &str) {
        let stem = fcl_filename_stem(filename);
        if !stem.is_empty() && !self.prefixes().any(|p| p.eq_ignore_ascii_case(stem)) {
            self.aliases.push(stem.to_string());
        }
    }
}

/// Filename without directory or `.fcl`, as used by FidoCadJ as the `MC` prefix.
fn fcl_filename_stem(filename: &str) -> &str {
    let name = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("fcl") => stem.trim(),
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::primitive::ComponentRef;

    fn def(key: &str, category: &str, nested: &str) -> ComponentDef {
        let nested = ComponentRef::new(nested, Point::new(1, 2));
        ComponentDef {
            key: key.into(),
            name: "Name".into(),
            category: category.into(),
            primitives: vec![Primitive::Component(nested)],
        }
    }

    #[test]
    fn filename_alias_is_added_once() {
        assert_eq!(fcl_filename_stem("C:\\libs\\My lib .FCL"), "My lib");
        assert_eq!(fcl_filename_stem("a/b.fcl.txt"), "b.fcl.txt");
        let mut lib = Library::empty_user("stem", "Title");
        for filename in ["Stem.fcl", "title", ".fcl", "Other.fcl", "dir/other.fcl"] {
            lib.add_filename_alias(filename);
        }
        assert_eq!(lib.aliases, ["Other"]);
        assert_eq!(
            lib.prefixes().collect::<Vec<_>>(),
            ["stem", "Title", "Other"]
        );
    }

    #[test]
    fn first_free_key() {
        let none = MissingComponents::default();
        let mut lib = Library::empty_project();
        assert_eq!(lib.next_key(&none), "C01");
        lib.components = ["c01", "C03"].map(|key| def(key, "", "080")).into();
        assert_eq!(lib.next_key(&none), "C02");
        lib.remove("C01");
        assert_eq!(lib.next_key(&none), "C01");
    }

    #[test]
    fn sections_of_components_follow_the_listed_ones() {
        let mut lib = Library::empty_project();
        assert!(lib.is_empty());
        lib.sections = vec!["Empty".into()];
        assert!(!lib.is_empty());
        lib.components = vec![def("1", "ICs", "080"), def("2", "", "080")];
        assert_eq!(lib.section_names(), ["Empty", "ICs"]);
        assert_eq!(lib.components_in("").count(), 1);
        assert_eq!(lib.unique_section_name("ICs"), "ICs 2");
    }

    #[test]
    fn copies_can_have_other_prefixes_inside() {
        let original = def("C01", "", "Mine.C02");
        assert!(original.is_copy_of(&def("c01", "Section", "project.c02")));
        assert!(!original.is_copy_of(&def("C01", "", "project.C03")));
        assert!(!original.is_copy_of(&def("C04", "", "Mine.C02")));
    }
}
