//! Dashed lines from the objects to their labels.

use super::*;
use fidorust_gpu::FillVertex;

const LABELLED_PIN: &str = "PN 0 0\nLB 1\nTY 100 -2 4 3 0 0 0 * TP1\nLB 1\n";

/// A dash of a horizontal line.
#[derive(Debug, PartialEq)]
struct Dash {
    from: f32,
    to: f32,
    stroke: f32,
}

fn dashes(scene: &Scene) -> Vec<Dash> {
    let is_red = |v: &&FillVertex| v.color[0] > 0.8 && v.color[1] < 0.2;
    let red: Vec<_> = scene.fills.iter().filter(is_red).map(|v| v.pos).collect();
    let quads = red.chunks(6).map(|q| Dash {
        from: q[0][0],
        to: q[1][0],
        stroke: (q[0][1] - q[2][1]).abs(),
    });
    quads.collect()
}

fn open_selected() -> Editor {
    let mut ed = open(LABELLED_PIN);
    ed.set_selected(vec![1]);
    ed
}

#[test]
fn they_look_the_same_at_every_zoom() {
    let mut ed = open_selected();
    for zoom in [0.4, 2.0, 12.0, 40.0] {
        ed.set_pane_view(0, zoom, (0.0, 0.0));
        let dashes = dashes(&draw(&ed));
        let px = |lu: f32| (lu * zoom * 100.0).round() / 100.0;
        assert_eq!(px(dashes[0].to), 9.0, "dash at {zoom}");
        assert_eq!(px(dashes[1].from - dashes[0].to), 5.0, "gap at {zoom}");
        assert_eq!(px(dashes[0].stroke), 2.5, "stroke at {zoom}");
    }
}

#[test]
fn they_are_above_everything_and_only_as_long_as_the_label_is_selected() {
    assert!(dashes(&draw(&open(LABELLED_PIN))).is_empty());
    let scene = draw(&open_selected());
    let dashes = dashes(&scene);
    assert_eq!(dashes[0].from, 0.0);
    let end = dashes.last().unwrap().to;
    assert!(end > 86.0 && end <= 101.0, "{end}");
    let [.., below, top] = scene.layers[..] else {
        panic!("{:?}", scene.layers);
    };
    assert_eq!(top.fills - below.fills, dashes.len() * 6);
}

#[test]
fn only_the_dashes_in_view_are_drawn() {
    let mut ed = open_selected();
    ed.set_pane_view(0, 2.0, (0.0, 0.0));
    let all = dashes(&draw(&ed));
    // 10 LU wide window, plus the culling margin.
    let some = dashes(&tessellate_pane(&ed, 0, Some((20.0, 20.0))));
    assert!(some.len() < all.len() && !some.is_empty());
    assert_eq!(some, all[..some.len()]);
}
