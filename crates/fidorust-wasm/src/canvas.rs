//! The canvas of each pane, and what part of the sheet it shows.

use fidorust_core::consts::DEFAULT_CANVAS;
use fidorust_core::CanvasTheme;
#[cfg(target_arch = "wasm32")]
use fidorust_gpu::renderer::Renderer;
use fidorust_gpu::theme::Theme;
use fidorust_gpu::{tessellate_pane, Frame};
#[cfg(not(target_arch = "wasm32"))]
use no_renderer::Renderer;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::App;

/// There is no WebGL out of the browser: tests draw nothing.
#[cfg(not(target_arch = "wasm32"))]
mod no_renderer {
    use fidorust_gpu::{Frame, Scene};
    use web_sys::HtmlCanvasElement;

    pub enum Renderer {}

    impl Renderer {
        pub fn from_canvas(_: &HtmlCanvasElement) -> Result<Self, String> {
            Err("WebGL2 not available".into())
        }

        pub fn draw(&self, _: &Scene, _: &Frame) {
            match *self {}
        }
    }
}

/// One slot per pane.
pub(crate) struct Canvases {
    renderers: [Option<Renderer>; 2],
    /// Pixels.
    sizes: [(f32, f32); 2],
}

impl Default for Canvases {
    fn default() -> Self {
        Self {
            renderers: [None, None],
            sizes: [DEFAULT_CANVAS; 2],
        }
    }
}

#[wasm_bindgen]
impl App {
    pub fn attach_pane_canvas(
        &mut self,
        pane: usize,
        canvas: HtmlCanvasElement,
    ) -> Result<(), String> {
        self.canvases.renderers[pane.min(1)] = Some(Renderer::from_canvas(&canvas)?);
        Ok(())
    }

    pub fn detach_pane_canvas(&mut self, pane: usize) {
        self.canvases.renderers[pane.min(1)] = None;
    }

    pub fn resize_pane(&mut self, pane: usize, w: f32, h: f32) {
        self.canvases.sizes[pane.min(1)] = (w.max(1.0), h.max(1.0));
    }

    pub fn set_theme(&mut self, theme: &str) {
        self.editor.set_canvas_theme(CanvasTheme::parse(theme));
    }

    pub fn render(&self) {
        let ed = &self.editor;
        // Both canvases look the same: the first overlay that recolours one recolours both.
        let mut overlays = (0..2).filter_map(|pane| ed.view_overlay_for_pane(pane)?.canvas);
        let palette = overlays
            .next()
            .unwrap_or(Theme::of(ed.canvas_theme()).canvas);
        let panes = if ed.split() { 2 } else { 1 };
        for pane in 0..panes {
            let Some(renderer) = &self.canvases.renderers[pane] else {
                continue;
            };
            let sheet = ed.pane_sheet(pane);
            let size = self.canvases.sizes[pane];
            let frame = Frame {
                size,
                pan: ed.pane_pan(pane),
                zoom: ed.pane_zoom(pane),
                grid: sheet
                    .show_grid
                    .then_some((sheet.grid as f32, sheet.grid_y as f32)),
                palette,
            };
            renderer.draw(&tessellate_pane(ed, pane, Some(size)), &frame);
        }
    }

    pub fn set_split(&mut self, on: bool) {
        self.editor.set_split(on);
    }

    /// Menus, keyboard and status refer to the sheet of the pane in focus. Moving, scrolling and
    /// zooming over the other pane do not change it.
    pub fn focus_pane(&mut self, pane: usize) {
        self.editor.focus_pane(pane);
    }

    pub fn set_pane_view(&mut self, pane: usize, zoom: f32, pan_x: f32, pan_y: f32) {
        self.editor.set_pane_view(pane, zoom, (pan_x, pan_y));
    }

    /// Show the whole sheet of the pane in focus.
    pub fn fit(&mut self) {
        self.fit_pane(self.editor.active_pane());
    }

    /// Show the whole sheet of a pane, in focus or not.
    pub fn fit_pane(&mut self, pane: usize) {
        let pane = pane.min(1);
        let (w, h) = self.canvases.sizes[pane];
        self.editor.fit_pane_view(pane, w, h);
    }

    /// One step of zoom around the pointer.
    pub fn wheel_on(&mut self, pane: usize, sx: f32, sy: f32, delta: f32) {
        self.editor
            .with_pane(pane, |ed| ed.wheel_zoom((sx, sy), delta));
    }

    /// Continuous zoom around the pointer (trackpad pinch).
    pub fn zoom_on(&mut self, pane: usize, sx: f32, sy: f32, factor: f32) {
        self.editor
            .with_pane(pane, |ed| ed.zoom_at((sx, sy), factor));
    }

    /// Shift the view by canvas pixels (trackpad scroll). The sheet slides under a still
    /// pointer, so hover, drafts and drags are updated as if the pointer had moved.
    pub fn pan_on(&mut self, pane: usize, sx: f32, sy: f32, dx: f32, dy: f32) {
        self.editor.with_pane(pane, |ed| ed.pan_by((dx, dy)));
        self.editor.pointer_move_on_pane(pane, (sx, sy));
    }
}
