//! Zoom, pan, and coordinate mapping.

use super::{Drag, Editor};
use crate::consts::{
    FIT_MARGIN, WHEEL_ZOOM_FACTOR, ZOOM_DEFAULT, ZOOM_MAX_FIT, ZOOM_MAX_WHEEL, ZOOM_MIN,
};
use crate::geom::{snap, Point, WorldPos};

impl Editor {
    pub fn zoom(&self) -> f32 {
        self.view.zoom
    }

    pub fn pan(&self) -> (f32, f32) {
        self.view.pan
    }

    pub fn snap_pt(&self, p: Point) -> Point {
        let (x, y) = if self.snap_bypass || !self.doc.snap_enable {
            (1, 1)
        } else {
            (self.doc.snap, self.doc.snap_y)
        };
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
        if let Some((pane, screen)) = self.pointer() {
            self.pointer_move_on_pane(pane, screen);
        }
        true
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
        let view = &mut *self.view;
        let zoom = (view.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX_WHEEL);
        let keep = |screen: f32, pan: f32| screen - (screen - pan) / view.zoom * zoom;
        view.pan = (keep(screen.0, view.pan.0), keep(screen.1, view.pan.1));
        view.zoom = zoom;
    }

    /// Shift the view by `delta` canvas pixels. A drag that remembers screen positions
    /// moves with it, so it stays anchored to the same spot on the sheet.
    pub fn pan_by(&mut self, delta: (f32, f32)) {
        let shift = |p: &mut (f32, f32)| {
            p.0 += delta.0;
            p.1 += delta.1;
        };
        shift(&mut self.view.pan);
        match &mut self.drag {
            Some(Drag::Pan { pan0, .. }) => shift(pan0),
            Some(Drag::Marquee { start, .. }) => shift(start),
            _ => {}
        }
    }

    pub fn screen_to_world(&self, sx: f32, sy: f32) -> WorldPos {
        self.pane_screen_to_world(self.active_pane(), sx, sy)
    }

    pub fn pane_screen_to_world(&self, pane: usize, sx: f32, sy: f32) -> WorldPos {
        let zoom = self.pane_zoom(pane);
        let pan = self.pane_pan(pane);
        WorldPos {
            x: f64::from((sx - pan.0) / zoom),
            y: f64::from((sy - pan.1) / zoom),
        }
    }

    pub fn world_to_screen(&self, wx: f32, wy: f32) -> (f32, f32) {
        let (zoom, pan) = (self.zoom(), self.pan());
        (wx * zoom + pan.0, wy * zoom + pan.1)
    }

    /// Show the whole sheet on a canvas of `w`×`h` pixels.
    pub fn fit_view(&mut self, w: f32, h: f32) {
        let bb = self.doc.aabb(&self.libs);
        if bb.is_empty() {
            self.view.zoom = ZOOM_DEFAULT;
            self.view.pan = (FIT_MARGIN, FIT_MARGIN);
            return;
        }
        let zoom_x = (w - FIT_MARGIN * 2.0) / bb.width().max(1) as f32;
        let zoom_y = (h - FIT_MARGIN * 2.0) / bb.height().max(1) as f32;
        let zoom = zoom_x.min(zoom_y).clamp(ZOOM_MIN, ZOOM_MAX_FIT);
        self.view.zoom = zoom;
        self.view.pan = (
            FIT_MARGIN - bb.min.x as f32 * zoom,
            FIT_MARGIN - bb.min.y as f32 * zoom,
        );
    }

    /// Fit one pane to `w`×`h` canvas pixels and leave the pane you were using active.
    pub fn fit_pane_view(&mut self, pane: usize, w: f32, h: f32) {
        self.with_pane(pane, |ed| ed.fit_view(w, h));
    }
}
