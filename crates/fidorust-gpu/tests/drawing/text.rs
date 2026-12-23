//! Texts are drawn with the outlines of their characters, and picked by them.

use super::*;
use fidorust_core::hit::marquee_select;
use fidorust_core::primitive::{STYLE_ITALIC, STYLE_MIRRORED};
use fidorust_core::{LayerId, LayerSet, Primitive, Text, DEFAULT_FONT};
use fidorust_gpu::font::install_hit_hooks;
use fidorust_gpu::tessellate_primitives;

/// Far from the axes, so that the sign of the coordinates does not matter.
const ORIGIN: f64 = 100.0;

fn text(text: &str, angle: i32, style: u32) -> Primitive {
    Primitive::Text(Text {
        pos: Point::new(ORIGIN as i32, ORIGIN as i32),
        sy: 20,
        sx: 15,
        angle,
        style,
        layer: LayerId(0),
        font: DEFAULT_FONT.into(),
        text: text.into(),
        simple: false,
        label_id: None,
    })
}

/// An offset turned counterclockwise by `angle`.
fn turned((x, y): (f64, f64), angle: i32) -> (f64, f64) {
    let (sin, cos) = f64::from(angle).to_radians().sin_cos();
    (x * cos + y * sin, y * cos - x * sin)
}

/// Bounds of the characters along and across the direction of the text, from its origin. A text
/// turns by `angle`, and then is mirrored when `flip` is -1.
fn drawn_box(p: &Primitive, angle: i32, flip: f64) -> [f64; 4] {
    let scene = tessellate_primitives(std::slice::from_ref(p), &LayerSet::default());
    assert!(!scene.fills.is_empty());
    let everything = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    scene.fills.iter().fold(everything, |b, v| {
        let [dx, dy] = v.pos.map(|c| f64::from(c) - ORIGIN);
        let (x, y) = turned((dx * flip, dy), -angle);
        [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
    })
}

#[test]
fn characters_are_triangles() {
    let scene = draw(&open("TY 0 0 10 6 0 0 0 * Vcc\n"));
    assert!(scene.lines.is_empty());
    assert!(scene.fills.len() >= 27 && scene.fills.len().is_multiple_of(3));
}

#[test]
fn unknown_fonts_look_like_the_default_one() {
    let fills = |font| draw(&open(&format!("TY 0 0 10 6 0 0 0 {font} Vcc\n"))).fills;
    assert_eq!(fills("Unknown"), fills("*"));
}

#[test]
fn a_click_goes_through_the_hole_of_an_o() {
    install_hit_hooks();
    let mut ed = open("RP 0 0 20 20 0\nTY 0 0 20 20 0 0 1 * O\n");
    let picked = |ed: &mut Editor, x: i32, y: i32| {
        ed.set_selected(Vec::new());
        press(ed, x, y);
        ed.cancel_draft();
        ed.selected().to_vec()
    };
    assert_eq!(picked(&mut ed, 10, 9), [0], "the hole");
    let ink = (0..20).find(|&x| picked(&mut ed, x, 9) == [1]);
    assert!(ink.is_some_and(|x| x < 8), "{ink:?}");
}

#[test]
fn the_hit_area_hugs_the_characters() {
    install_hit_hooks();
    // 6 px of click tolerance at zoom 4: must not widen a normal label.
    let tol2 = 1.5 * 1.5;
    for label in ["R1", "Agp", " x ", "a b"] {
        for style in [
            0,
            STYLE_ITALIC,
            STYLE_MIRRORED,
            STYLE_ITALIC | STYLE_MIRRORED,
        ] {
            for angle in [0, 45, 90, 180, 270] {
                let p = text(label, angle, style);
                let flip = if style & STYLE_MIRRORED != 0 {
                    -1.0
                } else {
                    1.0
                };
                let [x0, y0, x1, y1] = drawn_box(&p, angle, flip);
                assert!(x0 > -4.0 && y0 > -4.0, "from the origin on");
                let hit = |along: f64, down: f64| {
                    let (dx, dy) = turned((along, down), angle);
                    p.body_hit_xy(ORIGIN + dx * flip, ORIGIN + dy, tol2)
                };
                let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                let e = 0.05;
                // Slanted glyphs are boxed by their sheared cell corners.
                let ex = if style & STYLE_ITALIC != 0 { 3.3 } else { e };
                let case = format!("{label:?} style {style} angle {angle}");
                for (x, y) in [(x0 + e, cy), (x1 - e, cy), (cx, y0 + e), (cx, y1 - e)] {
                    assert!(hit(x, y), "{case}: ({x}, {y}) is on the label");
                }
                for (x, y) in [(x0 - ex, cy), (x1 + ex, cy), (cx, y0 - e), (cx, y1 + e)] {
                    assert!(!hit(x, y), "{case}: ({x}, {y}) is off the label");
                }
            }
        }
    }
}

#[test]
fn thin_text_stays_clickable() {
    install_hit_hooks();
    let p = text("-", 0, 0);
    let [x0, y0, x1, y1] = drawn_box(&p, 0, 1.0);
    let (cx, cy) = (ORIGIN + (x0 + x1) * 0.5, ORIGIN + (y0 + y1) * 0.5);
    let side = (y1 - y0) * 2.0;
    assert!(p.body_hit_xy(cx, cy + side * 0.49, side * side));
    assert!(!p.body_hit_xy(cx, cy + side * 0.51, side * side));
}

#[test]
fn a_marquee_selects_by_the_characters() {
    install_hit_hooks();
    let p = text("RRRRRR", 0, STYLE_ITALIC);
    let [x0, y0, x1, y1] = drawn_box(&p, 0, 1.0).map(|v| v + ORIGIN);
    let select = |a: Point, b: Point| {
        let prims = std::slice::from_ref(&p);
        marquee_select(prims, &builtin_libraries(), &LayerSet::default(), a, b)
    };
    let min = Point::new(x0.floor() as i32 - 3, y0.floor() as i32);
    let max = Point::new(x1.ceil() as i32 + 3, y1.ceil() as i32);
    assert_eq!(select(min, max), [0]);
    let short = Point::new(x1 as i32 - 2, max.y);
    assert!(select(min, short).is_empty());
}
