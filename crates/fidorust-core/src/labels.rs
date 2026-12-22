//! Labels: ordinary texts tied to the component, pad or pin they name.
//!
//! The two ends of a tie carry the same `label_id`. Ids mean something only inside one list of
//! primitives (a sheet, a component definition, a clipboard fragment), so whatever copies
//! primitives into a list must number them again with [`LabelIds`]. An id without its other end
//! is no tie: deleting the label or the object is enough to undo it.

use std::collections::HashMap;

use crate::primitive::{Primitive, Text};

/// Indices of a named object and of its label, in the same list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabelTie {
    pub object: usize,
    pub label: usize,
}

/// Every tie in `prims`, ordered by the first of its two ends. An object has one label and a
/// label one object: of several primitives with the same id, only the first of each kind counts.
pub fn label_ties(prims: &[Primitive]) -> Vec<LabelTie> {
    let mut slots: HashMap<u32, usize> = HashMap::new();
    let mut ends: Vec<(Option<usize>, Option<usize>)> = Vec::new();
    for (i, p) in prims.iter().enumerate() {
        let Some(id) = p.label_id() else {
            continue;
        };
        let slot = *slots.entry(id).or_insert_with(|| {
            ends.push((None, None));
            ends.len() - 1
        });
        let (object, label) = &mut ends[slot];
        let end = if p.is_nameable() { object } else { label };
        end.get_or_insert(i);
    }
    ends.into_iter()
        .filter_map(|(object, label)| {
            Some(LabelTie {
                object: object?,
                label: label?,
            })
        })
        .collect()
}

/// Label of the object at `index`, if it has one.
pub fn label_of(prims: &[Primitive], index: usize) -> Option<usize> {
    let ties = label_ties(prims);
    ties.iter().find(|t| t.object == index).map(|t| t.label)
}

/// Object named by the label at `index`, if it is one.
pub fn labelled_object(prims: &[Primitive], index: usize) -> Option<usize> {
    let ties = label_ties(prims);
    ties.iter().find(|t| t.label == index).map(|t| t.object)
}

/// Name of the object at `index`: what its label says.
pub fn object_name(prims: &[Primitive], index: usize) -> Option<&str> {
    match prims.get(label_of(prims, index)?)? {
        Primitive::Text(Text { text, .. }) => Some(text),
        _ => None,
    }
}

/// Ids by primitive index, counting the ties from 1.
pub(crate) fn compact_ids(prims: &[Primitive]) -> HashMap<usize, u32> {
    label_ties(prims)
        .iter()
        .zip(1..)
        .flat_map(|(tie, id)| [(tie.object, id), (tie.label, id)])
        .collect()
}

/// Number the ties from 1 and forget the ids that tie nothing.
pub fn compact_label_ids(prims: &mut [Primitive]) {
    LabelIds::default().renumber(prims);
}

/// Hands out ids that are not in use.
#[derive(Clone, Debug, Default)]
pub struct LabelIds {
    last: u32,
}

impl LabelIds {
    /// Ids free in `prims`.
    pub fn after(prims: &[Primitive]) -> Self {
        Self {
            last: max_id(prims),
        }
    }

    pub fn fresh(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// Give `prims` ids of their own, keeping the ties between them and dropping the others.
    pub fn renumber(&mut self, prims: &mut [Primitive]) {
        let ids = compact_ids(prims);
        for (i, p) in prims.iter_mut().enumerate() {
            p.set_label_id(ids.get(&i).map(|id| self.last + id));
        }
        self.last += ids.len() as u32 / 2;
    }

    /// Set aside the ids of `prims`: the result is what to add to each of them.
    pub(crate) fn reserve(&mut self, prims: &[Primitive]) -> u32 {
        let offset = self.last;
        self.last += max_id(prims);
        offset
    }
}

fn max_id(prims: &[Primitive]) -> u32 {
    prims
        .iter()
        .filter_map(Primitive::label_id)
        .max()
        .unwrap_or(0)
}
