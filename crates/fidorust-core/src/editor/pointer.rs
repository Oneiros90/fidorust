//! What the pointer does on the pane in focus.

use super::dragging::Grab;
use super::{Drag, Editor, Tool};
use crate::consts::{ZOOM_MAX_WHEEL, ZOOM_TOOL_FACTOR};
use crate::ext::{emit_edit, EditEvent};
use crate::geom::{Point, WorldPos};
use crate::hit::{hit_test, marquee_select, Hit, HitQuery};
use crate::primitive::{PadAccess, PcbPad, Primitive, Text};

impl Editor {
    pub fn hover(&self) -> Option<Point> {
        self.view.hover.at
    }

    /// True when the last pointer position is over selectable geometry.
    pub fn hover_hit(&self) -> bool {
        self.view.hover.hit
    }

    pub fn hover_index(&self) -> Option<usize> {
        self.view.hover.index
    }

    /// Status-bar label of the primitive under the pointer.
    pub fn hover_op(&self) -> Option<String> {
        let p = self.doc.primitives.get(self.hover_index()?)?;
        Some(p.hover_label())
    }

    pub(super) fn pick(&self, at: WorldPos) -> Option<Hit> {
        hit_test(
            &self.doc.primitives,
            &self.libs,
            &self.doc.layers,
            &self.view.selected,
            HitQuery {
                x: at.x,
                y: at.y,
                zoom: self.view.zoom,
                defaults: &self.doc.defaults,
            },
        )
    }

    fn refresh_hover_hit(&mut self, at: WorldPos) {
        let hit = self.pick(at);
        let is_select = self.tool == Tool::Select;
        self.view.hover.hit = hit.is_some();
        self.view.hover.index = hit.filter(|_| is_select).map(|h| h.index);
    }

    pub fn pointer_down(
        &mut self,
        at: impl Into<WorldPos>,
        screen: (f32, f32),
        shift: bool,
        pan_mod: bool,
    ) {
        let at = at.into();
        let pt = self.snap_pt(at.rounded());
        self.refresh_hover_hit(at);
        if matches!(self.drag, Some(Drag::PlaceClone { .. })) {
            if !pan_mod {
                self.place_clones(pt);
            }
            return;
        }
        if pan_mod {
            self.begin_pan(screen);
            return;
        }
        match self.tool {
            Tool::Select => self.press_select(at, screen, shift),
            Tool::Pan => self.begin_pan(screen),
            Tool::Zoom => {
                self.view.zoom = (self.view.zoom * ZOOM_TOOL_FACTOR).min(ZOOM_MAX_WHEEL);
            }
            Tool::Component => {
                self.insert_pending_component(pt);
            }
            Tool::Pin => self.insert_new(Primitive::pin(pt, self.layer)),
            Tool::Connection => self.insert_new(Primitive::connection(pt, self.layer)),
            Tool::PcbPad => self.insert_new(self.new_pad(pt)),
            Tool::Text => self.insert_new(self.new_text(pt, self.pending_text.clone())),
            Tool::Line
            | Tool::Rect
            | Tool::Ellipse
            | Tool::PcbTrack
            | Tool::PcbBoard
            | Tool::Ruler
            | Tool::Poly
            | Tool::Bezier => self.press_draft(pt),
        }
    }

    fn insert_new(&mut self, p: Primitive) {
        self.push_undo();
        self.doc.insert(p);
    }

    fn new_pad(&self, pos: Point) -> Primitive {
        let pad = &self.doc.defaults.pad;
        Primitive::PcbPad(PcbPad {
            pos,
            dx: pad.dx,
            dy: pad.dy,
            hole: pad.hole,
            style: pad.style,
            layer: self.layer,
            access: PadAccess::Both,
            label_id: None,
        })
    }

    pub(super) fn new_text(&self, pos: Point, text: String) -> Primitive {
        let defaults = &self.doc.defaults.text;
        Primitive::Text(Text {
            pos,
            sy: defaults.sy,
            sx: defaults.sx,
            angle: 0,
            style: defaults.style,
            layer: self.layer,
            font: defaults.font.clone(),
            text,
            simple: false,
            label_id: None,
        })
    }

    fn begin_pan(&mut self, screen: (f32, f32)) {
        self.drag = Some(Drag::Pan {
            start_screen: screen,
            pan0: self.view.pan,
        });
    }

    fn press_select(&mut self, at: WorldPos, screen: (f32, f32), shift: bool) {
        let Some(Hit { index, handle }) = self.pick(at) else {
            self.begin_marquee(screen, shift);
            return;
        };
        let selected = &mut self.view.selected;
        if !selected.contains(&index) {
            if !shift {
                selected.clear();
            }
            selected.push(index);
        }
        self.begin_drag_checkpoint();
        if handle.is_some() {
            // The handle stays put until the pointer moves, even if the pitch changes.
            self.view.hover.pointer = None;
        }
        let grab = match (handle, &self.doc.primitives[index]) {
            (None, _) => Grab::Body(at.rounded()),
            (Some(_), Primitive::Component(c)) => Grab::Origin(c.pos),
            (Some(handle), _) => {
                self.drag = Some(Drag::Handle { index, handle });
                return;
            }
        };
        self.drag = Some(Drag::Move {
            grab,
            offset: Point::ZERO,
            duplicate: false,
        });
        emit_edit(self, EditEvent::MoveDragBegin);
    }

    /// Start a selection marquee at `screen`, even if a primitive is under the cursor.
    /// Used by right-drag; left-click empty space shares the same path.
    pub fn begin_marquee(&mut self, screen: (f32, f32), shift: bool) {
        if self.tool != Tool::Select {
            return;
        }
        if !shift {
            self.view.selected.clear();
        }
        self.drag = Some(Drag::Marquee {
            start: screen,
            current: screen,
            kept: self.view.selected.clone(),
        });
        self.apply_marquee_hits();
    }

    fn apply_marquee_hits(&mut self) {
        let Some(Drag::Marquee {
            start,
            current,
            kept,
        }) = &self.drag
        else {
            return;
        };
        let a = self.screen_to_world(start.0, start.1).rounded();
        let b = self.screen_to_world(current.0, current.1).rounded();
        let hits = marquee_select(&self.doc.primitives, &self.libs, &self.doc.layers, a, b);
        let added = hits.into_iter().filter(|i| !kept.contains(i));
        self.view.selected = kept.iter().copied().chain(added).collect();
    }

    /// Corners of the marquee, in canvas pixels.
    pub fn marquee_screen_rect(&self) -> Option<(f32, f32, f32, f32)> {
        match &self.drag {
            Some(Drag::Marquee { start, current, .. }) => {
                Some((start.0, start.1, current.0, current.1))
            }
            _ => None,
        }
    }

    /// Move the pointer over `pane`, in focus or not, and off the other one.
    pub fn pointer_move_on_pane(&mut self, pane: usize, screen: (f32, f32)) {
        self.with_pane(pane, |ed| {
            ed.view.other_mut().hover = Default::default();
            ed.pointer_move(ed.screen_to_world(screen.0, screen.1), screen);
        });
    }

    pub fn pointer_move(&mut self, at: impl Into<WorldPos>, screen: (f32, f32)) {
        let at = at.into();
        let pt = self.snap_pt(at.rounded());
        self.view.hover.pointer = Some(screen);
        self.view.hover.at = Some(pt);
        if let Some(draft) = &mut self.draft {
            draft.follow(pt);
        }
        match &mut self.drag {
            None => self.refresh_hover_hit(at),
            Some(Drag::Move { .. }) => self.move_selected(at.rounded()),
            Some(Drag::PlaceClone { .. }) => self.move_clones(pt),
            Some(Drag::Marquee { current, .. }) => {
                *current = screen;
                self.apply_marquee_hits();
            }
            Some(Drag::Handle { index, handle }) => {
                if let Some(p) = self.doc.primitives.get_mut(*index) {
                    p.set_control_point(*handle, pt);
                }
            }
            Some(Drag::Pan { start_screen, pan0 }) => {
                self.view.pan = (
                    pan0.0 + (screen.0 - start_screen.0),
                    pan0.1 + (screen.1 - start_screen.1),
                );
            }
        }
    }

    pub fn pointer_up(&mut self, at: impl Into<WorldPos>) {
        let at = at.into();
        match self.drag {
            // The clones follow the pointer until the next click.
            Some(Drag::PlaceClone { .. }) => return,
            Some(Drag::Marquee { .. }) => {
                self.apply_marquee_hits();
                self.drag = None;
            }
            Some(Drag::Move { .. }) => {
                self.finish_move(at.rounded());
                emit_edit(self, EditEvent::MoveDragEnd);
                self.commit_drag_checkpoint();
            }
            Some(Drag::Handle { .. } | Drag::Pan { .. }) | None => {
                self.drag = None;
                self.commit_drag_checkpoint();
            }
        }
        self.release_draft(self.snap_pt(at.rounded()));
        self.refresh_hover_hit(at);
    }

    /// Right-click: rotate while dragging/placing, otherwise the caller shows the context menu.
    pub fn right_click(&mut self, world: Point) -> bool {
        match &mut self.drag {
            Some(Drag::Move { .. }) => {
                let pivot = self.snap_pt(world);
                self.view.hover.at = Some(pivot);
                self.rotate_selected_around(pivot);
                return true;
            }
            Some(Drag::PlaceClone { .. }) => {
                let pivot = self.snap_pt(world);
                self.view.hover.at = Some(pivot);
                self.rotate_clones(pivot);
                return true;
            }
            Some(Drag::Marquee { kept, .. }) => {
                self.view.selected = std::mem::take(kept);
                self.drag = None;
                return true;
            }
            Some(Drag::Handle { .. } | Drag::Pan { .. }) => return true,
            None => {}
        }
        if self.tool == Tool::Ruler {
            self.cancel_draft();
            self.ruler_segments.clear();
        } else if self.draft.is_some() {
            self.cancel_draft();
        } else if self.placing_component() {
            self.pending_rotations = (self.pending_rotations + 1) % 4;
        } else {
            return false;
        }
        true
    }

    /// Select what the context menu is about.
    pub fn prepare_context_menu(&mut self, at: impl Into<WorldPos>) {
        let at = at.into();
        self.view.hover.at = Some(self.snap_pt(at.rounded()));
        match self.pick(at) {
            Some(hit) if self.view.selected.contains(&hit.index) => {}
            hit => self.view.selected = hit.map(|h| h.index).into_iter().collect(),
        }
    }

    /// True while the scene must follow the pointer (drag, draft, or component to place).
    pub fn scene_follows_pointer(&self) -> bool {
        self.gesture_in_progress() || self.placing_component()
    }

    /// True while a drag or a draft ties the pointer to the pane where it started.
    pub fn gesture_in_progress(&self) -> bool {
        self.drag.is_some() || self.draft.is_some()
    }
}
