//! Primitives being drawn, one point after the other.

use super::{Editor, Tool};
use crate::geom::Point;
use crate::primitive::Primitive;

#[derive(Clone, Debug)]
pub(super) struct Draft {
    pub tool: Tool,
    /// Never empty.
    pub points: Vec<Point>,
}

impl Draft {
    /// Drag or click-click to place two points; the others take a click for each point.
    fn has_two_ends(&self) -> bool {
        !matches!(self.tool, Tool::Poly | Tool::Bezier)
    }

    fn set_end(&mut self, pt: Point) {
        self.points.truncate(1);
        self.points.push(pt);
    }

    fn press(&mut self, pt: Point) {
        if self.has_two_ends() {
            self.set_end(pt);
        } else {
            self.points.push(pt);
        }
    }

    pub fn follow(&mut self, pt: Point) {
        if self.has_two_ends() || self.points.len() < 2 {
            self.set_end(pt);
        }
    }

    /// The two ends, when they are apart.
    fn ends(&self) -> Option<(Point, Point)> {
        match *self.points {
            [a, b, ..] if a != b => Some((a, b)),
            _ => None,
        }
    }
}

impl Editor {
    pub fn draft_points(&self) -> &[Point] {
        self.draft.as_ref().map_or(&[], |d| &d.points)
    }

    pub fn draft_tool(&self) -> Option<Tool> {
        self.draft.as_ref().map(|d| d.tool)
    }

    /// Segments measured with the ruler.
    pub fn ruler_segments(&self) -> &[(Point, Point)] {
        &self.ruler_segments
    }

    pub(super) fn press_draft(&mut self, pt: Point) {
        match &mut self.draft {
            Some(draft) => draft.press(pt),
            None => {
                self.draft = Some(Draft {
                    tool: self.tool,
                    points: vec![pt],
                });
            }
        }
    }

    /// Insert what is being drawn if it is complete, or go on.
    pub(super) fn release_draft(&mut self, pt: Point) {
        let Some(mut draft) = self.draft.take() else {
            return;
        };
        match draft.tool {
            Tool::Poly => draft.points.push(pt),
            Tool::Bezier => {
                draft.points.push(pt);
                if let [p0, p1, p2, p3, ..] = *draft.points {
                    self.push_undo();
                    let curve = Primitive::bezier(p0, p1, p2, p3, self.layer);
                    self.doc.insert(curve);
                    return;
                }
            }
            Tool::Ruler => {
                if let Some(segment) = draft.ends() {
                    self.ruler_segments.push(segment);
                    return;
                }
            }
            tool => {
                let ends = draft.ends();
                if let Some(p) = ends.and_then(|(a, b)| self.two_point_primitive(tool, a, b)) {
                    self.push_undo();
                    self.doc.insert(p);
                    return;
                }
                draft.points.truncate(1);
            }
        }
        self.draft = Some(draft);
    }

    fn two_point_primitive(&self, tool: Tool, a: Point, b: Point) -> Option<Primitive> {
        let (defaults, layer) = (&self.doc.defaults, self.layer);
        Some(match tool {
            Tool::Line => Primitive::line(a, b, layer),
            Tool::Rect => Primitive::rect(a, b, defaults.rect.filled, layer),
            Tool::Ellipse => Primitive::ellipse(a, b, defaults.ellipse.filled, layer),
            Tool::PcbTrack => Primitive::pcb_track(a, b, defaults.track_width, layer),
            Tool::PcbBoard => Primitive::pcb_board(a, b, defaults.board.filled, layer),
            _ => return None,
        })
    }

    pub fn finish_poly(&mut self) {
        let Some(draft) = self.draft.take() else {
            return;
        };
        if draft.tool == Tool::Poly && draft.points.len() >= 2 {
            self.push_undo();
            let filled = self.doc.defaults.poly.filled;
            let poly = Primitive::poly(draft.points, filled, self.layer);
            self.doc.insert(poly);
        }
    }

    /// Drop what is being drawn or dragged.
    pub fn cancel_draft(&mut self) {
        self.draft = None;
        self.drag = None;
        self.commit_drag_checkpoint();
    }
}
