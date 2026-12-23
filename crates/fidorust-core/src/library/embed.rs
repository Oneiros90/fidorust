//! Copies of user-library components in the project library, so that a drawing carries with it
//! all it needs.

use std::collections::HashSet;

use super::{component_full_name, ComponentDef, LibraryKind, LibrarySet, Renames, PROJECT_STEM};
use crate::document::Document;
use crate::primitive::component_names;

/// Names of the components placed on the sheets and inside those of the project library.
pub fn placed_names<'a>(doc: &'a Document, libs: &'a LibrarySet) -> impl Iterator<Item = &'a str> {
    let sheets = doc.sheets.iter().map(|sheet| &sheet.primitives);
    let project = libs.project().into_iter();
    let defs = project.flat_map(|lib| lib.components.iter().map(|def| &def.primitives));
    sheets.chain(defs).flat_map(|prims| component_names(prims))
}

/// Copy into the project library the user components called `names`, with those inside them.
///
/// Returns the names of the copies, already given to what the project library contains. User
/// libraries are not touched.
pub fn embed_user_components<S: AsRef<str>>(libs: &mut LibrarySet, names: &[S]) -> Renames {
    libs.ensure_project();
    let mut reachable = Reachable::default();
    for name in names {
        reachable.follow(name.as_ref(), libs);
    }
    let mut renames = Renames::default();
    let Some(project) = libs.project_mut() else {
        return renames;
    };
    for UserComponent { def, names, .. } in reachable.found {
        let key = match project.find(&def.key) {
            Some(existing) if existing.is_copy_of(&def) => existing.key.clone(),
            existing => {
                let key = existing.map_or(def.key.clone(), |_| project.next_key());
                project.components.push(ComponentDef {
                    key: key.clone(),
                    // Sections belong to one library: the copy starts outside those of this one.
                    category: String::new(),
                    ..def
                });
                key
            }
        };
        let copy = component_full_name(PROJECT_STEM, &key);
        for name in names.iter().filter(|n| !n.eq_ignore_ascii_case(&copy)) {
            renames.add(name, copy.clone());
        }
    }
    renames.apply_to_library(project);
    renames
}

struct UserComponent {
    stem: String,
    def: ComponentDef,
    /// Every way to call it.
    names: Vec<String>,
}

/// User components found by following names into definitions, from the outside in.
#[derive(Default)]
struct Reachable {
    found: Vec<UserComponent>,
    /// Keys of the project components already looked into.
    visited: HashSet<String>,
}

impl Reachable {
    fn follow(&mut self, name: &str, libs: &LibrarySet) {
        let Some((lib, def)) = libs.lookup_original(name) else {
            return;
        };
        match lib.kind {
            LibraryKind::Builtin => return,
            LibraryKind::Project => {
                if !self.visited.insert(def.key.clone()) {
                    return;
                }
            }
            LibraryKind::Local => {
                let is_same =
                    |c: &&mut UserComponent| c.stem == lib.file_stem && c.def.key == def.key;
                if let Some(known) = self.found.iter_mut().find(is_same) {
                    known.names.push(name.to_string());
                    return;
                }
                let prefixed = lib.prefixes().map(|p| component_full_name(p, &def.key));
                self.found.push(UserComponent {
                    stem: lib.file_stem.clone(),
                    def: def.clone(),
                    names: prefixed.chain([name.to_string()]).collect(),
                });
            }
        }
        for nested in component_names(&def.primitives) {
            self.follow(nested, libs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::parse_library;
    use crate::library::Library;

    fn libs(project: &str, user: &str) -> LibrarySet {
        let mut set = LibrarySet::new();
        set.set_project(parse_library(&format!("[FIDOLIB project]\n{project}")).unwrap());
        let user = parse_library(&format!("[FIDOLIB Mine]\n{user}")).unwrap();
        set.add_user_library(user);
        set
    }

    fn project_components(set: &LibrarySet) -> Vec<(&str, Vec<&str>)> {
        let project: &Library = set.project().unwrap();
        let defs = project.components.iter();
        defs.map(|def| (def.key.as_str(), component_names(&def.primitives).collect()))
            .collect()
    }

    #[test]
    fn nested_components_come_along() {
        let mut set = libs("", "{S}\n[1 A]\nMC 0 0 0 0 Mine.2\n[2 B]\nLI 0 0 1 1 0");
        let renames = embed_user_components(&mut set, &["mine.1"]);
        assert_eq!(renames.get("Mine.1"), Some("project.1"));
        assert_eq!(
            project_components(&set),
            [("1", vec!["project.2"]), ("2", vec![])]
        );
        assert!(set.project().unwrap().sections.is_empty());
        let renames = embed_user_components(&mut set, &["Mine.1"]);
        assert_eq!(project_components(&set).len(), 2, "the copies are there");
        assert_eq!(renames.get("Mine.2"), Some("project.2"));
    }

    #[test]
    fn taken_keys_are_replaced() {
        let mut set = libs("[1 Other]\nLI 0 0 9 9 0", "[1 A]\nLI 0 0 1 1 0");
        let renames = embed_user_components(&mut set, &["Mine.1"]);
        assert_eq!(renames.get("Mine.1"), Some("project.C01"));
        assert!(embed_user_components(&mut set, &["project.1"]).is_empty());
    }

    #[test]
    fn components_inside_each_other_are_followed_once() {
        let mut set = libs(
            "[1 A]\nMC 0 0 0 0 project.2\n[2 B]\nMC 0 0 0 0 project.1\nMC 0 0 0 0 Mine.1",
            "[1 C]\nMC 0 0 0 0 Mine.1",
        );
        let renames = embed_user_components(&mut set, &["project.1"]);
        assert_eq!(renames.get("Mine.1"), Some("project.C01"));
        assert_eq!(
            project_components(&set)[1..],
            [
                ("2", vec!["project.1", "project.C01"]),
                ("C01", vec!["project.C01"])
            ]
        );
    }
}
