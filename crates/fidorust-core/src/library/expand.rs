//! Expand component instances and related queries.

use std::ops::Range;

use super::{ComponentDef, LibrarySet};
use crate::consts::COMPONENT_MAX_DEPTH;
use crate::geom::{Aabb, Transform};
use crate::layers::LayerId;
use crate::primitive::Primitive;
use crate::COMPONENT_ORIGIN;

/// A name and the expanded primitives it stands for.
pub struct NameSpan<'a> {
    pub name: &'a str,
    pub parts: Range<usize>,
}

pub fn expand_component(
    def: &ComponentDef,
    xf: Transform,
    libs: &LibrarySet,
    depth: u8,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    expand_into(def, xf, libs, depth, &mut out, &mut Vec::new());
    out
}

fn expand_into<'a>(
    def: &'a ComponentDef,
    xf: Transform,
    libs: &'a LibrarySet,
    depth: u8,
    out: &mut Vec<Primitive>,
    names: &mut Vec<NameSpan<'a>>,
) {
    if depth > COMPONENT_MAX_DEPTH {
        return;
    }
    for p in &def.primitives {
        let start = out.len();
        let named = p.instance_name().map(|name| {
            let parts = start..start;
            names.push(NameSpan { name, parts });
            names.len() - 1
        });
        let nested = match p {
            Primitive::Component(m) => libs.lookup(&m.name).map(|(_, def)| (m, def)),
            _ => None,
        };
        if let Some((m, nested)) = nested {
            let mut nested_xf = xf;
            nested_xf.origin = xf.apply(m.pos, COMPONENT_ORIGIN);
            nested_xf.rotations = (xf.rotations + m.rotations) % 4;
            nested_xf.mirrored = xf.mirrored ^ m.mirrored;
            expand_into(nested, nested_xf, libs, depth + 1, out, names);
            if !m.use_component_layers {
                paint_primitives(&mut out[start..], m.layer);
            }
        } else {
            let mut q = p.clone();
            q.apply_transform(xf);
            out.push(q);
        }
        if let Some(i) = named {
            names[i].parts.end = out.len();
        }
    }
}

/// Highest layer index actually drawn: the instance layer, or the definition
/// layers when the instance keeps them (`use_component_layers`).
pub fn max_used_layer_index(prims: &[Primitive], libs: &LibrarySet) -> usize {
    let mut max = 0;
    for p in prims {
        if p.uses_component_layers() {
            for q in expand_primitive(p, libs) {
                max = max.max(q.layer().index());
            }
        } else {
            max = max.max(p.layer().index());
        }
    }
    max
}

pub fn expand_primitive(p: &Primitive, libs: &LibrarySet) -> Vec<Primitive> {
    expand_with_names(p, libs).0
}

/// [`expand_primitive`], with the names of `p` and of everything inside it. A name comes before
/// the names it contains.
pub fn expand_with_names<'a>(
    p: &'a Primitive,
    libs: &'a LibrarySet,
) -> (Vec<Primitive>, Vec<NameSpan<'a>>) {
    let mut names: Vec<NameSpan> = Vec::new();
    names.extend(p.instance_name().map(|name| NameSpan { name, parts: 0..0 }));
    let mut out = Vec::new();
    let def = match p {
        Primitive::Component(m) => libs.lookup(&m.name).map(|(_, def)| (m, def)),
        _ => None,
    };
    if let Some((m, def)) = def {
        let xf = Transform {
            origin: m.pos,
            rotations: m.rotations,
            mirrored: m.mirrored,
        };
        expand_into(def, xf, libs, 0, &mut out, &mut names);
        if !m.use_component_layers {
            paint_primitives(&mut out, m.layer);
        }
    } else {
        out.push(p.clone());
    }
    if p.instance_name().is_some() {
        names[0].parts.end = out.len();
    }
    (out, names)
}

/// Top-level `MC` names that do not resolve, with instance counts (case-insensitive grouping).
pub fn unresolved_components(prims: &[Primitive], libs: &LibrarySet) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for p in prims {
        let Primitive::Component(c) = p else {
            continue;
        };
        if libs.lookup(&c.name).is_some() {
            continue;
        }
        if let Some((_, n)) = counts
            .iter_mut()
            .find(|(name, _)| name.eq_ignore_ascii_case(&c.name))
        {
            *n += 1;
        } else {
            counts.push((c.name.clone(), 1));
        }
    }
    counts.sort_by_key(|(name, _)| name.to_ascii_lowercase());
    counts
}

/// Number of top-level `MC` instances that do not resolve in `libs`.
pub fn unresolved_component_count(prims: &[Primitive], libs: &LibrarySet) -> usize {
    unresolved_components(prims, libs)
        .iter()
        .map(|(_, n)| n)
        .sum()
}

/// Assign every primitive (including nested component refs) to `layer`.
pub fn paint_primitives(prims: &mut [Primitive], layer: LayerId) {
    for p in prims {
        p.set_layer(layer);
    }
}

/// True if any primitive is assigned to a layer other than 0.
/// Instances with `use_component_layers` do not count (their stored layer is unused).
pub fn primitives_use_nonzero_layers(prims: &[Primitive]) -> bool {
    prims
        .iter()
        .any(|p| p.assigned_layer().is_some_and(|id| id.0 != 0))
}

/// World AABB of a primitive after expanding nested components.
pub fn expanded_aabb(p: &Primitive, libs: &LibrarySet) -> Aabb {
    let mut bb = Aabb::empty();
    for q in expand_primitive(p, libs) {
        bb.include_aabb(&q.aabb());
    }
    bb
}
