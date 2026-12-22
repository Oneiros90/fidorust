//! Pointer, draft, and marquee interaction.

use super::{Draft, Drag, Editor, Tool};
use crate::consts::{ZOOM_MAX_WHEEL, ZOOM_TOOL_FACTOR};
use crate::geom::Point;
use crate::hit::{hit_test, marquee_select, HitQuery};
use crate::primitive::{
    Bezier, Connection, Ellipse, Line, PadAccess, PcbBoard, PcbPad, PcbTrack, Poly, Primitive,
    Rect, Text,
};

impl Editor {
    pub(super) fn pick_at(&self, x: f64, y: f64) -> Option<crate::hit::Hit> {
        hit_test(
            &self.doc.primitives,
            &self.libs,
            &self.doc.layers,
            &self.selected,
            HitQuery {
                x,
                y,
                zoom: self.zoom,
                defaults: &self.doc.defaults,
            },
        )
    }

    pub(super) fn refresh_hover_hit(&mut self, x: f64, y: f64) {
        let hit = self.pick_at(x, y);
        self.hover_hit = hit.is_some();
        self.hover_index = if self.tool == Tool::Select {
            hit.map(|h| h.index)
        } else {
            None
        };
    }

    /// Start a selection marquee at `screen`, even if a primitive is under the cursor.
    /// Used by right-drag; left-click empty space shares the same path.
    pub fn begin_marquee(&mut self, screen: (f32, f32), shift: bool) {
        if self.tool != Tool::Select {
            return;
        }
        if !shift {
            self.selected.clear();
        }
        let kept = self.selected.clone();
        self.drag = Some(Drag::Marquee {
            start: screen,
            current: screen,
            kept,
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
        let (start, current, kept) = (*start, *current, kept.clone());
        let a = self.screen_to_world(start.0, start.1);
        let b = self.screen_to_world(current.0, current.1);
        let extra = marquee_select(&self.doc.primitives, &self.libs, &self.doc.layers, a, b);
        self.selected.clear();
        self.selected.extend(kept);
        for i in extra {
            if !self.selected.contains(&i) {
                self.selected.push(i);
            }
        }
    }

    /// Translation of a move drag from `grab` to `world`. Both ends snap the same way, so
    /// changing the pitch mid-drag does not make the selection jump away from the pointer.
    fn move_offset(&self, grab: Point, world: Point) -> Point {
        let (from, to) = (self.snap_pt(grab), self.snap_pt(world));
        Point::new(to.x - from.x, to.y - from.y)
    }

    pub fn pointer_down(&mut self, world: Point, screen: (f32, f32), shift: bool, pan_mod: bool) {
        self.pointer_down_at(
            world.x as f64,
            world.y as f64,
            world,
            screen,
            shift,
            pan_mod,
        );
    }

    pub fn pointer_down_at(
        &mut self,
        hx: f64,
        hy: f64,
        world: Point,
        screen: (f32, f32),
        shift: bool,
        pan_mod: bool,
    ) {
        let pt = self.snap_pt(world);
        self.refresh_hover_hit(hx, hy);
        if matches!(&self.drag, Some(Drag::PlaceClone { .. })) {
            if !pan_mod {
                self.place_pending_clone_at(pt);
            }
            return;
        }
        if pan_mod || self.tool == Tool::Pan {
            self.drag = Some(Drag::Pan {
                start_screen: screen,
                pan0: self.pan,
            });
            return;
        }
        match self.tool {
            Tool::Select => {
                if let Some(hit) = self.pick_at(hx, hy) {
                    if !shift && !self.selected.contains(&hit.index) {
                        self.selected.clear();
                    }
                    if !self.selected.contains(&hit.index) {
                        self.selected.push(hit.index);
                    }
                    if let Some(h) = hit.handle {
                        self.begin_drag_checkpoint();
                        self.drag = Some(Drag::Handle {
                            index: hit.index,
                            handle: h,
                        });
                        // The handle stays put until the pointer moves, even if the pitch changes.
                        self.pointer = None;
                        crate::ext::emit_edit(self, crate::ext::EditEvent::GeometryBegin);
                    } else {
                        self.begin_drag_checkpoint();
                        self.drag = Some(Drag::Move {
                            grab: world,
                            offset: Point::new(0, 0),
                            duplicate: false,
                        });
                        crate::ext::emit_edit(self, crate::ext::EditEvent::MoveDragBegin);
                        crate::ext::emit_edit(self, crate::ext::EditEvent::GeometryBegin);
                    }
                } else {
                    self.begin_marquee(screen, shift);
                }
            }
            Tool::Pin => {
                self.push_undo();
                self.doc.insert(Primitive::pin(pt, self.layer));
            }
            Tool::Connection => {
                self.push_undo();
                self.doc.insert(Primitive::Connection(Connection {
                    pos: pt,
                    layer: self.layer,
                }));
            }
            Tool::PcbPad => {
                self.push_undo();
                self.doc.insert(Primitive::PcbPad(PcbPad {
                    pos: pt,
                    dx: self.doc.defaults.pad.dx,
                    dy: self.doc.defaults.pad.dy,
                    hole: self.doc.defaults.pad.hole,
                    style: self.doc.defaults.pad.style,
                    layer: self.layer,
                    access: PadAccess::Both,
                    label_id: None,
                }));
            }
            Tool::Text => {
                self.push_undo();
                let text = &self.doc.defaults.text;
                self.doc.insert(Primitive::Text(Text {
                    pos: pt,
                    sy: text.sy,
                    sx: text.sx,
                    angle: 0,
                    style: text.style,
                    layer: self.layer,
                    font: text.font.clone(),
                    text: self.pending_text.clone(),
                    simple: false,
                    label_id: None,
                }));
            }
            Tool::Component => {
                let _ = self.insert_pending_component_at(pt);
            }
            Tool::Zoom => {
                self.zoom = (self.zoom * ZOOM_TOOL_FACTOR).min(ZOOM_MAX_WHEEL);
            }
            Tool::PadLink => {}
            Tool::Line
            | Tool::Rect
            | Tool::Ellipse
            | Tool::PcbTrack
            | Tool::PcbBoard
            | Tool::Ruler => {
                if let Some(d) = self.draft.as_mut() {
                    Self::set_draft_endpoint(d, pt);
                } else {
                    self.draft = Some(Draft {
                        tool: self.tool,
                        points: vec![pt],
                    });
                }
            }
            Tool::Poly | Tool::Bezier => {
                if let Some(d) = self.draft.as_mut() {
                    d.points.push(pt);
                } else {
                    self.draft = Some(Draft {
                        tool: self.tool,
                        points: vec![pt],
                    });
                }
            }
            Tool::Pan => {}
        }
    }

    pub fn pointer_move(&mut self, world: Point, screen: (f32, f32)) {
        self.pointer_move_at(world.x as f64, world.y as f64, world, screen);
    }

    pub fn pointer_move_at(&mut self, hx: f64, hy: f64, world: Point, screen: (f32, f32)) {
        let pt = self.snap_pt(world);
        self.pointer = Some(screen);
        self.hover = Some(pt);
        if self.drag.is_none() {
            self.refresh_hover_hit(hx, hy);
        }
        if let Some(d) = &mut self.draft {
            if d.tool.is_two_point_draw() || d.tool == Tool::Ruler {
                Self::set_draft_endpoint(d, pt);
            } else if matches!(d.tool, Tool::Poly | Tool::Bezier) {
                match d.points.len() {
                    0 | 1 => d.points.push(pt),
                    _ => {}
                }
            }
        }
        match &self.drag {
            Some(Drag::Move {
                grab,
                offset,
                duplicate,
            }) => {
                let duplicate = *duplicate;
                let target = self.move_offset(*grab, world);
                let delta = Point::new(target.x - offset.x, target.y - offset.y);
                if delta != Point::new(0, 0) {
                    if !duplicate {
                        self.translate_selected(delta);
                    }
                    if let Some(Drag::Move { offset, .. }) = &mut self.drag {
                        *offset = target;
                    }
                    if !duplicate {
                        crate::ext::emit_edit(self, crate::ext::EditEvent::MoveDragChange);
                        crate::ext::emit_edit(self, crate::ext::EditEvent::GeometryChange);
                    }
                }
            }
            Some(Drag::Handle { index, handle }) => {
                let (i, h) = (*index, *handle);
                if let Some(p) = self.doc.primitives.get_mut(i) {
                    p.set_control_point(h, pt);
                }
                crate::ext::emit_edit(self, crate::ext::EditEvent::GeometryChange);
            }
            Some(Drag::Pan { start_screen, pan0 }) => {
                self.pan = (
                    pan0.0 + (screen.0 - start_screen.0),
                    pan0.1 + (screen.1 - start_screen.1),
                );
            }
            Some(Drag::Marquee { .. }) => {
                if let Some(Drag::Marquee { current, .. }) = &mut self.drag {
                    *current = screen;
                }
                self.apply_marquee_hits();
            }
            Some(Drag::PlaceClone { .. }) => self.move_place_clone(pt),
            None => {}
        }
    }

    pub fn pointer_up(&mut self, world: Point) {
        self.pointer_up_at(world.x as f64, world.y as f64, world);
    }

    pub fn pointer_up_at(&mut self, hx: f64, hy: f64, world: Point) {
        let pt = self.snap_pt(world);
        if matches!(&self.drag, Some(Drag::PlaceClone { .. })) {
            return;
        }
        if matches!(&self.drag, Some(Drag::Marquee { .. })) {
            self.apply_marquee_hits();
        }
        let was_move_drag = matches!(&self.drag, Some(Drag::Move { .. }));
        let was_handle_drag = matches!(&self.drag, Some(Drag::Handle { .. }));
        match self.drag.take() {
            Some(Drag::Marquee { .. }) => {
                self.drag_checkpoint = None;
                self.refresh_hover_hit(hx, hy);
                return;
            }
            Some(Drag::Move {
                grab,
                duplicate: true,
                ..
            }) => {
                let offset = self.move_offset(grab, world);
                if offset != Point::new(0, 0) {
                    self.insert_translated_clones(offset.x, offset.y);
                }
            }
            _ => {}
        }
        if was_move_drag {
            crate::ext::emit_edit(self, crate::ext::EditEvent::MoveDragEnd);
        }
        if was_move_drag || was_handle_drag {
            crate::ext::emit_edit(self, crate::ext::EditEvent::GeometryEnd);
        }
        self.commit_drag_checkpoint();
        if let Some(d) = self.draft.take() {
            if d.tool.is_two_point_draw() {
                if !self.commit_two_point_draft(&d) {
                    if let Some(&start) = d.points.first() {
                        self.draft = Some(Draft {
                            tool: d.tool,
                            points: vec![start],
                        });
                    }
                }
            } else {
                match d.tool {
                    Tool::Ruler => {
                        if d.points.len() >= 2 && d.points[0] != d.points[1] {
                            self.ruler_segments.push((d.points[0], d.points[1]));
                        } else {
                            self.draft = Some(d);
                        }
                    }
                    Tool::Poly => {
                        let mut pts = d.points;
                        pts.push(pt);
                        if pts.len() >= 2 {
                            self.draft = Some(Draft {
                                tool: Tool::Poly,
                                points: pts,
                            });
                        }
                    }
                    Tool::Bezier => {
                        let mut pts = d.points;
                        pts.push(pt);
                        let ready = pts.len() >= 4;
                        self.draft = Some(Draft {
                            tool: Tool::Bezier,
                            points: pts.clone(),
                        });
                        if ready {
                            self.push_undo();
                            self.doc.insert(Primitive::Bezier(Bezier {
                                p0: pts[0],
                                p1: pts[1],
                                p2: pts[2],
                                p3: pts[3],
                                layer: self.layer,
                            }));
                            self.draft = None;
                        }
                    }
                    _ => {}
                }
            }
        }
        self.refresh_hover_hit(hx, hy);
    }

    fn set_draft_endpoint(d: &mut Draft, pt: Point) {
        if d.points.len() < 2 {
            d.points.push(pt);
        } else {
            d.points[1] = pt;
        }
    }

    fn commit_two_point_draft(&mut self, d: &Draft) -> bool {
        if d.points.len() < 2 || d.points[0] == d.points[1] {
            return false;
        }
        let a = d.points[0];
        let b = d.points[1];
        let prim = match d.tool {
            Tool::Line => Primitive::Line(Line {
                a,
                b,
                layer: self.layer,
            }),
            Tool::Rect => Primitive::Rect(Rect {
                a,
                b,
                filled: self.doc.defaults.rect.filled,
                layer: self.layer,
            }),
            Tool::PcbBoard => Primitive::PcbBoard(PcbBoard {
                a,
                b,
                filled: self.doc.defaults.board.filled,
                layer: self.layer,
            }),
            Tool::Ellipse => Primitive::Ellipse(Ellipse {
                a,
                b,
                filled: self.doc.defaults.ellipse.filled,
                layer: self.layer,
            }),
            Tool::PcbTrack => Primitive::PcbTrack(PcbTrack {
                a,
                b,
                width: self.doc.defaults.track_width,
                layer: self.layer,
            }),
            _ => return false,
        };
        self.push_undo();
        self.doc.insert(prim);
        true
    }

    pub fn finish_poly(&mut self) {
        if let Some(d) = self.draft.take() {
            if d.tool == Tool::Poly && d.points.len() >= 2 {
                self.push_undo();
                self.doc.insert(Primitive::Poly(Poly {
                    pts: d.points,
                    filled: self.doc.defaults.poly.filled,
                    layer: self.layer,
                }));
            }
        }
    }

    pub fn cancel_draft(&mut self) {
        self.draft = None;
        self.drag = None;
        self.commit_drag_checkpoint();
    }
}
