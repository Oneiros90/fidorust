//! One project library out of two.

use std::collections::HashSet;

use super::{component_full_name, Library, Renames, PROJECT_STEM};
use crate::naming::unique_name;

impl Library {
    /// Take in the components and the sections of another project library.
    ///
    /// Components whose key or title is taken get another one. Returns the new names of those
    /// with another key, already given to the instances inside the components.
    pub(crate) fn merge(&mut self, other: Library) -> Renames {
        let mut taken_keys: HashSet<String> = [&*self, &other]
            .iter()
            .flat_map(|lib| &lib.components)
            .map(|c| c.key.to_ascii_lowercase())
            .collect();
        let mut taken_names: HashSet<String> =
            self.components.iter().map(|c| c.name.clone()).collect();
        let mut keys = (1u32..).map(|n| format!("C{n:02}"));
        let mut renames = Renames::default();
        let mut added = Library {
            components: other.components,
            ..Library::default()
        };
        for def in &mut added.components {
            if self.find(&def.key).is_some() {
                let key = keys
                    .find(|key| taken_keys.insert(key.to_ascii_lowercase()))
                    .expect("fewer components than keys");
                renames.add(
                    &component_full_name(PROJECT_STEM, &def.key),
                    component_full_name(PROJECT_STEM, &key),
                );
                def.key = key;
            }
            def.name = unique_name(&def.name, |name| taken_names.contains(name));
            taken_names.insert(def.name.clone());
        }
        renames.apply_to_library(&mut added);
        self.components.append(&mut added.components);
        for section in other.sections {
            if !self.sections.contains(&section) {
                self.sections.push(section);
            }
        }
        renames
    }
}

#[cfg(test)]
mod tests {

    use crate::fcd::parse_library;
    use crate::primitive::component_names;

    #[test]
    fn taken_keys_and_names_are_replaced() {
        let mut lib = parse_library("[FIDOLIB project]\n{A}\n[C01 Relay]\nLI 0 0 1 1 0").unwrap();
        let other = "[FIDOLIB project]\n{A}\n{B}\n[c01 Relay]\nLI 0 0 1 1 0\n\
                     [C02 Pair]\nMC 0 0 0 0 project.C01\nMC 9 0 0 0 project.C02";
        let renames = lib.merge(parse_library(other).unwrap());
        assert_eq!(renames.get("project.C01"), Some("project.C03"));
        assert_eq!(renames.get("project.C02"), None);
        let titles: Vec<String> = lib
            .components
            .iter()
            .map(|c| format!("{} {}", c.key, c.name))
            .collect();
        assert_eq!(titles, ["C01 Relay", "C03 Relay 2", "C02 Pair"]);
        let inside: Vec<&str> = component_names(&lib.components[2].primitives).collect();
        assert_eq!(inside, ["project.C03", "project.C02"]);
        assert_eq!(lib.sections, ["A", "B"]);
    }
}
