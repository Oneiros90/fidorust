//! From component instances to their artwork.

use std::borrow::Cow;

use super::{ComponentDef, LibrarySet};
use crate::consts::COMPONENT_MAX_DEPTH;
use crate::document::Document;
use crate::geom::{Aabb, Transform};
use crate::labels::{compact_label_ids, LabelIds};
use crate::primitive::{ComponentRef, Primitive};

/// Artwork of a component placed by `xf`.
pub fn expand_component(def: &ComponentDef, xf: Transform, libs: &LibrarySet) -> Vec<Primitive> {
    let mut out = Vec::new();
    push_definition(def, xf, libs, 0, &mut LabelIds::default(), &mut out);
    out
}

/// `p`, or the artwork of the component it is an instance of.
pub fn artwork<'a>(p: &'a Primitive, libs: &LibrarySet) -> Cow<'a, [Primitive]> {
    let mut out = Vec::new();
    match p {
        Primitive::Component(c)
            if push_instance(c, libs, 0, &mut LabelIds::default(), &mut out) =>
        {
            Cow::Owned(out)
        }
        _ => Cow::Borrowed(std::slice::from_ref(p)),
    }
}

pub fn expand_primitive(p: &Primitive, libs: &LibrarySet) -> Vec<Primitive> {
    artwork(p, libs).into_owned()
}

/// Returns `false`, with nothing done, when `c` is not in the libraries.
fn push_instance(
    c: &ComponentRef,
    libs: &LibrarySet,
    depth: u8,
    ids: &mut LabelIds,
    out: &mut Vec<Primitive>,
) -> bool {
    let Some((_, def)) = libs.lookup(&c.name) else {
        return false;
    };
    let start = out.len();
    push_definition(def, c.transform(), libs, depth, ids, out);
    if !c.use_component_layers {
        for p in &mut out[start..] {
            p.set_layer(c.layer);
        }
    }
    true
}

/// Components can contain each other: `depth` puts an end to it.
fn push_definition(
    def: &ComponentDef,
    xf: Transform,
    libs: &LibrarySet,
    depth: u8,
    ids: &mut LabelIds,
    out: &mut Vec<Primitive>,
) {
    if depth > COMPONENT_MAX_DEPTH {
        return;
    }
    let id_offset = ids.reserve(&def.primitives);
    for p in &def.primitives {
        let mut placed = p.clone();
        placed.apply_transform(xf);
        if let Primitive::Component(c) = &placed {
            if push_instance(c, libs, depth + 1, ids, out) {
                continue;
            }
        }
        placed.set_label_id(p.label_id().map(|id| id_offset + id));
        out.push(placed);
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

/// The parts of an instance that ties can involve, where they are drawn: the primitives with a
/// label id and the nested instances, which stay whole. Empty for anything else.
pub(crate) fn labelled_parts(p: &Primitive, libs: &LibrarySet) -> Vec<Primitive> {
    let Primitive::Component(c) = p else {
        return Vec::new();
    };
    let Some((_, def)) = libs.lookup(&c.name) else {
        return Vec::new();
    };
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
    let mut ids = LabelIds::after(prims);
    let mut out = Vec::with_capacity(prims.len());
    let mut from = Vec::with_capacity(prims.len());
    for (i, p) in prims.drain(..).enumerate() {
        let is_exploded = match &p {
            Primitive::Component(c) => pick(i, c) && push_instance(c, libs, 0, &mut ids, &mut out),
            _ => false,
        };
        if !is_exploded {
            out.push(p);
        }
        from.resize(out.len(), i);
    }
    compact_label_ids(&mut out);
    *prims = out;
    from
}

/// Replace the instances of the components called `names` with their artwork, on the sheets and
/// in every library.
pub(crate) fn explode_components(doc: &mut Document, libs: &mut LibrarySet, names: &[String]) {
    let known = libs.clone();
    let explode = |prims: &mut Vec<Primitive>| {
        explode_where(prims, &known, |_, c| {
            names.iter().any(|name| c.name.eq_ignore_ascii_case(name))
        });
    };
    for def in libs.libraries.iter_mut().flat_map(|l| &mut l.components) {
        explode(&mut def.primitives);
    }
    doc.for_each_primitives_mut(explode);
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
    fn component_inside_itself_ends() {
        let libs = libs("[1 Self]\nLI 100 100 110 100 0\nMC 101 100 0 0 project.1");
        let placed = sheet("MC 0 0 0 0 project.1");
        let lines = usize::from(COMPONENT_MAX_DEPTH) + 1;
        assert_eq!(expand_primitive(&placed[0], &libs).len(), lines);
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
    fn components_explode_on_the_sheets_and_in_the_libraries() {
        let mut libs = libs(
            "[1 Gone]\nLI 100 100 110 100 0\n[2 Kept]\nMC 100 100 0 0 Project.1\nMC 0 0 0 0 080",
        );
        let mut doc =
            parse_document("[FIDOCAD]\nMC 0 0 0 0 project.1\nMC 0 0 0 0 project.2").unwrap();
        explode_components(&mut doc, &mut libs, &["project.1".into()]);
        assert_eq!(doc.primitives[0], sheet("LI 0 0 10 0 0")[0]);
        assert!(doc.primitives[1].is_component());
        let kept = &libs.project().unwrap().find("2").unwrap().primitives;
        assert_eq!(kept[0], sheet("LI 100 100 110 100 0")[0]);
        assert!(kept[1].is_component());
    }
}
