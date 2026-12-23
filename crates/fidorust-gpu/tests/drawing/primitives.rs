//! Each kind of primitive.

use super::*;
use fidorust_gpu::theme::from_u8;
use fidorust_gpu::{LineInstance, PadHole};

#[test]
fn line() {
    let scene = draw(&open("LI 1 2 3 4 1\n"));
    let blue = from_u8([0, 0, 192, 255]);
    let line = LineInstance {
        a: [1.0, 2.0],
        b: [3.0, 4.0],
        width: 0.25,
        color: blue,
    };
    assert_eq!(scene.lines, [line]);
}

#[test]
fn rectangles_and_polygons_are_either_lines_or_triangles() {
    for (outline, filled, sides, corners) in [
        ("RV 0 0 20 10", "RP 0 0 20 10", 4, 6),
        ("PV 0 0 20 0 10 10", "PP 0 0 20 0 10 10", 3, 3),
    ] {
        let outline = draw(&open(outline));
        assert_eq!((outline.lines.len(), outline.fills.len()), (sides, 0));
        let filled = draw(&open(filled));
        assert_eq!((filled.lines.len(), filled.fills.len()), (0, corners));
    }
}

#[test]
fn ellipses_are_either_stroked_or_filled() {
    let scene = draw(&open("EV 0 0 40 20\nEP 0 0 40 20\n"));
    let [outline, filled] = scene.circles[..] else {
        panic!("{:?}", scene.circles);
    };
    assert_eq!(outline.center, [20.0, 10.0]);
    assert_eq!(outline.radii, [20.0, 10.0]);
    assert_eq!((outline.stroke, outline.inner), (0.25, 0.0));
    assert_eq!((filled.stroke, filled.inner), (0.0, 0.0));
}

#[test]
fn a_bezier_goes_from_end_to_end_without_gaps() {
    let scene = draw(&open("BE 0 0 10 20 20 20 30 0\n"));
    assert_eq!(scene.lines.first().unwrap().a, [0.0, 0.0]);
    assert_eq!(scene.lines.last().unwrap().b, [30.0, 0.0]);
    assert!(scene.lines.windows(2).all(|w| w[0].b == w[1].a));
}

#[test]
fn a_pin_is_a_dot_half_as_big_as_a_junction() {
    let scene = draw(&open("SA 0 0\nPN 10 0\n"));
    let radii: Vec<_> = scene.circles.iter().map(|c| c.radii).collect();
    assert_eq!(radii, [[1.0, 1.0], [0.5, 0.5]]);
}

#[test]
fn a_track_is_a_capsule() {
    let scene = draw(&open("PL 80 140 140 140 16\n"));
    assert!(
        scene.lines.is_empty(),
        "the line shader has a minimum width"
    );
    let xs = scene.fills.iter().map(|v| v.pos[0]);
    assert_eq!(xs.clone().fold(f32::MAX, f32::min), 72.0);
    assert_eq!(xs.fold(f32::MIN, f32::max), 148.0);
}

#[test]
fn a_track_without_length_is_a_dot() {
    let scene = draw(&open("PL 80 140 80 140 16\n"));
    assert!(scene.fills.is_empty());
    assert_eq!(scene.circles[0].radii, [8.0, 8.0]);
}

#[test]
fn an_oval_pad_is_a_disc_with_a_round_hole() {
    let scene = draw(&open("PA 260 125 40 30 25 0\n"));
    assert!(scene.fills.is_empty());
    assert_eq!(scene.circles.len(), 1);
    assert_eq!(scene.circles[0].radii, [20.0, 15.0]);
    assert_eq!(scene.circles[0].inner, 12.5 / 20.0);
    let hole = PadHole {
        center: [260.0, 125.0],
        r: 12.5,
    };
    assert_eq!(scene.pad_holes, [hole]);
}

#[test]
fn pads_with_corners_are_filled_paths() {
    for style in [1, 2] {
        let scene = draw(&open(&format!("PA 380 65 18 18 4 {style}\n")));
        assert!(scene.circles.is_empty() && scene.fills.len() >= 6);
        assert_eq!(scene.pad_holes.len(), 1);
    }
}

#[test]
fn colours_have_the_alpha_of_the_layer() {
    let scene = draw(&open("LD 0 80 200 1 128 Copper\nLI 0 0 10 10\n"));
    assert_eq!(scene.lines[0].color, from_u8([0, 80, 200, 128]));
}

#[test]
fn layers_are_drawn_in_order_and_hidden_ones_are_not() {
    let layers = "LD 0 0 0 1 A\nLD 0 0 9 0 B\nLD 0 9 0 1 C\n";
    let scene = draw(&open(&format!(
        "{layers}LI 0 0 1 1 2\nLI 0 0 2 2 1\nLI 0 0 3 3 0\n"
    )));
    let ends: Vec<_> = scene.lines.iter().map(|l| l.b[0]).collect();
    assert_eq!(ends, [3.0, 1.0]);
    let line_ends: Vec<_> = scene.layers.iter().map(|l| l.lines).collect();
    assert_eq!(line_ends, [1, 1, 2]);
}

#[test]
fn components_no_library_has_are_invisible() {
    assert!(is_blank(&draw(&open("MC 50 50 0 0 Missing.CS11\n"))));
}

#[test]
fn what_is_out_of_view_is_left_out() {
    let ed = open("LI 0 0 10 0\nLI 5000 0 5010 0\n");
    assert_eq!(draw(&ed).lines.len(), 2);
    let visible = tessellate_pane(&ed, 0, Some((800.0, 600.0)));
    assert_eq!(visible.lines.len(), 1);
}
