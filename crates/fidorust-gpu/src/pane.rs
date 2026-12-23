//! What a pane of the editor shows.

use std::borrow::Cow;
use std::collections::HashSet;

use fidorust_core::consts::{AABB_CULL_EXPAND, VIEW_CULL_MARGIN};
use fidorust_core::library::artwork;
use fidorust_core::{Aabb, Editor, Point, Primitive, Tool, ViewOverlay};

use crate::draft::add_draft;
use crate::label_lines::add_label_lines;
use crate::primitives::by_layer;
use crate::ruler::add_rulers;
use crate::scene::{Marquee, Paint, Scene};
use crate::shapes::xy;
use crate::theme::{from_u8, hovered, opaque, Rgba, Theme};

/// Everything on a pane except for the grid. With the size of the `viewport` in pixels, what is out
/// of it is left out.
pub fn tessellate_pane(ed: &Editor, pane: usize, viewport: Option<(f32, f32)>) -> Scene {
    let view = PaneView {
        ed,
        pane,
        focused: pane == ed.active_pane(),
        prims: &ed.pane_sheet(pane).primitives,
        selected: ed.pane_selected(pane).iter().copied().collect(),
        in_edit: (pane == ed.active_pane())
            .then(|| ed.text_in_edit())
            .flatten()
            .map(|(index, text)| (index, Primitive::Text(text))),
        overlay: ed.view_overlay_for_pane(pane),
        area: viewport.map(|size| area_in_view(ed, pane, size)),
        theme: Theme::of(ed.canvas_theme()),
    };
    let mut scene = Scene::default();
    view.add_sheet(&mut scene);
    if ed.tool() == Tool::Ruler {
        let color = opaque(view.theme.accent);
        add_rulers(&mut scene, ed, pane, color);
        scene.end_layer();
    }
    if let Some(overlay) = view.overlay {
        view.add_overlay(&mut scene, overlay);
    }
    let label_lines = ed.pane_label_lines(pane);
    if !label_lines.is_empty() {
        let zoom = ed.pane_zoom(pane);
        add_label_lines(&mut scene, &label_lines, zoom, view.area.as_ref());
        scene.end_layer();
    }
    view.add_handles(&mut scene);
    if view.focused {
        scene.marquee = ed.marquee_screen_rect().map(|corners| Marquee {
            corners: corners.into(),
            color: view.theme.preview,
        });
    }
    scene
}

/// Part of the drawing on a screen of the given size, with some margin.
fn area_in_view(ed: &Editor, pane: usize, (width, height): (f32, f32)) -> Aabb {
    let zoom = ed.pane_zoom(pane).max(0.01);
    let (pan_x, pan_y) = ed.pane_pan(pane);
    let to_world = |screen: f32, pan: f32| (screen - pan) / zoom;
    let min = [to_world(0.0, pan_x), to_world(0.0, pan_y)].map(|v| v.floor() as i32);
    let max = [to_world(width, pan_x), to_world(height, pan_y)].map(|v| v.ceil() as i32);
    Aabb {
        min: Point::new(min[0], min[1]),
        max: Point::new(max[0], max[1]),
    }
    .expand(VIEW_CULL_MARGIN)
}

struct PaneView<'a> {
    ed: &'a Editor,
    pane: usize,
    /// The pane with the draft, the drag and the text in edit.
    focused: bool,
    prims: &'a [Primitive],
    selected: HashSet<usize>,
    /// Text in edit, as typed so far. It is drawn as if it was not selected.
    in_edit: Option<(usize, Primitive)>,
    overlay: Option<&'a ViewOverlay>,
    area: Option<Aabb>,
    theme: &'static Theme,
}

impl PaneView<'_> {
    /// The sheet layer by layer, with the draft on the current one.
    fn add_sheet(&self, scene: &mut Scene) {
        let foreground: HashSet<usize> = self
            .overlay
            .map(|o| o.foreground_ids.iter().copied().collect())
            .unwrap_or_default();
        let shown: Vec<(Option<usize>, Cow<[Primitive]>)> = (0..self.prims.len())
            .filter(|i| !foreground.contains(i))
            .map(|i| (Some(i), self.artwork(i)))
            .chain([(None, self.in_hand().into())])
            .collect();

        let drawn = shown.iter().flat_map(|(index, artwork)| {
            let in_view = artwork
                .iter()
                .filter(|p| index.is_none() || self.in_view(p));
            in_view.map(|p| (*index, p))
        });
        let layers = by_layer(drawn, &self.ed.doc().layers, |(_, p)| p.layer());
        for (i, layer) in layers.into_iter().enumerate() {
            for (index, p) in layer {
                self.add_primitive(scene, index, p);
            }
            if self.focused && self.ed.layer().index() == i {
                add_draft(scene, self.ed, opaque(self.theme.preview));
            }
            scene.end_layer();
        }
    }

    /// Copies being dragged and the component about to be placed.
    fn in_hand(&self) -> Vec<Primitive> {
        let mut out = self.ed.pane_pending_component_preview(self.pane);
        if self.focused {
            out.extend(self.ed.duplicate_drag_preview());
        }
        out
    }

    fn add_overlay(&self, scene: &mut Scene, overlay: &ViewOverlay) {
        let layers = &self.ed.doc().layers;
        for &i in &overlay.foreground_ids {
            if i >= self.prims.len() {
                continue;
            }
            for p in self.artwork(i).iter() {
                if self.in_view(p) && layers.visible(p.layer()) {
                    self.add_primitive(scene, Some(i), p);
                }
            }
        }
        for s in &overlay.strokes {
            let color = from_u8(s.color);
            match s.width {
                Some(width) => scene.track(s.a, s.b, width, color),
                None => {
                    let stroke = self.ed.doc().defaults.line_stroke_width();
                    scene.line(xy(s.a), xy(s.b), Paint { color, stroke });
                }
            }
        }
        if !overlay.foreground_ids.is_empty() || !overlay.strokes.is_empty() {
            scene.end_layer();
        }
    }

    fn add_handles(&self, scene: &mut Scene) {
        for (i, p) in self.prims.iter().enumerate() {
            let hidden = self.ed.hide_component_origin() && p.is_component();
            if self.is_selected(i) && !hidden {
                scene.handles.extend(p.control_points().into_iter().map(xy));
            }
        }
    }

    /// `p` belongs to the primitive of the sheet at `index`, if it is on the sheet at all.
    fn add_primitive(&self, scene: &mut Scene, index: Option<usize>, p: &Primitive) {
        let paint = Paint {
            color: self.color(index, p),
            stroke: self.ed.doc().defaults.stroke_width_for(p),
        };
        scene.primitive(p, paint);
    }

    fn color(&self, index: Option<usize>, p: &Primitive) -> Rgba {
        if index.is_some_and(|i| self.is_selected(i)) {
            return opaque(self.theme.canvas.selection);
        }
        let color = from_u8(self.ink(index, p));
        if index.is_some_and(|i| self.is_hovered(i)) {
            hovered(color)
        } else {
            color
        }
    }

    fn ink(&self, index: Option<usize>, p: &Primitive) -> [u8; 4] {
        let of_overlay = self.overlay.and_then(|o| {
            let tint = index.and_then(|i| o.tint_color(i));
            let other_ink = o.other_ink.filter(|_| p.layer().index() > 0);
            tint.or(o.ink.map(|ink| other_ink.unwrap_or(ink)))
        });
        of_overlay.unwrap_or_else(|| self.ed.doc().layers.color(p.layer()))
    }

    fn artwork(&self, index: usize) -> Cow<'_, [Primitive]> {
        match &self.in_edit {
            Some((i, typed)) if *i == index => Cow::Borrowed(std::slice::from_ref(typed)),
            _ => artwork(&self.prims[index], self.ed.libs()),
        }
    }

    fn in_view(&self, p: &Primitive) -> bool {
        self.area
            .as_ref()
            .is_none_or(|area| p.aabb().expand(AABB_CULL_EXPAND).intersects(area))
    }

    fn is_in_edit(&self, index: usize) -> bool {
        self.in_edit.as_ref().is_some_and(|(i, _)| *i == index)
    }

    fn is_selected(&self, index: usize) -> bool {
        self.selected.contains(&index) && !self.is_in_edit(index)
    }

    fn is_hovered(&self, index: usize) -> bool {
        self.ed.pane_hover_index(self.pane) == Some(index) && !self.is_in_edit(index)
    }
}
