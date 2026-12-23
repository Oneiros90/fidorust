//! Colours and strokes the extension puts over the drawing.

use super::*;
use fidorust_core::{OverlayStroke, OverlayTint, ViewOverlay};
use fidorust_gpu::theme::{from_u8, Rgba};

const BLACK: [u8; 4] = [0, 0, 0, 255];
const GRAY: [u8; 4] = [160, 160, 160, 255];
const RED: [u8; 4] = [255, 0, 0, 255];

fn tint(index: usize) -> Vec<OverlayTint> {
    vec![OverlayTint {
        ids: vec![index],
        color: RED,
    }]
}

fn line_colors(scene: &Scene) -> Vec<Rgba> {
    scene.lines.iter().map(|l| l.color).collect()
}

#[test]
fn tints_win_over_the_ink() {
    let mut ed = open("LI 0 0 20 0 1\nLI 0 10 20 10 1\n");
    ed.set_view_overlay(Some(ViewOverlay {
        ink: Some(BLACK),
        tints: tint(0),
        ..Default::default()
    }));
    assert_eq!(line_colors(&draw(&ed)), [RED, BLACK].map(from_u8));
}

#[test]
fn the_other_ink_is_for_the_layers_after_the_first() {
    let mut ed = open("LI 0 0 20 0 0\nLI 0 10 20 10 1\nLI 0 20 20 20 2\n");
    ed.set_view_overlay(Some(ViewOverlay {
        ink: Some(BLACK),
        other_ink: Some(GRAY),
        tints: tint(1),
        ..Default::default()
    }));
    assert_eq!(line_colors(&draw(&ed)), [BLACK, RED, GRAY].map(from_u8));
}

#[test]
fn the_foreground_is_above_every_layer() {
    let mut ed = open("LI 0 0 20 0 0\nRP 0 0 25 5 1\n");
    ed.set_view_overlay(Some(ViewOverlay {
        tints: tint(0),
        foreground_ids: vec![0],
        ..Default::default()
    }));
    let scene = draw(&ed);
    assert_eq!(line_colors(&scene), [from_u8(RED)]);
    let [.., below, top] = scene.layers[..] else {
        panic!("{:?}", scene.layers);
    };
    assert_eq!((below.lines, top.lines), (0, 1));
}

#[test]
fn strokes_are_tracks_when_they_have_a_width() {
    let stroke = |width| {
        let mut ed = open("");
        ed.set_view_overlay(Some(ViewOverlay {
            strokes: vec![OverlayStroke {
                a: Point::new(0, 0),
                b: Point::new(20, 0),
                color: RED,
                width,
            }],
            ..Default::default()
        }));
        let scene = draw(&ed);
        (scene.lines.len(), scene.fills.is_empty())
    };
    assert_eq!(stroke(None), (1, true));
    assert_eq!(stroke(Some(8)), (0, false));
}

#[test]
fn each_pane_has_its_own() {
    let mut ed = open("LI 0 0 20 0 1\n");
    ed.set_split(true);
    ed.set_view_overlay_for_pane(
        1,
        Some(ViewOverlay {
            ink: Some(RED),
            ..Default::default()
        }),
    );
    let colors = |pane| line_colors(&tessellate_pane(&ed, pane, None));
    assert_eq!(colors(0), [from_u8([0, 0, 192, 255])]);
    assert_eq!(colors(1), [from_u8(RED)]);
}
