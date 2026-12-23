//! The libraries at hand, and how the name of a component leads to its definition.

use super::{component_full_name, ComponentDef, Library, LibraryKind, Renames};
use super::{PROJECT_STEM, STDLIB_STEM};
use crate::naming::unique_name;

/// Stems a user library cannot have: those of the other libraries.
const RESERVED_STEMS: [&str; 4] = [PROJECT_STEM, STDLIB_STEM, "PCB", "lib1"];

/// Alphanumeric-only form of a prefix: FidoCAD programs differ in how they write spaces.
fn normalized(prefix: &str) -> String {
    prefix
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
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

    pub fn ensure_project(&mut self) {
        if self.project().is_none() {
            self.add(Library::empty_project());
        }
    }

    pub fn set_project(&mut self, lib: Library) {
        let lib = lib.into_project();
        match self.project_mut() {
            Some(project) => *project = lib,
            None => self.add(lib),
        }
    }

    pub fn user_libraries(&self) -> impl Iterator<Item = &Library> {
        self.libraries
            .iter()
            .filter(|l| l.kind == LibraryKind::Local)
    }

    pub(crate) fn clear_user_libraries(&mut self) {
        self.libraries.retain(|l| l.kind != LibraryKind::Local);
    }

    /// The libraries that can change.
    pub(crate) fn writable(&self) -> impl Iterator<Item = &Library> {
        self.libraries.iter().filter(|l| l.writable())
    }

    /// Bring back the libraries that [`Self::writable`] gave.
    pub(crate) fn restore_writable(&mut self, libs: Vec<Library>) {
        self.libraries.retain(|l| !l.writable());
        self.libraries.extend(libs);
    }

    pub(crate) fn remove(&mut self, stem: &str) {
        self.libraries
            .retain(|l| !l.file_stem.eq_ignore_ascii_case(stem));
    }

    pub fn unique_library_title(&self, base: &str) -> String {
        unique_name(base, |name| self.libraries.iter().any(|l| l.name == name))
    }

    pub fn unique_stem(&self, desired: &str) -> String {
        let base = match desired.trim() {
            "" => "user",
            stem => stem,
        };
        unique_name(base, |stem| {
            RESERVED_STEMS.iter().any(|r| r.eq_ignore_ascii_case(stem))
                || self.library(stem).is_some()
        })
    }

    /// Add `lib`, giving it another stem when its own is taken. Returns the stem.
    pub fn add_user_library(&mut self, mut lib: Library) -> String {
        lib.kind = LibraryKind::Local;
        lib.standard = false;
        let old_stem = [&lib.file_stem, &lib.name]
            .into_iter()
            .find(|s| !s.trim().is_empty())
            .map_or("user", String::as_str)
            .to_string();
        let stem = self.unique_stem(&old_stem);
        if stem != old_stem {
            let mut renames = Renames::default();
            for def in &lib.components {
                renames.add(
                    &component_full_name(&old_stem, &def.key),
                    component_full_name(&stem, &def.key),
                );
            }
            renames.apply_to_library(&mut lib);
        }
        lib.file_stem.clone_from(&stem);
        if lib.name.trim().is_empty() {
            lib.name.clone_from(&stem);
        }
        self.add(lib);
        stem
    }

    /// Definition behind the name in an `MC` line. A component of a user library gives way to its
    /// copy in the project library.
    pub fn lookup(&self, mc_name: &str) -> Option<(&Library, &ComponentDef)> {
        let found = self.lookup_original(mc_name)?;
        let (lib, def) = found;
        if lib.kind == LibraryKind::Project
            || (lib.file_stem == STDLIB_STEM && !mc_name.contains('.'))
        {
            return Some(found);
        }
        let project = self
            .libraries
            .iter()
            .find(|l| l.kind == LibraryKind::Project);
        let copy = project
            .and_then(|project| Some((project, project.find(&def.key)?)))
            .filter(|(_, copy)| def.is_copy_of(copy));
        copy.or(Some(found))
    }

    /// Like [`Self::lookup`], for whom needs to know that the name is not that of the copy.
    ///
    /// Names with a prefix belong to the library that has it, whether as it is or
    /// [`normalized`]; the others to the standard library, or to any. The project library comes
    /// before the others.
    pub(super) fn lookup_original(&self, mc_name: &str) -> Option<(&Library, &ComponentDef)> {
        let name = mc_name.trim_start_matches('~');
        let Some((prefix, key)) = name.split_once('.') else {
            return self
                .find_where(name, |lib| lib.file_stem == STDLIB_STEM)
                .or_else(|| self.find_where(name, |_| true));
        };
        let has_prefix = |lib: &Library| lib.prefixes().any(|p| p.eq_ignore_ascii_case(prefix));
        self.find_where(key, has_prefix).or_else(|| {
            let prefix = normalized(prefix);
            self.find_where(key, |lib| {
                !prefix.is_empty() && lib.prefixes().any(|p| normalized(p) == prefix)
            })
        })
    }

    fn find_where(
        &self,
        key: &str,
        accepts: impl Fn(&Library) -> bool,
    ) -> Option<(&Library, &ComponentDef)> {
        let is_project = |lib: &&Library| lib.kind == LibraryKind::Project;
        let find = |lib| accepts(lib).then(|| Some((lib, lib.find(key)?))).flatten();
        let mut project_first = self
            .libraries
            .iter()
            .filter(is_project)
            .chain(self.libraries.iter().filter(|lib| !is_project(lib)));
        project_first.find_map(find)
    }

    /// True when `mc_name` is a component of a user library, even with a copy in the project.
    pub fn is_user_component(&self, mc_name: &str) -> bool {
        self.lookup_original(mc_name)
            .is_some_and(|(lib, _)| lib.kind == LibraryKind::Local)
    }

    pub fn is_standard(&self, mc_name: &str) -> bool {
        self.lookup(mc_name).is_some_and(|(lib, _)| lib.standard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::parse_library;

    fn library(stem: &str, title: &str, kind: LibraryKind, body: &str) -> Library {
        let lib = parse_library(&format!("[FIDOLIB {title}]\n{body}")).unwrap();
        Library {
            file_stem: stem.into(),
            kind,
            ..lib
        }
    }

    fn set() -> LibrarySet {
        use LibraryKind::{Builtin, Local, Project};
        let libraries = vec![
            library("stdlib", "Standard", Builtin, "[1 Std]\nLI 0 0 1 1 0"),
            library(
                "Mine",
                "My parts",
                Local,
                "[1 A]\nLI 0 0 2 2 0\n[2 B]\nLI 0 0 3 3 0\n[3 C]\nLI 0 0 4 4 0",
            ),
            library(
                "project",
                "x",
                Project,
                "[2 B]\nLI 0 0 3 3 0\n[3 Other]\nLI 0 0 4 4 0",
            ),
        ];
        LibrarySet { libraries }
    }

    /// Stem and name of what `name` leads to.
    fn found<'a>(set: &'a LibrarySet, name: &str) -> Option<(&'a str, &'a str)> {
        let (lib, def) = set.lookup(name)?;
        Some((&lib.file_stem, &def.name))
    }

    #[test]
    fn plain_names_are_standard_then_of_the_project_then_of_any_library() {
        let mut set = set();
        assert_eq!(found(&set, "1"), Some(("stdlib", "Std")));
        assert_eq!(found(&set, "~1"), Some(("stdlib", "Std")));
        assert_eq!(found(&set, "3"), Some(("project", "Other")));
        set.remove("project");
        assert_eq!(found(&set, "3"), Some(("Mine", "C")));
        assert_eq!(found(&set, "4"), None);
    }

    #[test]
    fn prefixes_are_stems_or_titles_however_written() {
        let set = set();
        for prefix in ["Mine", "MINE", "My parts", "myparts", "My_Parts"] {
            let name = format!("{prefix}.1");
            assert_eq!(found(&set, &name), Some(("Mine", "A")), "{name}");
        }
        assert_eq!(found(&set, "Other.1"), None);
        assert_eq!(found(&set, " .1"), None);
    }

    #[test]
    fn project_copy_stands_in_for_the_user_component() {
        let set = set();
        assert_eq!(found(&set, "Mine.2"), Some(("project", "B")));
        assert_eq!(found(&set, "Mine.3"), Some(("Mine", "C")), "not a copy");
        assert!(set.is_user_component("Mine.2"));
        assert!(!set.is_user_component("project.2"));
        assert!(!set.is_user_component("1"));
    }

    #[test]
    fn added_libraries_get_a_free_stem_and_keep_their_nested_names() {
        let mut set = set();
        let body = "[1 A]\nMC 0 0 0 0 mine.2\nMC 0 0 0 0 Mine.9\n[2 B]\nLI 0 0 1 1 0";
        let lib = library("Mine", "Copy", LibraryKind::Builtin, body);
        assert_eq!(set.add_user_library(lib), "Mine 2");
        let (lib, def) = set.lookup("Mine 2.1").unwrap();
        assert_eq!(lib.kind, LibraryKind::Local);
        let nested: Vec<&str> = crate::primitive::component_names(&def.primitives).collect();
        assert_eq!(nested, ["Mine 2.2", "Mine.9"]);
        assert_eq!(set.add_user_library(Library::default()), "user");
        assert_eq!(set.library("user").unwrap().name, "user");
        assert_eq!(set.unique_stem(" pcb "), "pcb 2");
    }
}
