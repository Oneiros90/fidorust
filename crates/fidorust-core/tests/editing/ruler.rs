//! The ruler: measures that are neither drawn nor saved.

use fidorust_core::{Editor, Point, Tool};

use crate::support::{click, drag, drawn, open, press, release, saved};

fn with_ruler() -> Editor {
    let mut ed = open("");
    ed.set_tool(Tool::Ruler);
    ed
}

fn measures(ed: &Editor) -> Vec<[i32; 4]> {
    let segments = ed.ruler_segments().iter();
    segments.map(|(a, b)| [a.x, a.y, b.x, b.y]).collect()
}

#[test]
fn measures_are_taken_by_a_drag_or_by_two_clicks() {
    let mut ed = with_ruler();
    let before = saved(&ed);
    drag(&mut ed, (10, 10), (30, 10));
    assert_eq!(measures(&ed), [[10, 10, 30, 10]]);
    click(&mut ed, 0, 0);
    assert_eq!(ed.draft_tool(), Some(Tool::Ruler));
    click(&mut ed, 40, 0);
    assert_eq!(measures(&ed), [[10, 10, 30, 10], [0, 0, 40, 0]]);
    assert_eq!(ed.draft_tool(), None);

    assert!(drawn(&ed).is_empty());
    assert_eq!(saved(&ed), before);
    assert!(!ed.can_undo());
}

#[test]
fn a_measure_needs_two_points() {
    let mut ed = with_ruler();
    press(&mut ed, 10, 10);
    release(&mut ed, 10, 10);
    assert!(measures(&ed).is_empty());
    assert_eq!(ed.draft_tool(), Some(Tool::Ruler));
}

#[test]
fn right_click_clears_the_measures() {
    let mut ed = with_ruler();
    drag(&mut ed, (0, 0), (20, 0));
    click(&mut ed, 0, 5);
    assert!(ed.right_click(Point::new(5, 5)));
    assert!(measures(&ed).is_empty());
    assert_eq!(ed.draft_tool(), None);
}

#[test]
fn measures_stay_until_another_drawing_is_opened() {
    let mut ed = with_ruler();
    drag(&mut ed, (0, 0), (20, 0));
    ed.set_tool(Tool::Select);
    assert_eq!(measures(&ed).len(), 1);
    ed.load_text("[FIDOCAD]\n").unwrap();
    assert!(measures(&ed).is_empty());
}
