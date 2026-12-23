use super::snapshot::assert_snapshot;
use super::svg::component;
use super::*;
use fidorust_core::COMPONENT_ORIGIN;
use fidorust_gpu::{cursor_svg, export_svg, thumb_svg, LayerEnd};

fn digest(scene: &Scene) -> String {
    let ends = |of: fn(&LayerEnd) -> usize| scene.layers.iter().map(of).collect::<Vec<_>>();
    format!(
        "lines={} fills={} circles={} handles={} holes={} marquee={:?}\n\
         fill_end={:?}\nline_end={:?}\ncirc_end={:?}\nhole_end={:?}\n",
        scene.lines.len(),
        scene.fills.len(),
        scene.circles.len(),
        scene.handles.len(),
        scene.pad_holes.len(),
        scene.marquee,
        ends(|l| l.fills),
        ends(|l| l.lines),
        ends(|l| l.circles),
        ends(|l| l.pad_holes),
    )
}

#[test]
fn alimentatore() {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(include_str!(
        "../../../fidorust-core/tests/Alimentatore.fcd"
    ))
    .unwrap();
    ed.set_pane_view(0, 4.0, (40.0, 40.0));
    let scene = tessellate_pane(&ed, 0, Some((800.0, 600.0)));
    assert_snapshot("alimentatore_view.txt", &digest(&scene));
    let doc = ed.doc();
    let svg = export_svg(&doc.primitives, &doc.layers, ed.libs(), 8.0, &doc.defaults);
    assert_snapshot("alimentatore_full_export.svg", &svg);
}

#[test]
fn component_previews() {
    let scene = component("080");
    assert_snapshot("macro_080_thumb.svg", &thumb_svg(&scene, 40.0));
    let cursor = cursor_svg(&scene, COMPONENT_ORIGIN);
    let cursor = format!(
        "ox={} oy={} w={} h={}\n{}\n",
        cursor.ox, cursor.oy, cursor.w, cursor.h, cursor.svg
    );
    assert_snapshot("macro_080_cursor.txt", &cursor);
}

#[test]
fn text() {
    let scene = draw(&open("TY 0 0 10 6 0 0 0 * Vcc\n"));
    assert_snapshot("text_vcc.txt", &digest(&scene));
}
