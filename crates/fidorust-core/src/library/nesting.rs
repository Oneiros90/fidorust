//! Components inside other components.

use std::collections::HashSet;

use super::{ComponentDef, LibrarySet};
use crate::consts::COMPONENT_MAX_DEPTH;
use crate::primitive::component_names;

/// The definitions that a part is inside of, from the outermost on.
#[derive(Default)]
pub(crate) struct Nesting<'a>(Vec<&'a ComponentDef>);

impl<'a> Nesting<'a> {
    /// Go into `def`. False when it is already around: a component inside itself never ends.
    pub fn enter(&mut self, def: &'a ComponentDef) -> bool {
        let is_new = !self.0.iter().any(|outer| std::ptr::eq(*outer, def));
        let enters = is_new && self.0.len() < COMPONENT_MAX_DEPTH;
        if enters {
            self.0.push(def);
        }
        enters
    }

    pub fn leave(&mut self) {
        self.0.pop();
    }
}

impl LibrarySet {
    /// Whether the component called `name` is `target`, or has it inside.
    pub(crate) fn leads_to(&self, name: &str, target: &ComponentDef) -> bool {
        let mut seen: HashSet<*const ComponentDef> = HashSet::new();
        let mut names = vec![name];
        while let Some(name) = names.pop() {
            // A component of a user library, and its copy in the project library.
            let found = [self.lookup_original(name), self.lookup(name)];
            for (_, def) in found.into_iter().flatten() {
                if std::ptr::eq(def, target) {
                    return true;
                }
                if seen.insert(def) {
                    names.extend(component_names(&def.primitives));
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::parse_library;

    #[test]
    fn components_are_followed_through_the_others() {
        let mut libs = LibrarySet::new();
        let project = "[FIDOLIB project]\n[A One]\nMC 0 0 0 0 project.B\nMC 0 0 0 0 project.A\n\
                       [B Two]\nMC 0 0 0 0 PROJECT.c\nMC 0 0 0 0 nowhere.1\n[C Three]\nLI 0 0 1 1\n";
        libs.set_project(parse_library(project).unwrap());
        let leads = |from: &str, to: &str| {
            let to = libs.project().and_then(|lib| lib.find(to)).unwrap();
            libs.leads_to(from, to)
        };
        assert!(leads("project.A", "A"));
        assert!(leads("project.A", "C"));
        assert!(!leads("project.C", "A"));
        assert!(!leads("nowhere.1", "A"));
    }
}
