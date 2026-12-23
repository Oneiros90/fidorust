//! Zoom, pan, and coordinate mapping.

use super::{Drag, Editor};
use crate::consts::{FIT_MARGIN, WHEEL_ZOOM_FACTOR, ZOOM_MAX_FIT, ZOOM_MAX_WHEEL, ZOOM_MIN};
use crate::geom::{snap, Point};

impl Editor {
    /// Snap pitch in effect. Everything that snaps goes through here.
    fn snap_pitch(&self) -> (i32, i32) {
        if self.snap_bypass || !self.doc.snap_enable {
            (1, 1)
        } else {
            (self.doc.snap, self.doc.snap_y)
        }
    }

    pub fn snap_pt(&self, p: Point) -> Point {
        let (x, y) = self.snap_pitch();
        Point::new(snap(p.x, x), snap(p.y, y))
    }

    /// Snap as if the pitch were 1 while `on`. Whatever follows the pointer (hover, drafts,
    /// drags, ghosts) is updated at once, without waiting for the pointer to move.
    /// Returns whether anything changed.
    pub fn set_snap_bypass(&mut self, on: bool) -> bool {
        if self.snap_bypass == on {
            return false;
        }
        self.snap_bypass = on;
        let mut panes = 0..if self.split() { 2 } else { 1 };
        if let Some((pane, screen)) = panes.find_map(|i| Some((i, self.pane_pointer(i)?))) {
            self.pointer_move_on_pane(pane, screen);
        }
        true
    }

    /// Snap a translation so copies stay on the same lattice as the original.
    pub(super) fn snap_delta(&self, dx: i32, dy: i32) -> Point {
        self.snap_pt(Point::new(dx, dy))
    }

    pub fn wheel_zoom(&mut self, screen: (f32, f32), delta: f32) {
        let factor = if delta < 0.0 {
            WHEEL_ZOOM_FACTOR
        } else {
            1.0 / WHEEL_ZOOM_FACTOR
        };
        self.zoom_at(screen, factor);
    }

    /// Multiply the zoom by `factor`, keeping the world point under `screen` still.
    pub fn zoom_at(&mut self, screen: (f32, f32), factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let old = self.zoom;
        self.zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX_WHEEL);
        let wx = (screen.0 - self.pan.0) / old;
        let wy = (screen.1 - self.pan.1) / old;
        self.pan.0 = screen.0 - wx * self.zoom;
        self.pan.1 = screen.1 - wy * self.zoom;
        self.store_active_pane();
    }

    /// Shift the view by `delta` canvas pixels. A drag that remembers screen positions
    /// moves with it, so it stays anchored to the same spot on the sheet.
    pub fn pan_by(&mut self, delta: (f32, f32)) {
        let shift = |p: &mut (f32, f32)| {
            p.0 += delta.0;
            p.1 += delta.1;
        };
        shift(&mut self.pan);
        match &mut self.drag {
            Some(Drag::Pan { pan0, .. }) => shift(pan0),
            Some(Drag::Marquee { start, .. }) => shift(start),
            _ => {}
        }
        self.store_active_pane();
    }

    pub fn screen_to_world(&self, sx: f32, sy: f32) -> Point {
        let (x, y) = self.screen_to_world_xy(sx, sy);
        Point::new(x.round() as i32, y.round() as i32)
    }

    /// Unrounded world LU for hit-testing (preserves sub-LU cursor position).
    pub fn screen_to_world_xy(&self, sx: f32, sy: f32) -> (f64, f64) {
        self.screen_to_world_xy_pane(self.active_pane(), sx, sy)
    }

    pub fn pane_zoom(&self, pane: usize) -> f32 {
        if pane == self.active_pane() {
            self.zoom
        } else {
            self.panes[pane.min(1)].zoom
        }
    }

    pub fn pane_pan(&self, pane: usize) -> (f32, f32) {
        if pane == self.active_pane() {
            self.pan
        } else {
            self.panes[pane.min(1)].pan
        }
    }

    pub fn pane_selected(&self, pane: usize) -> &[usize] {
        if pane == self.active_pane() {
            &self.selected
        } else {
            &self.panes[pane.min(1)].selected
        }
    }

    pub fn pane_hover_index(&self, pane: usize) -> Option<usize> {
        if pane == self.active_pane() {
            self.hover_index
        } else {
            self.panes[pane.min(1)].hover_index
        }
    }

    pub fn pane_hover(&self, pane: usize) -> Option<Point> {
        if pane == self.active_pane() {
            self.hover
        } else {
            self.panes[pane.min(1)].hover
        }
    }

    pub fn pane_hover_hit(&self, pane: usize) -> bool {
        if pane == self.active_pane() {
            self.hover_hit
        } else {
            self.panes[pane.min(1)].hover_hit
        }
    }

    fn pane_pointer(&self, pane: usize) -> Option<(f32, f32)> {
        if pane == self.active_pane() {
            self.pointer
        } else {
            self.panes[pane.min(1)].pointer
        }
    }

    pub fn pane_sheet(&self, pane: usize) -> &crate::document::Sheet {
        let i = self.panes[pane.min(1)].sheet_index;
        let i = i.min(self.doc.sheets.len().saturating_sub(1));
        &self.doc.sheets[i]
    }

    pub fn pane_sheet_index(&self, pane: usize) -> usize {
        self.panes[pane.min(1)].sheet_index
    }

    pub fn screen_to_world_xy_pane(&self, pane: usize, sx: f32, sy: f32) -> (f64, f64) {
        let zoom = self.pane_zoom(pane);
        let pan = self.pane_pan(pane);
        (((sx - pan.0) / zoom) as f64, ((sy - pan.1) / zoom) as f64)
    }

    pub fn world_to_screen_pane(&self, pane: usize, wx: f32, wy: f32) -> (f32, f32) {
        let zoom = self.pane_zoom(pane);
        let pan = self.pane_pan(pane);
        (wx * zoom + pan.0, wy * zoom + pan.1)
    }

    pub fn world_to_screen(&self, wx: f32, wy: f32) -> (f32, f32) {
        (wx * self.zoom + self.pan.0, wy * self.zoom + self.pan.1)
    }

    pub fn fit_view(&mut self, w: f32, h: f32) {
        let bb = self.doc.aabb(&self.libs);
        if bb.is_empty() {
            self.zoom = 4.0;
            self.pan = (FIT_MARGIN, FIT_MARGIN);
            self.store_active_pane();
            return;
        }
        let margin = FIT_MARGIN;
        let zw = (w - margin * 2.0) / bb.width().max(1) as f32;
        let zh = (h - margin * 2.0) / bb.height().max(1) as f32;
        self.zoom = zw.min(zh).clamp(ZOOM_MIN, ZOOM_MAX_FIT);
        self.pan = (
            margin - bb.min.x as f32 * self.zoom,
            margin - bb.min.y as f32 * self.zoom,
        );
        self.store_active_pane();
    }

    /// Fit one pane to `w`×`h` canvas pixels and leave the pane you were using active.
    pub fn fit_pane_view(&mut self, pane: usize, w: f32, h: f32) {
        self.with_pane(pane, |ed| ed.fit_view(w, h));
    }
}
