//! Hit-testing against flattened primitives.

use std::borrow::Cow;

use crate::consts::{HANDLE_RADIUS_PX, HIT_TOLERANCE_PX};
use crate::document::PrimitiveDefaults;
use crate::geom::{Aabb, Point};
use crate::layers::LayerSet;
use crate::library::{artwork, LibrarySet};
use crate::primitive::Primitive;

/// What `p` is made of, hidden layers included. `None` when nothing of it is visible.
fn selectable_artwork<'a>(
    p: &'a Primitive,
    libs: &LibrarySet,
    layers: &LayerSet,
) -> Option<Cow<'a, [Primitive]>> {
    if let Some(layer) = p.assigned_layer() {
        return layers.visible(layer).then(|| artwork(p, libs));
    }
    let parts = artwork(p, libs);
    let is_visible = parts.iter().any(|part| layers.visible(part.layer()));
    is_visible.then_some(parts)
}

/// True when `p` has any expanded geometry on a visible layer.
pub fn primitive_selectable(p: &Primitive, libs: &LibrarySet, layers: &LayerSet) -> bool {
    selectable_artwork(p, libs, layers).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub index: usize,
    /// Control point under the cursor, on a selected primitive.
    pub handle: Option<usize>,
}

/// Who wins under the cursor: the fields count in this order.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    is_handle: bool,
    is_opaque: bool,
    layer: u8,
    paint_order: u8,
    index: usize,
}

/// World-space pick: unrounded LU, view zoom, and per-type stroke defaults.
pub struct HitQuery<'a> {
    pub x: f64,
    pub y: f64,
    pub zoom: f32,
    pub defaults: &'a PrimitiveDefaults,
}

/// Pick the top-most primitive under `(x, y)` (world LU, unrounded).
///
/// Priority: selected handles (drawn on top), then **opaque ink** at the point
/// (fill / stroke / copper, not holes or click-slop), then highest layer, then
/// GPU paint batch (fills, then strokes, then circles — so an oval pad sits on
/// a track), then later document order. Transparent hits still win when nothing
/// opaque is under the cursor.
pub fn hit_test(
    prims: &[Primitive],
    libs: &LibrarySet,
    layers: &LayerSet,
    selected: &[usize],
    HitQuery {
        x,
        y,
        zoom,
        defaults,
    }: HitQuery<'_>,
) -> Option<Hit> {
    let zoom = f64::from(zoom.max(0.1));
    let tol2 = (HIT_TOLERANCE_PX / zoom).powi(2);
    let handle_r2 = (f64::from(HANDLE_RADIUS_PX) / zoom).powi(2);
    let on_handle = |p: Point| p.dist_sq_xy(x, y) <= handle_r2;

    let mut best: Option<(Rank, Hit)> = None;
    let mut consider = |rank: Rank, handle: Option<usize>| {
        if best.as_ref().is_none_or(|(top, _)| rank >= *top) {
            let index = rank.index;
            best = Some((rank, Hit { index, handle }));
        }
    };

    for (index, p) in prims.iter().enumerate() {
        let Some(parts) = selectable_artwork(p, libs, layers) else {
            continue;
        };
        let is_selected = selected.contains(&index);
        for part in parts.iter().filter(|part| layers.visible(part.layer())) {
            let near = is_selected
                .then(|| part.control_points().into_iter().position(on_handle))
                .flatten();
            if near.is_none() && !part.body_hit_xy(x, y, tol2) {
                continue;
            }
            // The points inside a component are no handles of it.
            let handle = near.filter(|_| !p.is_component());
            let has_ink = || {
                let stroke = f64::from(defaults.stroke_width_for(part));
                layers.color(part.layer())[3] == 255 && part.opaque_at_xy(x, y, stroke)
            };
            let rank = Rank {
                is_handle: handle.is_some(),
                is_opaque: handle.is_some() || has_ink(),
                layer: part.layer().0,
                paint_order: part.paint_order(),
                index,
            };
            consider(rank, handle);
        }
        if let Primitive::Component(c) = p {
            if on_handle(c.pos) {
                let rank = Rank {
                    is_handle: is_selected,
                    is_opaque: true,
                    layer: c.layer.0,
                    paint_order: 0,
                    index,
                };
                consider(rank, is_selected.then_some(0));
            }
        }
    }
    best.map(|(_, hit)| hit)
}

/// Primitives whose visible part is all inside the box from `a` to `b`.
pub fn marquee_select(
    prims: &[Primitive],
    libs: &LibrarySet,
    layers: &LayerSet,
    a: Point,
    b: Point,
) -> Vec<usize> {
    let marquee = Aabb::from_points([a, b]);
    let is_inside = |p: &Primitive| {
        let mut bb = Aabb::empty();
        for part in selectable_artwork(p, libs, layers)
            .iter()
            .flat_map(|v| v.iter())
        {
            if layers.visible(part.layer()) {
                bb.include_aabb(&part.selection_aabb());
            }
        }
        !bb.is_empty() && marquee.contains(&bb)
    };
    (0..prims.len()).filter(|&i| is_inside(&prims[i])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcd::{parse_document, parse_library};

    struct Scene {
        prims: Vec<Primitive>,
        libs: LibrarySet,
        layers: LayerSet,
    }

    impl Scene {
        fn new(body: &str) -> Self {
            let mut doc = parse_document(&format!("[FIDOCAD]\n{body}")).unwrap();
            Self {
                prims: std::mem::take(&mut doc.primitives),
                libs: LibrarySet::default(),
                layers: LayerSet::default(),
            }
        }

        fn with_component(mut self, body: &str) -> Self {
            let lib = parse_library(&format!("[FIDOLIB project]\n[C01 Test]\n{body}"));
            self.libs.set_project(lib.unwrap());
            self
        }

        fn hide(mut self, layer: usize) -> Self {
            self.layers.get_mut(layer).unwrap().show = false;
            self
        }

        fn translucent(mut self, layer: usize) -> Self {
            self.layers.get_mut(layer).unwrap().color[3] = 80;
            self
        }

        fn hit(&self, x: f64, y: f64, zoom: f32, selected: &[usize]) -> Option<Hit> {
            let defaults = &PrimitiveDefaults::default();
            let query = HitQuery {
                x,
                y,
                zoom,
                defaults,
            };
            hit_test(&self.prims, &self.libs, &self.layers, selected, query)
        }

        /// Primitive under `(x, y)` with nothing selected.
        fn pick(&self, x: i32, y: i32) -> Option<usize> {
            let hit = self.hit(x.into(), y.into(), 4.0, &[]);
            hit.map(|h| h.index)
        }

        fn marquee(&self, a: (i32, i32), b: (i32, i32)) -> Vec<usize> {
            let (a, b) = (Point::new(a.0, a.1), Point::new(b.0, b.1));
            marquee_select(&self.prims, &self.libs, &self.layers, a, b)
        }
    }

    #[test]
    fn handle_hit_is_screen_space() {
        let line = Scene::new("LI 0 0 100 0 0");
        let handle = |y, zoom| line.hit(0.0, y, zoom, &[0]).map(|h| h.handle);
        // 8 LU from the handle: 4 px at zoom 0.5 (inside 6 px), 32 px at zoom 4.
        assert_eq!(handle(8.0, 0.5), Some(Some(0)));
        assert_eq!(handle(8.0, 4.0), None);
        assert_eq!(handle(0.0, 40.0), Some(Some(0)));
        let not_selected = line.hit(0.0, 0.0, 4.0, &[]);
        assert_eq!(not_selected.map(|h| h.handle), Some(None));
    }

    #[test]
    fn miss_when_not_on_geometry() {
        assert_eq!(Scene::new("LI 0 0 100 0 0").pick(50, 20), None);
    }

    #[test]
    fn higher_layer_wins_over_later_primitive() {
        let scene = Scene::new("RP 0 0 20 20 1\nRP 0 0 20 20 0");
        assert_eq!(scene.pick(10, 10), Some(0));
        let scene = Scene::new("RP 0 0 20 20 0\nRP 0 0 20 20 0");
        assert_eq!(scene.pick(10, 10), Some(1), "later wins on the same layer");
    }

    #[test]
    fn opaque_ink_wins_over_click_slop() {
        let scene = Scene::new("RP 0 0 20 20 0\nRV 0 0 20 20 1");
        assert_eq!(scene.pick(10, 1), Some(0), "near the stroke");
        assert_eq!(scene.pick(10, 0), Some(1), "on the stroke");
    }

    #[test]
    fn pad_hole_clicks_through_to_track() {
        let scene = Scene::new("PL 0 10 20 10 4 0\nPA 10 10 18 18 8 0 1");
        assert_eq!(scene.pick(10, 10), Some(0));
        assert_eq!(scene.pick(10, 16), Some(1));
    }

    #[test]
    fn oval_pad_beats_later_track_on_same_layer() {
        // Same stacking as GPU: tracks are lines, oval pads are circles drawn after.
        let scene = Scene::new("PA 10 10 12 12 4 0 0\nPL 0 10 20 10 8 0");
        assert_eq!(scene.pick(10, 13), Some(0), "on both");
        assert_eq!(scene.pick(10, 10), Some(1), "through the hole");
    }

    #[test]
    fn translucent_layer_defers_to_opaque_below() {
        let scene = Scene::new("RP 0 0 20 20 0\nRP 0 0 20 20 1").translucent(1);
        assert_eq!(scene.pick(10, 10), Some(0));
        let scene = scene.translucent(0);
        assert_eq!(scene.pick(10, 10), Some(1), "highest of the translucent");
    }

    #[test]
    fn text_without_ink_clicks_through_to_fill() {
        // Core has no fonts: a character cell is hollow.
        let scene = Scene::new("RP 10 20 16 24 0\nTY 10 20 4 3 0 0 1 * AB");
        assert_eq!(scene.pick(11, 21), Some(0));
        let scene = Scene::new("TY 10 20 4 3 0 0 0 * AB");
        assert_eq!(scene.pick(11, 21), Some(0), "nothing underneath");
    }

    #[test]
    fn hidden_layers_are_not_selected() {
        let scene = Scene::new("RP 0 0 10 10 0\nRP 20 0 30 10 1").hide(0);
        assert_eq!(scene.pick(5, 5), None);
        assert_eq!(scene.pick(25, 5), Some(1));
        assert_eq!(scene.marquee((-1, -1), (40, 20)), [1]);
    }

    #[test]
    fn marquee_goes_either_way_and_encloses() {
        let scene = Scene::new("LI 0 0 10 10 0\nLI 0 0 50 0 0");
        assert_eq!(scene.marquee((10, 10), (0, 0)), [0]);
    }

    /// A component with a part around (5, 5) on layer 0, and one around (35, 5) on layer 1.
    fn two_layer_component() -> Scene {
        Scene::new("MC 0 0 0 0 project.C01")
            .with_component("RP 100 100 110 110 0\nRP 130 100 140 110 1")
    }

    #[test]
    fn hidden_part_of_a_component_is_not_hit() {
        let scene = two_layer_component().hide(0);
        assert_eq!(scene.pick(5, 5), None);
        assert_eq!(scene.pick(35, 5), Some(0));
        let scene = scene.hide(1);
        assert_eq!(scene.pick(35, 5), None);
        assert_eq!(scene.pick(0, 0), None, "not even by its origin");
    }

    #[test]
    fn marquee_encloses_the_visible_part_of_a_component() {
        let scene = two_layer_component().hide(0);
        assert!(scene.marquee((-1, -1), (12, 12)).is_empty());
        assert_eq!(scene.marquee((29, -1), (41, 12)), [0]);
    }

    #[test]
    fn origin_is_the_handle_of_a_component() {
        let scene = two_layer_component();
        let handle = |x, y| scene.hit(x, y, 4.0, &[0]).unwrap().handle;
        assert_eq!(handle(0.0, 0.0), Some(0));
        assert_eq!(handle(30.0, 0.0), None, "corner of a part");
    }
}
