//! Zoom and scroll.

use fidorust_core::consts::{ZOOM_MAX_WHEEL, ZOOM_MIN};
use fidorust_core::{Editor, Point};

use crate::support::{move_to, open};

#[test]
fn zooming_keeps_the_point_under_the_pointer() {
    let mut ed = open("");
    ed.set_pane_view(0, 4.0, (40.0, 40.0));
    let at = (300.0, 170.0);
    let before = ed.screen_to_world(at.0, at.1);
    ed.zoom_at(at, 1.07);
    let after = ed.screen_to_world(at.0, at.1);
    assert!((ed.zoom() - 4.28).abs() < 1e-4);
    assert!((before.x - after.x).abs() < 1e-3 && (before.y - after.y).abs() < 1e-3);
}

#[test]
fn the_zoom_has_limits() {
    let mut ed = open("");
    let at = (300.0, 170.0);
    ed.zoom_at(at, 1000.0);
    let view = |ed: &Editor| (ed.zoom(), ed.pan());
    let closest = view(&ed);
    for factor in [1.5, 0.0, -1.0, f32::NAN] {
        ed.zoom_at(at, factor);
        assert_eq!(view(&ed), closest, "{factor}");
    }
    for (delta, limit) in [(1.0, ZOOM_MIN), (-1.0, ZOOM_MAX_WHEEL)] {
        (0..100).for_each(|_| ed.wheel_zoom(at, delta));
        assert_eq!(ed.zoom(), limit);
    }
}

#[test]
fn fitting_shows_the_whole_sheet() {
    let mut ed = open("LI 0 0 600 400");
    ed.fit_view(400.0, 300.0);
    let (left, top) = ed.world_to_screen(0.0, 0.0);
    let (right, bottom) = ed.world_to_screen(600.0, 400.0);
    assert!(left >= 0.0 && top >= 0.0 && right <= 400.0 && bottom <= 300.0);

    let mut ed = open("");
    ed.fit_view(400.0, 300.0);
    assert_eq!((ed.zoom(), ed.pan()), (4.0, (40.0, 40.0)));
}

#[test]
fn a_marquee_stays_anchored_to_the_sheet_while_scrolling() {
    let mut ed = open("LI 10 10 20 10\nLI 100 10 110 10");
    ed.set_pane_view(0, 4.0, (0.0, 0.0));
    ed.begin_marquee((20.0, 20.0), false);
    // 80 LU to the right: the second line comes under a pointer that never moved far.
    ed.pan_by((-320.0, 0.0));
    let screen = (140.0, 80.0);
    ed.pointer_move(ed.screen_to_world(screen.0, screen.1), screen);
    assert_eq!(ed.selected(), [0, 1]);
}

#[test]
fn scrolling_during_a_pan_drag_adds_to_it() {
    let mut ed = open("");
    ed.pointer_down(Point::new(0, 0), (100.0, 100.0), false, true);
    ed.pan_by((25.0, -10.0));
    move_to(&mut ed, 110, 100);
    assert_eq!(ed.pan(), (35.0, -10.0));
}
