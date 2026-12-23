//! What is selected, and the edits made to it as a whole.

use std::collections::HashSet;

use super::Editor;
use crate::hit::primitive_selectable;
use crate::labels::compact_label_ids;
use crate::layers::LayerId;
use crate::primitive::Primitive;

/// See [`Editor::select_same_target`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SameTarget {
    /// Component instances with this `MC` name (e.g. `project.M31`, `pcb.R11`).
    Component(String),
    /// Primitives of this type, as [`Primitive::kind_id`].
    Kind(&'static str),
}

impl SameTarget {
    fn of(p: &Primitive) -> Self {
        match p {
            Primitive::Component(c) => Self::Component(c.name.clone()),
            _ => Self::Kind(p.kind_id()),
        }
    }
}

/// What every one of `items` is. `None` when they differ, or there are none.
pub(super) fn all_same<T: PartialEq>(items: impl IntoIterator<Item = Option<T>>) -> Option<T> {
    let mut items = items.into_iter();
    let first = items.next()??;
    items
        .all(|item| item.as_ref() == Some(&first))
        .then_some(first)
}

impl Editor {
    pub fn selected(&self) -> &[usize] {
        &self.view.selected
    }

    pub fn set_selected(&mut self, selected: Vec<usize>) {
        self.view.selected = selected;
    }

    pub fn selected_primitives(&self) -> impl Iterator<Item = &Primitive> {
        let prims = &self.doc.primitives;
        self.view.selected.iter().filter_map(|&i| prims.get(i))
    }

    /// Indices of the primitives that can be selected and are such that `pick` holds.
    fn selectable_where(&self, pick: impl Fn(usize, &Primitive) -> bool) -> Vec<usize> {
        let prims = self.doc.primitives.iter().enumerate();
        prims
            .filter(|(i, p)| pick(*i, p) && primitive_selectable(p, &self.libs, &self.doc.layers))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn select_all(&mut self) {
        self.view.selected = self.selectable_where(|_, _| true);
    }

    pub fn invert_selection(&mut self) {
        let selected: HashSet<usize> = self.view.selected.iter().copied().collect();
        self.view.selected = self.selectable_where(|i, _| !selected.contains(&i));
    }

    /// What "select all the same" picks for the current selection: the
    /// instances of one component (by its `MC` name), or the primitives of one
    /// type. None when the selection is empty or mixes them.
    pub fn select_same_target(&self) -> Option<SameTarget> {
        let prims = &self.doc.primitives;
        let selected = self.view.selected.iter();
        all_same(selected.map(|&i| prims.get(i).map(SameTarget::of)))
    }

    /// Select every selectable primitive matching [`Self::select_same_target`].
    /// Returns false (selection unchanged) when there is no target.
    pub fn select_same(&mut self) -> bool {
        let Some(target) = self.select_same_target() else {
            return false;
        };
        self.view.selected = self.selectable_where(|_, p| SameTarget::of(p) == target);
        true
    }

    pub fn delete_selected(&mut self) {
        if self.view.selected.is_empty() {
            return;
        }
        self.push_undo();
        self.remove_primitives(&self.view.selected.clone());
        compact_label_ids(&mut self.doc.primitives);
    }

    /// Take primitives off the sheet in focus. What is still there stays selected.
    pub fn remove_primitives(&mut self, indices: &[usize]) {
        let gone: HashSet<usize> = indices.iter().copied().collect();
        let prims = std::mem::take(&mut self.doc.primitives);
        let left = prims.into_iter().enumerate();
        let (from, left) = left.filter(|(i, _)| !gone.contains(i)).unzip();
        let from: Vec<usize> = from;
        self.doc.primitives = left;
        self.reindex_selections(&from);
    }

    /// The primitives of the sheet in focus were rebuilt: `from` has, for each one, the index it
    /// had or the one of what it comes from. The same objects stay selected, on the other pane
    /// too when it shows this sheet.
    pub(super) fn reindex_selections(&mut self, from: &[usize]) {
        let sheet = self.doc.view_index();
        let panes = self.view.panes_mut().iter_mut();
        for pane in panes.filter(|pane| pane.sheet_index == sheet) {
            let old: HashSet<usize> = pane.selected.drain(..).collect();
            pane.selected = (0..from.len())
                .filter(|&i| old.contains(&from[i]))
                .collect();
            pane.hover.forget_hit();
        }
    }

    pub fn rotate_selected(&mut self) {
        if self.view.selected.is_empty() {
            return;
        }
        self.push_undo();
        let bb = self.doc.aabb_at(&self.view.selected, &self.libs);
        self.rotate_selected_around(bb.center());
    }

    pub(super) fn rotate_selected_around(&mut self, pivot: crate::geom::Point) {
        for &i in &self.view.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                p.rotate_ccw(pivot);
            }
        }
    }

    pub fn mirror_selected(&mut self) {
        if self.view.selected.is_empty() {
            return;
        }
        self.push_undo();
        let axis_x = self.doc.aabb_at(&self.view.selected, &self.libs).center().x;
        for &i in &self.view.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                p.mirror(axis_x);
            }
        }
    }

    /// Components that keep the layers of their definition are left as they are.
    pub fn set_selected_layer(&mut self, layer: LayerId) {
        let layer = self.doc.layers.clamp_id(layer);
        self.push_undo();
        for &i in &self.view.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                if !p.uses_component_layers() {
                    p.set_layer(layer);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::all_same;

    #[test]
    fn all_same_needs_every_item() {
        assert_eq!(all_same([Some(1), Some(1)]), Some(1));
        assert_eq!(all_same([Some(1), Some(2)]), None);
        assert_eq!(all_same([Some(1), None]), None);
        assert_eq!(all_same::<i32>([]), None);
    }
}
