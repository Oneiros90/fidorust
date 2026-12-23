//! Selection transforms.

use std::collections::HashSet;

use super::{Drag, Editor};
use crate::geom::Point;
use crate::labels::{compact_label_ids, LabelIds};
use crate::layers::LayerId;
use crate::library::{expand_primitive, translate_primitives};
use crate::primitive::{ComponentRef, Primitive, STYLE_MIRRORED};

impl Editor {
    pub(super) fn translate_selected(&mut self, delta: Point) {
        if delta == Point::new(0, 0) {
            return;
        }
        let sel = self.selected.clone();
        for i in sel {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                p.transform(|q| q + delta);
            }
        }
    }

    fn clone_selected(&self) -> Vec<Primitive> {
        self.selected
            .iter()
            .filter_map(|&i| self.doc.primitives.get(i).cloned())
            .collect()
    }

    /// Add copies to the sheet and return their indices. Labels copied with their object name
    /// the copy; a label or an object copied alone is no longer tied.
    pub(super) fn insert_copies(&mut self, mut copies: Vec<Primitive>) -> Vec<usize> {
        LabelIds::after(&self.doc.primitives).renumber(&mut copies);
        copies.into_iter().map(|p| self.doc.insert(p)).collect()
    }

    pub(super) fn insert_translated_clones(&mut self, dx: i32, dy: i32) {
        let mut clones = self.clone_selected();
        if clones.is_empty() {
            return;
        }
        translate_primitives(&mut clones, dx, dy);
        self.selected = self.insert_copies(clones);
    }

    fn insert_clones_keeping_selection(&mut self, dx: i32, dy: i32) {
        let mut clones = self.clone_selected();
        if clones.is_empty() {
            return;
        }
        translate_primitives(&mut clones, dx, dy);
        self.insert_copies(clones);
    }

    /// Stamp a copy at the dragged selection. Keeps dragging the originals.
    pub fn stamp_drag_copy(&mut self) -> bool {
        let Some(Drag::Move {
            offset, duplicate, ..
        }) = &self.drag
        else {
            return false;
        };
        let (dx, dy) = if *duplicate {
            (offset.x, offset.y)
        } else {
            (0, 0)
        };
        if self.selected.is_empty() {
            return false;
        }
        self.insert_clones_keeping_selection(dx, dy);
        true
    }

    pub fn duplicate_drag(&self) -> bool {
        matches!(
            self.drag,
            Some(Drag::Move {
                duplicate: true,
                ..
            }) | Some(Drag::PlaceClone { .. })
        )
    }

    pub fn set_move_duplicate(&mut self, on: bool) {
        let Some(Drag::Move {
            offset, duplicate, ..
        }) = &self.drag
        else {
            return;
        };
        if *duplicate == on {
            return;
        }
        let offset = *offset;
        if on {
            self.translate_selected(Point::new(-offset.x, -offset.y));
        } else {
            self.translate_selected(offset);
        }
        if let Some(Drag::Move { duplicate, .. }) = &mut self.drag {
            *duplicate = on;
        }
        crate::ext::emit_edit(self, crate::ext::EditEvent::MoveDragChange);
    }

    pub fn duplicate_selection(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        if self.drag.is_some() && !matches!(self.drag, Some(Drag::PlaceClone { .. })) {
            return;
        }
        let mut clones = self.clone_selected();
        if clones.is_empty() {
            return;
        }
        let bb = self.doc.selected_aabb(&self.selected, &self.libs);
        if bb.is_empty() {
            return;
        }
        let dest = self.hover.map(|p| self.snap_pt(p)).unwrap_or(bb.min);
        let offset = self.snap_delta(dest.x - bb.min.x, dest.y - bb.min.y);
        translate_primitives(&mut clones, offset.x, offset.y);
        self.drag = Some(Drag::PlaceClone {
            prims: clones,
            origin: bb.min,
            last: Point::new(bb.min.x + offset.x, bb.min.y + offset.y),
        });
    }

    pub fn duplicate_drag_preview(&self) -> Vec<Primitive> {
        match &self.drag {
            Some(Drag::PlaceClone { prims, .. }) => prims
                .iter()
                .flat_map(|p| expand_primitive(p, &self.libs))
                .collect(),
            Some(Drag::Move {
                offset,
                duplicate: true,
                ..
            }) => {
                let mut prims: Vec<Primitive> = self
                    .selected
                    .iter()
                    .filter_map(|&i| self.doc.primitives.get(i).cloned())
                    .collect();
                translate_primitives(&mut prims, offset.x, offset.y);
                prims
                    .iter()
                    .flat_map(|p| expand_primitive(p, &self.libs))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn delete_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.push_undo();
        self.remove_primitives(&self.selected.clone());
        compact_label_ids(&mut self.doc.primitives);
    }

    /// Take primitives off the sheet in focus. What is still there stays selected.
    pub fn remove_primitives(&mut self, indices: &[usize]) {
        let gone: HashSet<usize> = indices.iter().copied().collect();
        let from: Vec<usize> = (0..self.doc.primitives.len())
            .filter(|i| !gone.contains(i))
            .collect();
        let mut index = 0..;
        self.doc
            .primitives
            .retain(|_| index.next().is_some_and(|i| !gone.contains(&i)));
        self.reindex_selections(&from);
    }

    /// The primitives of the sheet in focus were rebuilt: `from` has, for each one, the index it
    /// had or the one of what it comes from. The same objects stay selected, on the other pane
    /// too when it shows this sheet.
    pub(super) fn reindex_selections(&mut self, from: &[usize]) {
        let reindex = |selected: &mut Vec<usize>| {
            let old: HashSet<usize> = selected.drain(..).collect();
            selected.extend((0..from.len()).filter(|&i| old.contains(&from[i])));
        };
        reindex(&mut self.selected);
        // What was under the pointer may be gone: the next move finds out.
        (self.hover_index, self.hover_hit) = (None, false);
        let (sheet, active) = (self.doc.view_index(), self.active_pane());
        let other = &mut self.panes[1 - active];
        if other.sheet_index == sheet {
            reindex(&mut other.selected);
            (other.hover_index, other.hover_hit) = (None, false);
        }
    }

    pub fn select_all(&mut self) {
        self.selected = (0..self.doc.primitives.len())
            .filter(|&i| self.primitive_is_selectable(i))
            .collect();
    }

    /// What "select all the same" picks for the current selection: the
    /// instances of one component (by its MC id), or the primitives of one
    /// type. None when the selection is empty or mixes them.
    pub fn select_same_target(&self) -> Option<SameTarget> {
        let mut found: Option<SameTarget> = None;
        for &i in &self.selected {
            let target = match self.doc.primitives.get(i)? {
                Primitive::Component(c) => SameTarget::Component(c.name.clone()),
                p => SameTarget::Kind(p.kind_id()),
            };
            match &found {
                None => found = Some(target),
                Some(prev) if *prev != target => return None,
                Some(_) => {}
            }
        }
        found
    }

    /// Select every selectable primitive matching [`Self::select_same_target`].
    /// Returns false (selection unchanged) when there is no target.
    pub fn select_same(&mut self) -> bool {
        let Some(target) = self.select_same_target() else {
            return false;
        };
        self.selected = (0..self.doc.primitives.len())
            .filter(|&i| self.primitive_is_selectable(i))
            .filter(|&i| match (&self.doc.primitives[i], &target) {
                (Primitive::Component(c), SameTarget::Component(name)) => c.name == *name,
                (Primitive::Component(_), SameTarget::Kind(_)) => false,
                (p, SameTarget::Kind(kind)) => p.kind_id() == *kind,
                _ => false,
            })
            .collect();
        true
    }

    pub(super) fn primitive_is_selectable(&self, index: usize) -> bool {
        self.doc
            .primitives
            .get(index)
            .is_some_and(|p| crate::hit::primitive_selectable(p, &self.libs, &self.doc.layers))
    }

    pub fn rotate_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.push_undo();
        let origin = {
            let bb = self.doc.selected_aabb(&self.selected, &self.libs);
            Point::new((bb.min.x + bb.max.x) / 2, (bb.min.y + bb.max.y) / 2)
        };
        self.rotate_at(origin);
    }

    pub(super) fn rotate_at(&mut self, origin: Point) {
        for &i in &self.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                rotate_primitive(p, origin);
            }
        }
    }

    pub(super) fn move_place_clone(&mut self, pt: Point) {
        let Some(Drag::PlaceClone { origin, last, .. }) = &self.drag else {
            return;
        };
        let origin = *origin;
        let last = *last;
        let new_offset = self.snap_delta(pt.x - origin.x, pt.y - origin.y);
        let delta = Point::new(
            new_offset.x - (last.x - origin.x),
            new_offset.y - (last.y - origin.y),
        );
        if delta == Point::new(0, 0) {
            return;
        }
        if let Some(Drag::PlaceClone { prims, last, .. }) = &mut self.drag {
            translate_primitives(prims, delta.x, delta.y);
            *last = Point::new(origin.x + new_offset.x, origin.y + new_offset.y);
        }
    }

    pub(super) fn rotate_place_clone(&mut self, origin: Point) {
        self.move_place_clone(origin);
        {
            let Some(Drag::PlaceClone { prims, .. }) = &mut self.drag else {
                return;
            };
            for p in prims {
                rotate_primitive(p, origin);
            }
        }
        let bb = {
            let Some(Drag::PlaceClone { prims, .. }) = &self.drag else {
                return;
            };
            let mut bb = crate::geom::Aabb::empty();
            for p in prims {
                bb.include_aabb(&crate::library::expanded_aabb(p, &self.libs));
            }
            bb
        };
        if let Some(Drag::PlaceClone {
            origin: grab, last, ..
        }) = &mut self.drag
        {
            *grab = bb.min;
            *last = bb.min;
        }
    }

    /// Place click-to-drop clones. Returns true if a place-clone session was active.
    pub(super) fn place_pending_clone_at(&mut self, pt: Point) -> bool {
        self.move_place_clone(pt);
        let Some(Drag::PlaceClone { prims, .. }) = self.drag.take() else {
            return false;
        };
        if prims.is_empty() {
            return true;
        }
        self.push_undo();
        self.selected = self.insert_copies(prims);
        true
    }

    pub fn invert_selection(&mut self) {
        let n = self.doc.primitives.len();
        let sel: HashSet<usize> = self.selected.iter().copied().collect();
        self.selected = (0..n)
            .filter(|&i| !sel.contains(&i) && self.primitive_is_selectable(i))
            .collect();
    }

    pub fn mirror_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        self.push_undo();
        let origin = {
            let bb = self.doc.selected_aabb(&self.selected, &self.libs);
            (bb.min.x + bb.max.x) / 2
        };
        for &i in &self.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                p.transform(|q| q.mirror_vertical(origin));
                match p {
                    Primitive::Component(ComponentRef { mirrored, .. }) => {
                        *mirrored = !*mirrored;
                    }
                    Primitive::Text(t) => {
                        t.style ^= STYLE_MIRRORED;
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn set_selected_layer(&mut self, layer: LayerId) {
        let layer = self.doc.layers.clamp_id(layer);
        self.push_undo();
        for &i in &self.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                if p.uses_component_layers() {
                    continue;
                }
                p.set_layer(layer);
            }
        }
    }
}

fn rotate_primitive(p: &mut Primitive, origin: Point) {
    p.transform(|q| q.rotate90_cw(origin));
    match p {
        Primitive::Component(ComponentRef { rotations, .. }) => {
            // `rotate90_cw` is CCW in Y-down. FidoCadJ CCW uses
            // `o = (o + 3) % 4` so internals follow the same turn
            // as rotating the expanded primitives together.
            *rotations = (*rotations + 3) % 4;
        }
        Primitive::Text(t) => {
            t.angle = (t.angle + 90).rem_euclid(360);
        }
        // Pads stay axis-aligned. A quarter turn swaps width and height,
        // matching `apply_transform` for an odd component rotation.
        Primitive::PcbPad(pad) => {
            std::mem::swap(&mut pad.dx, &mut pad.dy);
        }
        _ => {}
    }
}

/// See [`Editor::select_same_target`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SameTarget {
    /// Component instances with this MC id (e.g. `project.M31`, `pcb.R11`).
    Component(String),
    /// Primitives of this type, as [`Primitive::kind_id`].
    Kind(&'static str),
}
