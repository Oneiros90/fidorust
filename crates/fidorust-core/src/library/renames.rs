//! New names for the components already placed.

use std::collections::HashMap;

use super::Library;
use crate::primitive::Primitive;

/// New `MC` names by old name, whatever its case. They are given in one pass, so that chained
/// ones (`C01` → `C03`, `C03` → `C04`) do not collide.
#[derive(Clone, Debug, Default)]
pub struct Renames {
    by_lowercase: HashMap<String, String>,
}

impl Renames {
    pub fn one(from: &str, to: &str) -> Self {
        let mut renames = Self::default();
        renames.add(from, to.to_string());
        renames
    }

    /// The first new name given to `from` stays.
    pub fn add(&mut self, from: &str, to: String) {
        self.by_lowercase
            .entry(from.to_ascii_lowercase())
            .or_insert(to);
    }

    pub fn is_empty(&self) -> bool {
        self.by_lowercase.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.by_lowercase
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }

    pub fn apply(&self, prims: &mut [Primitive]) {
        if self.is_empty() {
            return;
        }
        for p in prims {
            if let Primitive::Component(c) = p {
                if let Some(to) = self.get(&c.name) {
                    c.name = to.to_string();
                }
            }
        }
    }

    pub fn apply_to_library(&self, lib: &mut Library) {
        for def in &mut lib.components {
            self.apply(&mut def.primitives);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::primitive::{component_names, ComponentRef};

    #[test]
    fn chained_renames_do_not_collide() {
        let mut renames = Renames::one("p.C01", "p.C03");
        renames.add("P.c03", "p.C04".into());
        renames.add("p.C01", "ignored".into());
        let mut prims = ["P.C01", "p.c03", "p.C05"]
            .map(|name| Primitive::Component(ComponentRef::new(name, Point::new(0, 0))));
        renames.apply(&mut prims);
        let names: Vec<&str> = component_names(&prims).collect();
        assert_eq!(names, ["p.C03", "p.C04", "p.C05"]);
    }
}
