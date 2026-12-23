//! Components that a drawing uses and no library has.

use std::collections::HashSet;

use super::{component_full_name, Library, LibrarySet};

/// Names of missing components, in lower case. Another component must not get one of them, or it
/// would take the place of the missing one.
#[derive(Debug, Default)]
pub struct MissingComponents(HashSet<String>);

impl MissingComponents {
    /// Those of `names` that are not in `libs`.
    pub fn among<'a>(names: impl Iterator<Item = &'a str>, libs: &LibrarySet) -> Self {
        let missing = names.filter(|name| libs.lookup(name).is_none());
        Self(missing.map(str::to_ascii_lowercase).collect())
    }

    /// Whether a component of `lib` with this `key` would answer to one of them. Names with no
    /// prefix are looked for in every library.
    pub fn has(&self, lib: &Library, key: &str) -> bool {
        let has = |name: &str| self.0.contains(&name.to_ascii_lowercase());
        let mut prefixes = lib.prefixes();
        has(key) || prefixes.any(|prefix| has(&component_full_name(prefix, key)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::parse_library;

    #[test]
    fn a_library_answers_to_all_its_names() {
        let mut libs = LibrarySet::new();
        libs.set_project(parse_library("[FIDOLIB project]\n[A One]\n").unwrap());
        let names = ["project.a", "Project.B", "my parts.C", "D", "elsewhere.E"];
        let missing = MissingComponents::among(names.into_iter(), &libs);
        let mine = Library::empty_user("mine", "My parts");
        let project = libs.project().unwrap();
        assert!(!missing.has(project, "A"), "it is there");
        assert!(missing.has(project, "b") && !missing.has(&mine, "b"));
        assert!(missing.has(&mine, "c") && !missing.has(project, "c"));
        assert!(missing.has(&mine, "d") && missing.has(project, "d"));
        assert!(!missing.has(&mine, "e"));
    }
}
