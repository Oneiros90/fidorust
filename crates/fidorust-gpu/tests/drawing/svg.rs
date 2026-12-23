//! SVG export, previews and cursors.

use super::*;
use fidorust_core::library::expand_component;
use fidorust_core::{LayerSet, Transform, COMPONENT_ORIGIN};
use fidorust_gpu::{cursor_svg, tessellate_primitives, thumb_svg};

const THUMB_SIZE: f32 = 40.0;

fn export(lines: &str) -> String {
    let ed = open(lines);
    let doc = ed.doc();
    fidorust_gpu::export_svg(&doc.primitives, &doc.layers, ed.libs(), 4.0, &doc.defaults)
}

pub fn component(name: &str) -> Scene {
    let libs = builtin_libraries();
    let (_, def) = libs.lookup(name).unwrap();
    let artwork = expand_component(def, Transform::at(COMPONENT_ORIGIN), &libs);
    tessellate_primitives(&artwork, &LayerSet::default())
}

#[test]
fn the_page_is_as_big_as_the_drawing() {
    let svg = export("LI 10 20 40 60\n");
    assert!(
        svg.contains(r#"width="38.00" height="48.00" viewBox="6.00 16.00 38.00 48.00""#),
        "{svg}"
    );
    assert!(export("").contains(r#"viewBox="0 0 1 1""#));
}

#[test]
fn shapes_are_exported_as_such() {
    let svg = export(
        "EV 0 0 40 20\nBE 0 0 10 20 20 20 30 0\nPL 60 40 100 40 10\n\
         PA 80 40 20 20 0 0\nPA 80 40 20 20 0 2\nRV 0 0 5 5\nSA 1 1\n",
    );
    for (shape, count) in [
        ("<ellipse", 2),
        ("<path", 1),
        ("<line", 1),
        ("<rect", 2),
        ("<circle", 1),
        ("<polygon", 0),
    ] {
        assert_eq!(svg.matches(shape).count(), count, "{shape} in {svg}");
    }
    assert!(svg.contains(r#"stroke-width="10""#), "{svg}");
    assert!(svg.contains(r#" rx=""#), "{svg}");
}

#[test]
fn holes_are_cut_with_a_mask() {
    let svg = export("PA 80 40 20 20 8 0\n");
    assert!(svg.contains(r#"mask="url(#export-h0)""#), "{svg}");
    assert!(svg.contains(r#"class="pad-hole""#), "{svg}");
    assert!(!export("PA 80 40 20 20 0 0\n").contains("mask"));
}

#[test]
fn texts_stay_texts() {
    let svg = export("TY 0 40 10 6 0 0 0 * a<b & \"c\"\n");
    assert!(
        svg.contains(r#"font-family="&quot;Courier Prime&quot;,monospace""#),
        "{svg}"
    );
    assert!(svg.contains(">a&lt;b &amp; &quot;c&quot;</text>"), "{svg}");
}

#[test]
fn styled_texts() {
    let styled = |angle, style| export(&format!("TY 0 0 10 6 {angle} {style} 0 * abc\n"));
    assert!(styled(0, 1).contains(r#"font-weight="bold""#));
    assert!(styled(0, 2).contains(r#"font-style="italic""#));
    assert!(styled(30, 0).contains(r#"rotate(-30)""#));
    assert!(styled(30, 4).contains("rotate(30) scale(-1,1)"));
    assert_eq!(styled(0, 0).matches("<line").count(), 0);
    assert_eq!(styled(0, 8).matches("<line").count(), 1, "underlined");
}

#[test]
fn thumbnails_of_pads_stay_small() {
    let pads: String = (0..256)
        .map(|i| {
            format!(
                "PA {} {} 12 12 6 0\n",
                10 + (i % 16) * 20,
                10 + (i / 16) * 20
            )
        })
        .collect();
    let svg = thumb_svg(&draw(&open(&pads)), THUMB_SIZE);
    assert_eq!(svg.matches("<polygon").count(), 0);
    assert_eq!(svg.matches(r#"fill-rule="evenodd""#).count(), 256);
    assert!(svg.len() < 80_000, "{} bytes", svg.len());
}

#[test]
fn a_cursor_knows_where_the_pointer_goes() {
    let cursor = cursor_svg(&component("080"), COMPONENT_ORIGIN);
    assert!((0.0..=cursor.w).contains(&cursor.ox));
    assert!((0.0..=cursor.h).contains(&cursor.oy));
}

#[test]
fn nothing_to_show() {
    let empty = Scene::default();
    assert!(!thumb_svg(&empty, THUMB_SIZE).contains("<line"));
    assert_eq!(cursor_svg(&empty, COMPONENT_ORIGIN).svg, "");
}
