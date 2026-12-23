//! From component instances to their artwork.

use std::borrow::Cow;

use super::{ComponentDef, LibrarySet, Nesting};
use crate::geom::{Aabb, Transform};
use crate::labels::{compact_label_ids, LabelIds};
use crate::primitive::{ComponentRef, Primitive};

/// Artwork of a component placed by `xf`.
pub fn expand_component(def: &ComponentDef, xf: Transform, libs: &LibrarySet) -> Vec<Primitive> {
    let mut expansion = Expansion::new(libs, LabelIds::default());
    expansion.add_definition(def, xf);
    expansion.parts
}

/// `p`, or the artwork of the component it is an instance of.
pub fn artwork<'a>(p: &'a Primitive, libs: &LibrarySet) -> Cow<'a, [Primitive]> {
    if let Primitive::Component(c) = p {
        let mut expansion = Expansion::new(libs, LabelIds::default());
        if expansion.add_instance(c) {
            return Cow::Owned(expansion.parts);
        }
    }
    Cow::Borrowed(std::slice::from_ref(p))
}

pub fn expand_primitive(p: &Primitive, libs: &LibrarySet) -> Vec<Primitive> {
    artwork(p, libs).into_owned()
}

/// Collects the artwork of components, with those inside them.
struct Expansion<'a> {
    libs: &'a LibrarySet,
    nesting: Nesting<'a>,
    ids: LabelIds,
    parts: Vec<Primitive>,
}

impl<'a> Expansion<'a> {
    fn new(libs: &'a LibrarySet, ids: LabelIds) -> Self {
        Self {
            libs,
            nesting: Nesting::default(),
            ids,
            parts: Vec::new(),
        }
    }

    /// Returns `false`, with nothing done, when `c` is not in the libraries.
    fn add_instance(&mut self, c: &ComponentRef) -> bool {
        let Some((_, def)) = self.libs.lookup(&c.name) else {
            return false;
        };
        let start = self.parts.len();
        self.add_definition(def, c.transform());
        if !c.use_component_layers {
            for p in &mut self.parts[start..] {
                p.set_layer(c.layer);
            }
        }
        true
    }

    /// A component inside itself is left out.
    fn add_definition(&mut self, def: &'a ComponentDef, xf: Transform) {
        if !self.nesting.enter(def) {
            return;
        }
        let id_offset = self.ids.reserve(&def.primitives);
        for p in &def.primitives {
            let mut placed = p.clone();
            placed.apply_transform(xf);
            if let Primitive::Component(c) = &placed {
                if self.add_instance(c) {
                    continue;
                }
            }
            placed.set_label_id(p.label_id().map(|id| id_offset + id));
            self.parts.push(placed);
        }
        self.nesting.leave();
    }
}

/// Highest layer index actually drawn: the instance layer, or the definition
/// layers when the instance keeps them (`use_component_layers`).
pub fn max_used_layer_index(prims: &[Primitive], libs: &LibrarySet) -> usize {
    let highest = |p: &Primitive| {
        let parts = artwork(p, libs);
        parts.iter().map(|q| q.layer().index()).max()
    };
    let highest = |p: &Primitive| match p.assigned_layer() {
        Some(layer) => Some(layer.index()),
        None => highest(p),
    };
    prims.iter().filter_map(highest).max().unwrap_or(0)
}

/// World AABB of a primitive after expanding nested components.
pub fn expanded_aabb(p: &Primitive, libs: &LibrarySet) -> Aabb {
    let mut bb = Aabb::empty();
    for q in artwork(p, libs).iter() {
        bb.include_aabb(&q.aabb());
    }
    bb
}

/// The parts of `c`, an instance of `def`, that ties can involve, where they are drawn: the
/// primitives with a label id and the nested instances, which stay whole.
pub(crate) fn labelled_parts(c: &ComponentRef, def: &ComponentDef) -> Vec<Primitive> {
    let is_involved = |q: &&Primitive| q.label_id().is_some() || q.is_component();
    let place = |q: &Primitive| {
        let mut q = q.clone();
        q.apply_transform(c.transform());
        if !c.use_component_layers {
            q.set_layer(c.layer);
            if let Primitive::Component(nested) = &mut q {
                nested.use_component_layers = false;
            }
        }
        q
    };
    let involved = def.primitives.iter().filter(is_involved);
    involved.map(place).collect()
}

/// Replace the instances `pick` selects with their artwork. Ties inside the artwork are kept;
/// the one of a replaced instance ends with it. Returns, for each primitive of the new list, the
/// index it had or the one of the instance it comes from.
pub(crate) fn explode_where(
    prims: &mut Vec<Primitive>,
    libs: &LibrarySet,
    pick: impl Fn(usize, &ComponentRef) -> bool,
) -> Vec<usize> {
    let mut expansion = Expansion::new(libs, LabelIds::after(prims));
    let mut from = Vec::with_capacity(prims.len());
    for (i, p) in prims.drain(..).enumerate() {
        let is_exploded = match &p {
            Primitive::Component(c) => pick(i, c) && expansion.add_instance(c),
            _ => false,
        };
        if !is_exploded {
            expansion.parts.push(p);
        }
        from.resize(expansion.parts.len(), i);
    }
    *prims = expansion.parts;
    compact_label_ids(prims);
    from
}

/// Replace the instances of the components called `names` with their artwork.
pub(crate) fn explode_components(prims: &mut Vec<Primitive>, libs: &LibrarySet, names: &[String]) {
    explode_where(prims, libs, |_, c| {
        names.iter().any(|name| c.name.eq_ignore_ascii_case(name))
    });
}

/// Top-level `MC` names that do not resolve, with instance counts (case-insensitive grouping).
pub fn unresolved_components(prims: &[Primitive], libs: &LibrarySet) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for name in crate::primitive::component_names(prims) {
        if libs.lookup(name).is_some() {
            continue;
        }
        match counts
            .iter_mut()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
        {
            Some((_, count)) => *count += 1,
            None => counts.push((name.to_string(), 1)),
        }
    }
    counts.sort_by_key(|(name, _)| name.to_ascii_lowercase());
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::{parse_document, parse_library};
    use crate::layers::LayerId;

    fn libs(project: &str) -> LibrarySet {
        let mut set = LibrarySet::new();
        set.set_project(parse_library(&format!("[FIDOLIB project]\n{project}")).unwrap());
        set
    }

    fn sheet(body: &str) -> Vec<Primitive> {
        let mut doc = parse_document(&format!("[FIDOCAD]\n{body}")).unwrap();
        doc.sheets.remove(0).primitives
    }

    #[test]
    fn nested_components_are_placed_by_both_transforms() {
        let libs = libs(
            "[1 Inner]\nLI 100 100 110 100 2\n[2 Outer]\nMC 120 100 1 0 project.1\nLI 100 100 101 101 1",
        );
        let placed = sheet("MC 0 0 1 0 project.2");
        assert_eq!(
            expand_primitive(&placed[0], &libs),
            sheet("LI 0 20 -10 20 2\nLI 0 0 -1 1 1")
        );
        assert_eq!(max_used_layer_index(&placed, &libs), 2);
    }

    #[test]
    fn instance_layer_covers_the_ones_inside() {
        let libs = libs("[1 Inner]\nLI 100 100 110 100 2\n[2 Outer]\nMC 120 100 0 0 project.1");
        let mut c = ComponentRef::new("project.2", crate::geom::Point::new(0, 0));
        c.use_component_layers = false;
        c.layer = LayerId(3);
        let placed = Primitive::Component(c);
        assert_eq!(expand_primitive(&placed, &libs)[0].layer(), LayerId(3));
        assert_eq!(max_used_layer_index(&[placed], &libs), 3);
    }

    #[test]
    fn a_component_inside_itself_is_drawn_once() {
        let copies = "MC 101 100 0 0 project.1\n".repeat(20);
        let libs = libs(&format!(
            "[1 Self]\nLI 100 100 110 100 0\n{copies}\
             [2 Ping]\nLI 100 100 102 100\nMC 100 100 0 0 project.3\n\
             [3 Pong]\nLI 100 100 103 100\nMC 100 100 0 0 project.2\nMC 100 100 0 0 project.1"
        ));
        let expanded = |line: &str| expand_primitive(&sheet(line)[0], &libs);
        assert_eq!(expanded("MC 0 0 0 0 project.1"), sheet("LI 0 0 10 0"));
        assert_eq!(
            expanded("MC 0 0 0 0 project.2"),
            sheet("LI 0 0 2 0\nLI 0 0 3 0\nLI 0 0 10 0")
        );
    }

    #[test]
    fn the_same_component_can_be_there_many_times() {
        let libs = libs(
            "[1 Line]\nLI 100 100 110 100\n[2 Two]\nMC 100 100 0 0 project.1\n\
             MC 100 105 0 0 project.1\n[3 Three]\nMC 100 100 0 0 project.2\nMC 100 90 0 0 project.1",
        );
        let placed = sheet("MC 0 0 0 0 project.3");
        assert_eq!(
            expand_primitive(&placed[0], &libs),
            sheet("LI 0 0 10 0\nLI 0 5 10 5\nLI 0 -10 10 -10")
        );
    }

    #[test]
    fn components_can_be_deep_inside_others() {
        let shells = (1..20).map(|n| format!("[{n} Shell]\nMC 100 100 0 0 project.{}\n", n + 1));
        let libs = libs(&format!(
            "{}[20 Core]\nLI 100 100 110 100",
            shells.collect::<String>()
        ));
        let placed = sheet("MC 0 0 0 0 project.1");
        assert_eq!(expand_primitive(&placed[0], &libs), sheet("LI 0 0 10 0"));
    }

    #[test]
    fn explosion_reports_where_each_part_comes_from() {
        let libs = libs("[1 Two]\nLI 100 100 110 100 0\nLI 100 100 100 110 0");
        let mut prims = sheet("LI 0 0 1 1 0\nMC 0 0 0 0 project.1\nMC 5 5 0 0 project.9");
        let from = explode_where(&mut prims, &libs, |_, _| true);
        assert_eq!(from, [0, 1, 1, 2]);
        assert!(prims[3].is_component(), "unknown components stay");
        assert_eq!(
            unresolved_components(&prims, &libs),
            [("project.9".to_string(), 1)]
        );
    }

    #[test]
    fn components_explode_by_name() {
        let libs = libs("[1 Gone]\nLI 100 100 110 100 0\n[2 Kept]\nLI 100 100 100 110 0");
        let mut prims = sheet("MC 0 0 0 0 Project.1\nMC 0 0 0 0 project.2");
        explode_components(&mut prims, &libs, &["project.1".into()]);
        assert_eq!(prims[0], sheet("LI 0 0 10 0 0")[0]);
        assert!(prims[1].is_component());
    }
}
