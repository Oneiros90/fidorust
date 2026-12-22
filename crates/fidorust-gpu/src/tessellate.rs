//! Tessellate flattened primitives into GPU-friendly batches (world LU coordinates).

use std::collections::HashSet;

use fidorust_core::consts::{AABB_CULL_EXPAND, PIN_RADIUS, VIEW_CULL_MARGIN};
use fidorust_core::document::PrimitiveDefaults;
use fidorust_core::geom::{bezier_point, Point};
use fidorust_core::layers::{LayerId, LayerSet};
use fidorust_core::library::LibrarySet;
use fidorust_core::primitive::{
    Bezier, ComponentRef, Connection, Ellipse, Line, PcbBoard, PcbPad, PcbTrack, Pin, Poly,
    Primitive, Rect, Text, BEZIER_SEGMENTS_DRAW, ITALIC_SHEAR, STYLE_ITALIC, STYLE_MIRRORED,
};
use fidorust_core::{CanvasTheme, LabelLine, Tool};
use lyon::math::point;
use lyon::path::Path;
use lyon::tessellation::FillRule;

use crate::draft::add_draft;
use crate::label_lines::add_label_lines;
use crate::shapes::{path_ellipse, path_rect, path_rounded_rect, rect_corners};
use crate::theme::Rgb;
use fidorust_core::ViewOverlay;

pub use crate::draft::DraftParams;
pub use crate::scene::{
    CircleInstance, FillVertexGpu, HandleInstance, LineInstance, PadHole, Scene,
};
pub use crate::svg::{
    export_svg, scene_to_cursor_svg, scene_to_svg, scene_to_thumb_svg, CursorSvg,
};

const PCB_TRACK_CAP_SEGS: u32 = 24;

trait Tessellate {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32);
}

impl Tessellate for Line {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        scene.push_line(self.a, self.b, stroke_w, rgb, selected);
    }
}

impl Tessellate for Bezier {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        let (x0, y0) = (self.p0.x as f32, self.p0.y as f32);
        let mut prev_x = x0;
        let mut prev_y = y0;
        for i in 1..=BEZIER_SEGMENTS_DRAW {
            let t = i as f32 / BEZIER_SEGMENTS_DRAW as f32;
            let (x, y) = bezier_point(self.p0, self.p1, self.p2, self.p3, t);
            scene.push_line_f(prev_x, prev_y, x, y, stroke_w, rgb, selected);
            prev_x = x;
            prev_y = y;
        }
    }
}

impl Tessellate for Rect {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        let pts = rect_corners(self.a, self.b);
        if self.filled {
            scene.fill_polygon(&pts, rgb, selected);
        } else {
            scene.stroke_poly(&pts, true, stroke_w, rgb, selected);
        }
    }
}

impl Tessellate for PcbBoard {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        Rect {
            a: self.a,
            b: self.b,
            filled: self.filled,
            layer: self.layer,
        }
        .tessellate(scene, rgb, selected, stroke_w);
    }
}

impl Tessellate for Poly {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        if self.filled && self.pts.len() >= 3 {
            scene.fill_polygon(&self.pts, rgb, selected);
        } else {
            scene.stroke_poly(&self.pts, true, stroke_w, rgb, selected);
        }
    }
}

impl Tessellate for Ellipse {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, stroke_w: f32) {
        scene.push_ellipse(self.a, self.b, self.filled, stroke_w, rgb, selected);
    }
}

impl Tessellate for Connection {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, _stroke_w: f32) {
        scene.push_circle(
            self.pos.x as f32,
            self.pos.y as f32,
            1.0,
            1.0,
            0.0,
            0.0,
            rgb,
            selected,
        );
    }
}

impl Tessellate for Pin {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, _stroke_w: f32) {
        let r = PIN_RADIUS as f32;
        let (x, y) = (self.pos.x as f32, self.pos.y as f32);
        scene.push_circle(x, y, r, r, 0.0, 0.0, rgb, selected);
    }
}

impl Tessellate for PcbTrack {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, _stroke_w: f32) {
        add_pcb_track(scene, self.a, self.b, self.width, rgb, selected);
    }
}

impl Tessellate for PcbPad {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, _stroke_w: f32) {
        add_pcb_pad(
            scene, self.pos, self.dx, self.dy, self.hole, self.style, rgb, selected,
        );
    }
}

impl Tessellate for Text {
    fn tessellate(&self, scene: &mut Scene, rgb: [f32; 4], selected: bool, _stroke_w: f32) {
        let h = (self.sy as f32).max(2.0);
        let wch = (self.sx as f32).max(1.5);
        let mirrored = self.style & STYLE_MIRRORED != 0;
        let italic = self.style & STYLE_ITALIC != 0;
        let layout = fidorust_core::TextLayout::from_params(
            self.sx, self.sy, self.angle, self.style, &self.text,
        );
        let mut x_off = 0.0f32;
        let sel_f = Scene::flag(selected);
        for ch in self.text.chars() {
            for v in crate::font::glyph_triangles(&self.font, ch) {
                let mut ax = v[0] * wch + x_off;
                let ay = v[1] * h;
                if italic {
                    ax += (1.0 - v[1]) * wch * ITALIC_SHEAR;
                }
                if mirrored {
                    ax = -ax;
                }
                let ra = layout.map(ax, ay);
                scene.fills.push(FillVertexGpu {
                    x: self.pos.x as f32 + ra.0,
                    y: self.pos.y as f32 + ra.1,
                    r: rgb[0],
                    g: rgb[1],
                    b: rgb[2],
                    a: rgb[3],
                    selected: sel_f,
                });
            }
            x_off += wch;
        }
    }
}

impl Tessellate for ComponentRef {
    fn tessellate(&self, _scene: &mut Scene, _rgb: [f32; 4], _selected: bool, _stroke_w: f32) {}
}

fn add_pcb_track(scene: &mut Scene, a: Point, b: Point, width: i32, rgb: [f32; 4], selected: bool) {
    let ax = a.x as f32;
    let ay = a.y as f32;
    let bx = b.x as f32;
    let by = b.y as f32;
    let w = width as f32;
    let dx = bx - ax;
    let dy = by - ay;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        scene.push_circle(ax, ay, w * 0.5, w * 0.5, 0.0, 0.0, rgb, selected);
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let nx = -uy;
    let ny = ux;
    let hw = w * 0.5;
    let mut builder = Path::builder();
    builder.begin(point(ax + nx * hw, ay + ny * hw));
    builder.line_to(point(bx + nx * hw, by + ny * hw));
    for i in 1..=PCB_TRACK_CAP_SEGS {
        let t = std::f32::consts::PI * i as f32 / PCB_TRACK_CAP_SEGS as f32;
        let (st, ct) = t.sin_cos();
        builder.line_to(point(
            bx + nx * hw * ct + ux * hw * st,
            by + ny * hw * ct + uy * hw * st,
        ));
    }
    builder.line_to(point(ax - nx * hw, ay - ny * hw));
    for i in 1..=PCB_TRACK_CAP_SEGS {
        let t = std::f32::consts::PI * i as f32 / PCB_TRACK_CAP_SEGS as f32;
        let (st, ct) = t.sin_cos();
        builder.line_to(point(
            ax - nx * hw * ct - ux * hw * st,
            ay - ny * hw * ct - uy * hw * st,
        ));
    }
    builder.close();
    scene.fill_path(&builder.build(), FillRule::NonZero, rgb, selected);
}

#[allow(clippy::too_many_arguments)]
fn add_pcb_pad(
    scene: &mut Scene,
    pos: Point,
    dx: i32,
    dy: i32,
    hole: i32,
    style: fidorust_core::PadStyle,
    rgb: [f32; 4],
    selected: bool,
) {
    let cx = pos.x as f32;
    let cy = pos.y as f32;
    let hx = dx as f32 / 2.0;
    let hy = dy as f32 / 2.0;
    let hole_r = hole as f32 / 2.0;
    match style {
        fidorust_core::PadStyle::Oval => {
            let inner = if hole_r > 0.001 {
                (hole_r / hx.max(hy).max(0.001)).clamp(0.0, 0.98)
            } else {
                0.0
            };
            scene.push_circle(cx, cy, hx.max(0.5), hy.max(0.5), inner, 0.0, rgb, selected);
        }
        fidorust_core::PadStyle::Rectangular => {
            let mut builder = Path::builder();
            path_rect(&mut builder, cx, cy, hx, hy);
            if hole_r > 0.001 {
                path_ellipse(&mut builder, cx, cy, hole_r, hole_r, -1.0);
            }
            scene.fill_path(&builder.build(), FillRule::EvenOdd, rgb, selected);
        }
        fidorust_core::PadStyle::RoundedRect => {
            let mut builder = Path::builder();
            path_rounded_rect(&mut builder, cx, cy, hx, hy, hx * 0.5, hy * 0.5);
            if hole_r > 0.001 {
                path_ellipse(&mut builder, cx, cy, hole_r, hole_r, -1.0);
            }
            scene.fill_path(&builder.build(), FillRule::EvenOdd, rgb, selected);
        }
    }
    if hole_r > 0.001 {
        scene.pad_holes.push(PadHole {
            x: cx,
            y: cy,
            r: hole_r,
        });
    }
}

fn color(
    layers: &LayerSet,
    p: &Primitive,
    selected: bool,
    hovered: bool,
    theme: CanvasTheme,
    overlay: Option<&ViewOverlay>,
    top_index: Option<usize>,
) -> [f32; 4] {
    if selected {
        return Rgb::selection(theme).rgba(1.0);
    }
    let base = if let Some(overlay) = overlay {
        if let Some(c) = top_index.and_then(|i| overlay.tint_color(i)) {
            Rgb::from_rgba_u8(c)
        } else if let Some(ink) = overlay.ink {
            let rgba = if p.layer().index() == 0 {
                ink
            } else {
                overlay.other_ink.unwrap_or(ink)
            };
            Rgb::from_rgba_u8(rgba)
        } else {
            Rgb::from_rgba_u8(layers.color(p.layer()))
        }
    } else {
        Rgb::from_rgba_u8(layers.color(p.layer()))
    };
    if hovered {
        Rgb::mix_white(base, Rgb::HOVER_LIGHTEN)
    } else {
        base
    }
}

fn draft_stroke_width(defaults: &PrimitiveDefaults, tool: Option<Tool>) -> f32 {
    let h = match tool {
        Some(Tool::Line) => defaults.line_stroke_hundredths,
        Some(Tool::Bezier) => defaults.bezier_stroke_hundredths,
        Some(Tool::Rect) => defaults.rect.stroke_hundredths,
        Some(Tool::PcbBoard) => defaults.board.stroke_hundredths,
        Some(Tool::Ellipse) => defaults.ellipse.stroke_hundredths,
        Some(Tool::Poly) => defaults.poly.stroke_hundredths,
        _ => defaults.line_stroke_hundredths,
    };
    h as f32 / 100.0
}

#[allow(clippy::too_many_arguments)]
fn add_prim(
    scene: &mut Scene,
    p: &Primitive,
    layers: &LayerSet,
    selected: bool,
    hovered: bool,
    defaults: &PrimitiveDefaults,
    theme: CanvasTheme,
    overlay: Option<&ViewOverlay>,
    top_index: Option<usize>,
) {
    if !layers.visible(p.layer()) {
        return;
    }
    let rgb = color(layers, p, selected, hovered, theme, overlay, top_index);
    let stroke_w = defaults.stroke_width_for(p);
    fidorust_core::dispatch_primitive!(p, |q| q.tessellate(scene, rgb, selected, stroke_w));
}

fn group_by_layer<T>(
    n: usize,
    items: impl IntoIterator<Item = T>,
    layer_of: impl Fn(&T) -> usize,
) -> Vec<Vec<T>> {
    let mut by_layer: Vec<Vec<T>> = (0..n).map(|_| Vec::new()).collect();
    for item in items {
        let i = layer_of(&item);
        if i < n {
            by_layer[i].push(item);
        }
    }
    by_layer
}

pub fn tessellate_primitives(prims: &[Primitive], layers: &LayerSet) -> Scene {
    tessellate_primitives_with_defaults(prims, layers, &PrimitiveDefaults::default())
}

fn tessellate_primitives_with_defaults(
    prims: &[Primitive],
    layers: &LayerSet,
    defaults: &PrimitiveDefaults,
) -> Scene {
    let mut scene = Scene::default();
    let n = layers.len();
    let by_layer = group_by_layer(n, prims.iter(), |p| p.layer().index());
    for bucket in by_layer {
        for p in bucket {
            add_prim(
                &mut scene,
                p,
                layers,
                false,
                false,
                defaults,
                CanvasTheme::Light,
                None,
                None,
            );
        }
        scene.mark_layer_end();
    }
    scene
}

pub struct TessellateInput<'a> {
    pub primitives: &'a [Primitive],
    pub layers: &'a LayerSet,
    pub libs: &'a LibrarySet,
    pub selected: &'a [usize],
    pub hover: Option<usize>,
    /// Text being edited, drawn as typed so far and as if it was not selected.
    pub text_in_edit: Option<(usize, Text)>,
    pub hide_component_origin: bool,
    pub defaults: &'a PrimitiveDefaults,
    pub stroke_w: f32,
    pub zoom: f32,
    pub pan: (f32, f32),
    pub layer: LayerId,
    pub viewport: Option<(f32, f32)>,
    pub theme: CanvasTheme,
    pub pending: Vec<Primitive>,
    pub marquee: Option<(f32, f32, f32, f32)>,
    pub tool: Tool,
    pub ruler_segments: &'a [(Point, Point)],
    pub view: Option<&'a ViewOverlay>,
    pub label_lines: Vec<LabelLine>,
}

/// Flattened document geometry for file export: no draft, selection, handles, or pending components.
pub fn tessellate_export(
    prims: &[Primitive],
    layers: &LayerSet,
    libs: &LibrarySet,
    defaults: &PrimitiveDefaults,
) -> Scene {
    let expanded: Vec<Primitive> = prims
        .iter()
        .flat_map(|p| fidorust_core::library::expand_primitive(p, libs))
        .collect();
    tessellate_primitives_with_defaults(&expanded, layers, defaults)
}

pub fn tessellate(input: TessellateInput<'_>, draft: &DraftParams<'_>) -> Scene {
    tessellate_impl(input, draft)
}

fn tessellate_impl(input: TessellateInput<'_>, draft: &DraftParams<'_>) -> Scene {
    let view = input.viewport.map(|(w, h)| {
        let z = input.zoom.max(0.01);
        let x0 = ((0.0 - input.pan.0) / z).floor() as i32 - VIEW_CULL_MARGIN;
        let y0 = ((0.0 - input.pan.1) / z).floor() as i32 - VIEW_CULL_MARGIN;
        let x1 = ((w - input.pan.0) / z).ceil() as i32 + VIEW_CULL_MARGIN;
        let y1 = ((h - input.pan.1) / z).ceil() as i32 + VIEW_CULL_MARGIN;
        fidorust_core::geom::Aabb {
            min: Point::new(x0, y0),
            max: Point::new(x1, y1),
        }
    });
    let mut scene = Scene::default();
    let layers = input.layers;
    let preview = Rgb::preview(input.theme).rgba(1.0);
    let overlay = input.view;
    let in_view = |q: &Primitive| {
        view.as_ref()
            .map(|v| q.aabb().expand(AABB_CULL_EXPAND).intersects(v))
            .unwrap_or(true)
    };
    let foreground: HashSet<usize> = overlay
        .map(|v| v.foreground_ids.iter().copied().collect())
        .unwrap_or_default();
    let editing = input.text_in_edit.as_ref().map(|(i, _)| *i);
    let typed = input.text_in_edit.clone().map(|(_, t)| Primitive::Text(t));
    let shown = |i: usize, p: &Primitive| -> Vec<Primitive> {
        match &typed {
            Some(t) if editing == Some(i) => vec![t.clone()],
            _ => fidorust_core::library::expand_primitive(p, input.libs),
        }
    };
    let highlight = |i: usize| {
        let sel = input.selected.contains(&i) && editing != Some(i);
        let hov = !sel && input.hover == Some(i) && editing != Some(i);
        (sel, hov)
    };
    let expanded: Vec<(Option<usize>, bool, bool, Primitive)> = input
        .primitives
        .iter()
        .enumerate()
        .filter(|(i, _)| !foreground.contains(i))
        .flat_map(|(i, p)| {
            let (sel, hov) = highlight(i);
            shown(i, p)
                .into_iter()
                .filter(|q| in_view(q))
                .map(move |q| (Some(i), sel, hov, q))
        })
        .collect();
    let n = layers.len();
    let mut by_layer = group_by_layer(n, expanded, |(_, _, _, q)| q.layer().index());
    for q in input.pending {
        let i = q.layer().index();
        if i < n {
            by_layer[i].push((None, false, false, q));
        }
    }
    for (li, bucket) in by_layer.into_iter().enumerate() {
        for (top, sel, hov, q) in &bucket {
            add_prim(
                &mut scene,
                q,
                layers,
                *sel,
                *hov,
                input.defaults,
                input.theme,
                overlay,
                *top,
            );
        }
        if input.layer.index() == li {
            let draft_stroke = draft_stroke_width(input.defaults, draft.tool);
            add_draft(&mut scene, draft, preview, draft_stroke);
        }
        scene.mark_layer_end();
    }
    if input.tool == Tool::Ruler {
        crate::ruler::add_overlay(
            &mut scene,
            input.ruler_segments,
            draft,
            input.zoom,
            input.stroke_w,
            input.theme,
        );
        scene.mark_layer_end();
    }
    if let Some(overlay) = overlay {
        for &i in &overlay.foreground_ids {
            let Some(p) = input.primitives.get(i) else {
                continue;
            };
            let (sel, hov) = highlight(i);
            for q in shown(i, p) {
                if !in_view(&q) {
                    continue;
                }
                add_prim(
                    &mut scene,
                    &q,
                    layers,
                    sel,
                    hov,
                    input.defaults,
                    input.theme,
                    Some(overlay),
                    Some(i),
                );
            }
        }
        for s in &overlay.strokes {
            let rgb = Rgb::from_rgba_u8(s.color);
            if let Some(w) = s.width {
                add_pcb_track(&mut scene, s.a, s.b, w, rgb, false);
            } else {
                scene.push_line(s.a, s.b, input.stroke_w, rgb, false);
            }
        }
        for pad in &overlay.pads {
            add_pcb_pad(
                &mut scene,
                pad.pos,
                pad.dx,
                pad.dy,
                pad.hole,
                pad.style,
                Rgb::from_rgba_u8(pad.color),
                false,
            );
        }
        for m in &overlay.markers {
            let rgb = Rgb::from_rgba_u8(m.color);
            let r = if m.screen {
                m.radius / input.zoom.max(0.01)
            } else {
                m.radius
            };
            scene.push_circle(m.pos.x as f32, m.pos.y as f32, r, r, 0.0, 0.0, rgb, false);
        }
        if !overlay.markers.is_empty()
            || !overlay.foreground_ids.is_empty()
            || !overlay.strokes.is_empty()
            || !overlay.pads.is_empty()
        {
            scene.mark_layer_end();
        }
    }
    if !input.label_lines.is_empty() {
        add_label_lines(&mut scene, &input.label_lines, input.zoom, view.as_ref());
        scene.mark_layer_end();
    }
    for (i, p) in input.primitives.iter().enumerate() {
        if !input.selected.contains(&i) || editing == Some(i) {
            continue;
        }
        if input.hide_component_origin && p.is_component() {
            continue;
        }
        for h in p.control_points() {
            scene.handles.push(HandleInstance {
                x: h.x as f32,
                y: h.y as f32,
            });
        }
    }
    if let Some((x0, y0, x1, y1)) = input.marquee {
        scene.marquee = Some([x0, y0, x1, y1]);
        scene.marquee_color = [preview[0], preview[1], preview[2]];
    }
    scene
}
