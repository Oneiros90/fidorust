//! Expand component instances and related queries.

use super::{ComponentDef, LibrarySet};
use crate::consts::COMPONENT_MAX_DEPTH;
use crate::geom::{Aabb, Transform};
use crate::labels::{compact_label_ids, LabelIds};
use crate::layers::LayerId;
use crate::primitive::Primitive;
use crate::COMPONENT_ORIGIN;

pub fn expand_component(
    def: &ComponentDef,
    xf: Transform,
    libs: &LibrarySet,
    depth: u8,
) -> Vec<Primitive> {
    let mut out = Vec::new();
    expand_into(def, xf, libs, depth, &mut LabelIds::default(), &mut out);
    out
}

fn expand_into(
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
        if let Primitive::Component(m) = p {
            if let Some((_, nested)) = libs.lookup(&m.name) {
                let mut nested_xf = xf;
                nested_xf.origin = xf.apply(m.pos, COMPONENT_ORIGIN);
                nested_xf.rotations = (xf.rotations + m.rotations) % 4;
                nested_xf.mirrored = xf.mirrored ^ m.mirrored;
                let start = out.len();
                expand_into(nested, nested_xf, libs, depth + 1, ids, out);
                if !m.use_component_layers {
                    paint_primitives(&mut out[start..], m.layer);
                }
                continue;
            }
        }
        let mut q = p.clone();
        q.apply_transform(xf);
        q.set_label_id(p.label_id().map(|id| id_offset + id));
        out.push(q);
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
    expand_with_ids(p, libs, &mut LabelIds::default())
}

/// [`expand_primitive`] for parts that join a list: their label ids come from `ids`. What does
/// not expand is returned as it is.
pub(crate) fn expand_with_ids(
    p: &Primitive,
    libs: &LibrarySet,
    ids: &mut LabelIds,
) -> Vec<Primitive> {
    if let Primitive::Component(m) = p {
        if let Some((_, def)) = libs.lookup(&m.name) {
            let xf = Transform {
                origin: m.pos,
                rotations: m.rotations,
                mirrored: m.mirrored,
            };
            let mut out = Vec::new();
            expand_into(def, xf, libs, 0, ids, &mut out);
            if !m.use_component_layers {
                paint_primitives(&mut out, m.layer);
            }
            return out;
        }
    }
    vec![p.clone()]
}

/// The parts of an instance that ties can involve, where they are drawn: the primitives with a
/// label id and the nested instances, which stay whole. Empty for anything else.
pub(crate) fn labelled_parts(p: &Primitive, libs: &LibrarySet) -> Vec<Primitive> {
    let Primitive::Component(m) = p else {
        return Vec::new();
    };
    let Some((_, def)) = libs.lookup(&m.name) else {
        return Vec::new();
    };
    let xf = Transform {
        origin: m.pos,
        rotations: m.rotations,
        mirrored: m.mirrored,
    };
    let involved = |q: &&Primitive| q.label_id().is_some() || matches!(q, Primitive::Component(_));
    let mut out: Vec<Primitive> = def.primitives.iter().filter(involved).cloned().collect();
    for q in &mut out {
        q.apply_transform(xf);
        if !m.use_component_layers {
            q.set_layer(m.layer);
            if let Primitive::Component(nested) = q {
                nested.use_component_layers = false;
            }
        }
    }
    out
}

/// Replace the primitives `pick` selects with their artwork. Ties inside the artwork are kept;
/// the one of a replaced instance ends with it. Returns, for each primitive of the new list, the
/// index it had or the one of the instance it comes from.
pub(crate) fn explode_where(
    prims: &mut Vec<Primitive>,
    libs: &LibrarySet,
    pick: impl Fn(usize, &Primitive) -> bool,
) -> Vec<usize> {
    let mut ids = LabelIds::after(prims);
    let mut out = Vec::with_capacity(prims.len());
    let mut from = Vec::with_capacity(prims.len());
    for (i, p) in prims.drain(..).enumerate() {
        if pick(i, &p) {
            out.extend(expand_with_ids(&p, libs, &mut ids));
        } else {
            out.push(p);
        }
        from.resize(out.len(), i);
    }
    compact_label_ids(&mut out);
    *prims = out;
    from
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
