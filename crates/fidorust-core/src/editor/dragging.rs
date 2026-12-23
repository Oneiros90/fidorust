//! Dragging the selection, and the copies left behind or carried by the pointer.

use super::Editor;
use crate::document::aabb_of;
use crate::ext::{emit_edit, EditEvent};
use crate::geom::Point;
use crate::labels::LabelIds;
use crate::library::artwork;
use crate::primitive::{translate, Primitive};

/// Where the translation of a move drag starts.
#[derive(Clone, Copy, Debug)]
pub(super) enum Grab {
    /// Unsnapped pointer position: what is off the snap lattice stays so.
    Body(Point),
    /// Reference point of the component held by its handle: it goes on the lattice.
    Origin(Point),
}

/// What the pointer drags.
#[derive(Clone, Debug)]
pub(super) enum Drag {
    /// The selection.
    Move {
        grab: Grab,
        /// Translation so far.
        offset: Point,
        /// The originals stay, and a ghost follows the pointer.
        duplicate: bool,
    },
    Marquee {
        /// Canvas position, as `current`.
        start: (f32, f32),
        current: (f32, f32),
        /// Selection at marquee start (empty unless Shift). Recomputed hits union this.
        kept: Vec<usize>,
    },
    /// A control point.
    Handle { index: usize, handle: usize },
    /// The view.
    Pan {
        start_screen: (f32, f32),
        pan0: (f32, f32),
    },
    /// Ghost clones that follow the pointer until a click (Ctrl+D / Duplicate).
    PlaceClone {
        prims: Vec<Primitive>,
        /// Corner of the originals: snapped offsets start here, so clones stay on-grid.
        origin: Point,
        /// Translation so far.
        offset: Point,
    },
}

impl Editor {
    /// Translation of a move drag from `grab` to the pointer at `world`.
    fn move_offset(&self, grab: Grab, world: Point) -> Point {
        let start = match grab {
            // Both ends snap the same way, so changing the pitch mid-drag does not make the
            // selection jump away from the pointer.
            Grab::Body(at) => self.snap_pt(at),
            Grab::Origin(at) => at,
        };
        self.snap_pt(world) - start
    }

    fn translate_selected(&mut self, delta: Point) {
        for &i in &self.view.selected {
            if let Some(p) = self.doc.primitives.get_mut(i) {
                p.transform(|q| q + delta);
            }
        }
    }

    pub(super) fn move_selected(&mut self, world: Point) {
        let Some(&Drag::Move { grab, offset, .. }) = self.drag.as_ref() else {
            return;
        };
        let target = self.move_offset(grab, world);
        if target == offset {
            return;
        }
        let Some(Drag::Move {
            offset, duplicate, ..
        }) = &mut self.drag
        else {
            return;
        };
        let delta = target - std::mem::replace(offset, target);
        if !*duplicate {
            self.translate_selected(delta);
            emit_edit(self, EditEvent::MoveDragChange);
        }
    }

    pub(super) fn finish_move(&mut self, world: Point) {
        if let Some(Drag::Move {
            grab,
            duplicate: true,
            ..
        }) = self.drag.take()
        {
            let offset = self.move_offset(grab, world);
            if offset != Point::ZERO {
                self.view.selected = self.insert_copies(self.clone_selected(offset));
            }
        }
    }

    /// Copies of the selection, moved by `offset`.
    fn clone_selected(&self, offset: Point) -> Vec<Primitive> {
        let mut copies: Vec<Primitive> = self.selected_primitives().cloned().collect();
        translate(&mut copies, offset);
        copies
    }

    /// Add copies to the sheet and return their indices. Labels copied with their object name
    /// the copy; a label or an object copied alone is no longer tied.
    pub(super) fn insert_copies(&mut self, mut copies: Vec<Primitive>) -> Vec<usize> {
        LabelIds::after(&self.doc.primitives).renumber(&mut copies);
        copies.into_iter().map(|p| self.doc.insert(p)).collect()
    }

    /// Stamp a copy at the dragged selection. Keeps dragging the originals.
    pub fn stamp_drag_copy(&mut self) -> bool {
        let Some(&Drag::Move {
            offset, duplicate, ..
        }) = self.drag.as_ref()
        else {
            return false;
        };
        if self.view.selected.is_empty() {
            return false;
        }
        let offset = if duplicate { offset } else { Point::ZERO };
        self.insert_copies(self.clone_selected(offset));
        true
    }

    /// True while the pointer drags copies.
    pub fn duplicate_drag(&self) -> bool {
        matches!(
            self.drag,
            Some(
                Drag::Move {
                    duplicate: true,
                    ..
                } | Drag::PlaceClone { .. }
            )
        )
    }

    /// Switch between moving the selection and duplicating it, during the drag.
    pub fn set_move_duplicate(&mut self, on: bool) {
        let Some(Drag::Move {
            offset, duplicate, ..
        }) = &mut self.drag
        else {
            return;
        };
        if std::mem::replace(duplicate, on) == on {
            return;
        }
        let offset = *offset;
        self.translate_selected(if on { Point::ZERO - offset } else { offset });
        emit_edit(self, EditEvent::MoveDragChange);
    }

    /// Hand a copy of the selection to the pointer: the next click places it.
    pub fn duplicate_selection(&mut self) {
        if !matches!(self.drag, None | Some(Drag::PlaceClone { .. })) {
            return;
        }
        let bb = self.doc.aabb_at(&self.view.selected, &self.libs);
        if bb.is_empty() {
            return;
        }
        let origin = bb.min;
        let dest = self.hover().map_or(origin, |p| self.snap_pt(p));
        let offset = self.snap_pt(dest - origin);
        self.drag = Some(Drag::PlaceClone {
            prims: self.clone_selected(offset),
            origin,
            offset,
        });
    }

    /// The copies that follow the pointer, components expanded.
    pub fn duplicate_drag_preview(&self) -> Vec<Primitive> {
        let copies = match &self.drag {
            Some(Drag::PlaceClone { prims, .. }) => prims,
            Some(Drag::Move {
                offset,
                duplicate: true,
                ..
            }) => &self.clone_selected(*offset),
            _ => return Vec::new(),
        };
        copies
            .iter()
            .flat_map(|p| artwork(p, &self.libs).into_owned())
            .collect()
    }

    pub(super) fn move_clones(&mut self, pt: Point) {
        let Some(Drag::PlaceClone { origin, .. }) = &self.drag else {
            return;
        };
        let target = self.snap_pt(pt - *origin);
        if let Some(Drag::PlaceClone { prims, offset, .. }) = &mut self.drag {
            translate(prims, target - *offset);
            *offset = target;
        }
    }

    pub(super) fn rotate_clones(&mut self, pivot: Point) {
        self.move_clones(pivot);
        let Some(Drag::PlaceClone {
            prims,
            origin,
            offset,
        }) = &mut self.drag
        else {
            return;
        };
        for p in prims.iter_mut() {
            p.rotate_ccw(pivot);
        }
        *origin = aabb_of(prims.iter(), &self.libs).min;
        *offset = Point::ZERO;
    }

    pub(super) fn place_clones(&mut self, pt: Point) {
        self.move_clones(pt);
        if let Some(Drag::PlaceClone { prims, .. }) = self.drag.take() {
            self.push_undo();
            self.view.selected = self.insert_copies(prims);
        }
    }
}
