//! WebGL2 renderer.

mod batch;

use fidorust_core::consts::HANDLE_RADIUS_PX;
use glow::{Context, HasContext};
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::scene::{CircleInstance, FillVertex, Frame, LayerEnd, LineInstance, PadHole, Scene};
use batch::Batch;

const BACKGROUND_FS: &str = include_str!("../shaders/background.glsl");
const SCREEN_VS: &str = include_str!("../shaders/screen.vert.glsl");
const VIEW_VS: &str = include_str!("../shaders/view.glsl");

pub struct Renderer {
    gl: Context,
    grid: Batch<()>,
    fills: Batch<FillVertex>,
    lines: Batch<LineInstance>,
    circles: Batch<CircleInstance>,
    holes: Batch<PadHole>,
    handles: Batch<[f32; 2]>,
    marquee: Batch<()>,
}

impl Renderer {
    pub fn from_canvas(canvas: &HtmlCanvasElement) -> Result<Self, String> {
        let context = canvas
            .get_context("webgl2")
            .map_err(|e| format!("{e:?}"))?
            .ok_or("WebGL2 not available")?
            .dyn_into()
            .map_err(|_| "not a WebGL2 context")?;
        let gl = Context::from_webgl2_context(context);
        unsafe {
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        }
        Ok(Self {
            grid: Batch::quads(
                &gl,
                &[SCREEN_VS],
                &[BACKGROUND_FS, include_str!("../shaders/grid.frag.glsl")],
                &[],
            )?,
            fills: Batch::triangles(
                &gl,
                &[VIEW_VS, include_str!("../shaders/fill.vert.glsl")],
                &[include_str!("../shaders/fill.frag.glsl")],
                &[2, 4],
            )?,
            lines: Batch::quads(
                &gl,
                &[VIEW_VS, include_str!("../shaders/line.vert.glsl")],
                &[include_str!("../shaders/line.frag.glsl")],
                &[4, 1, 4],
            )?,
            circles: Batch::quads(
                &gl,
                &[VIEW_VS, include_str!("../shaders/circle.vert.glsl")],
                &[include_str!("../shaders/circle.frag.glsl")],
                &[2, 2, 2, 4],
            )?,
            holes: Batch::quads(
                &gl,
                &[VIEW_VS, include_str!("../shaders/hole.vert.glsl")],
                &[BACKGROUND_FS, include_str!("../shaders/hole.frag.glsl")],
                &[3],
            )?,
            handles: Batch::quads(
                &gl,
                &[VIEW_VS, include_str!("../shaders/handle.vert.glsl")],
                &[include_str!("../shaders/handle.frag.glsl")],
                &[2],
            )?,
            marquee: Batch::quads(
                &gl,
                &[SCREEN_VS],
                &[include_str!("../shaders/marquee.frag.glsl")],
                &[],
            )?,
            gl,
        })
    }

    pub fn draw(&self, scene: &Scene, frame: &Frame) {
        let gl = &self.gl;
        let [r, g, b] = frame.palette.bg;
        unsafe {
            gl.viewport(0, 0, frame.size.0 as i32, frame.size.1 as i32);
            gl.clear_color(r, g, b, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        if frame.grid.is_some() {
            self.set_view(&self.grid, frame);
            self.set_background(&self.grid, frame);
            self.grid.draw_one(gl);
        }
        self.draw_layers(scene, frame);
        self.draw_handles(scene, frame);
        self.draw_marquee(scene, frame);
        unsafe { gl.bind_vertex_array(None) };
    }

    fn set_view<T>(&self, batch: &Batch<T>, frame: &Frame) {
        batch.set(&self.gl, "u_pan", &<[f32; 2]>::from(frame.pan));
        batch.set(&self.gl, "u_zoom", &[frame.zoom]);
        batch.set(&self.gl, "u_res", &<[f32; 2]>::from(frame.size));
    }

    fn set_background<T>(&self, batch: &Batch<T>, frame: &Frame) {
        let pitch = <[f32; 2]>::from(frame.grid.unwrap_or_default());
        batch.set(&self.gl, "u_grid", &pitch);
        batch.set(&self.gl, "u_bg", &frame.palette.bg);
        batch.set(&self.gl, "u_gridcol", &frame.palette.grid);
    }

    /// The order within a layer is the one of [`Scene`].
    fn draw_layers(&self, scene: &Scene, frame: &Frame) {
        let gl = &self.gl;
        self.set_view(&self.fills, frame);
        self.set_view(&self.lines, frame);
        self.set_view(&self.circles, frame);
        self.set_view(&self.holes, frame);
        self.set_background(&self.holes, frame);
        let show_grid = if frame.grid.is_some() { 1.0 } else { 0.0 };
        self.holes.set(gl, "u_show_grid", &[show_grid]);

        self.fills.upload(gl, &scene.fills);
        self.lines.upload(gl, &scene.lines);
        self.circles.upload(gl, &scene.circles);
        self.holes.upload(gl, &scene.pad_holes);

        let mut from = LayerEnd::default();
        for &to in &scene.layers {
            self.fills.draw(gl, from.fills..to.fills);
            self.lines.draw(gl, from.lines..to.lines);
            self.circles.draw(gl, from.circles..to.circles);
            self.holes.draw(gl, from.pad_holes..to.pad_holes);
            from = to;
        }
    }

    fn draw_handles(&self, scene: &Scene, frame: &Frame) {
        if scene.handles.is_empty() {
            return;
        }
        let gl = &self.gl;
        self.set_view(&self.handles, frame);
        self.handles.set(gl, "u_radius", &[HANDLE_RADIUS_PX]);
        self.handles.set(gl, "u_color", &frame.palette.selection);
        self.handles.upload(gl, &scene.handles);
        self.handles.draw(gl, 0..scene.handles.len());
    }

    fn draw_marquee(&self, scene: &Scene, frame: &Frame) {
        let Some(marquee) = scene.marquee else {
            return;
        };
        let gl = &self.gl;
        self.marquee.set(gl, "u_rect", &marquee.corners);
        self.marquee.set(gl, "u_res", &<[f32; 2]>::from(frame.size));
        self.marquee.set(gl, "u_color", &marquee.color);
        self.marquee.draw_one(gl);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.grid.delete(&self.gl);
        self.fills.delete(&self.gl);
        self.lines.delete(&self.gl);
        self.circles.delete(&self.gl);
        self.holes.delete(&self.gl);
        self.handles.delete(&self.gl);
        self.marquee.delete(&self.gl);
    }
}
