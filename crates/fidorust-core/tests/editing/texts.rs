//! Double clicks, and texts edited in place.

use fidorust_core::{DblClickAction, Editor, Point, TextEditSession, Tool};

use crate::support::{click, drawn, open};

/// Six LU wide and four high.
const TEXT: &str = "TY 10 20 4 3 0 0 0 * AB";

fn double_click(ed: &mut Editor, x: i32, y: i32) -> DblClickAction {
    ed.handle_dblclick(Point::new(x, y))
}

fn edit_text_at(ed: &mut Editor, x: i32, y: i32) -> Option<TextEditSession> {
    match double_click(ed, x, y) {
        DblClickAction::TextEdit(session) => Some(session),
        _ => None,
    }
}

#[test]
fn a_double_click_on_a_text_edits_it() {
    let mut ed = open(TEXT);
    let session = edit_text_at(&mut ed, 11, 21).unwrap();
    assert_eq!((session.index, session.text.as_str()), (0, "AB"));
    assert_eq!(ed.editing_text(), Some(0));
    assert!(ed.set_typed_text("ABC".into()));
    let (_, typed) = ed.text_in_edit().unwrap();
    assert_eq!(typed.text, "ABC");
    assert_eq!(drawn(&ed), [TEXT], "not yet");

    ed.commit_text_edit("OUT".into());
    assert_eq!(ed.editing_text(), None);
    assert_eq!(drawn(&ed), ["TY 10 20 4 3 0 0 0 * OUT"]);
    ed.undo();
    assert_eq!(drawn(&ed), [TEXT]);
}

#[test]
fn an_edit_can_be_given_up() {
    let mut ed = open(TEXT);
    edit_text_at(&mut ed, 11, 21).unwrap();
    ed.set_typed_text("ABC".into());
    ed.cancel_text_edit();
    assert_eq!(ed.editing_text(), None);
    assert_eq!(drawn(&ed), [TEXT]);

    edit_text_at(&mut ed, 11, 21).unwrap();
    ed.commit_text_edit("AB".into());
    assert!(!ed.can_undo(), "same text");
}

#[test]
fn the_characters_of_a_text_are_what_is_clicked() {
    for (x, y) in [(13, 14), (22, 22), (8, 21)] {
        let mut ed = open(TEXT);
        assert_eq!(edit_text_at(&mut ed, x, y), None, "{x} {y}");
    }
}

#[test]
fn a_double_click_on_anything_else_opens_its_properties() {
    let mut ed = open("LI 0 0 40 0\nLI 0 50 40 50");
    let opens = DblClickAction::OpenProperties;
    assert_eq!(double_click(&mut ed, 20, 0), opens);
    assert_eq!(ed.selected(), [0]);
    ed.select_all();
    assert_eq!(double_click(&mut ed, 20, 0), opens);
    assert_eq!(ed.selected(), [0, 1], "of the whole selection");
    assert_eq!(double_click(&mut ed, 90, 90), DblClickAction::None);
}

#[test]
fn a_double_click_ends_a_poly() {
    let mut ed = open("");
    ed.set_tool(Tool::Poly);
    for (x, y) in [(0, 0), (40, 0), (40, 30)] {
        click(&mut ed, x, y);
    }
    assert_eq!(double_click(&mut ed, 40, 30), DblClickAction::None);
    assert_eq!(ed.draft_tool(), None);
    assert_eq!(ed.doc().primitives.len(), 1);
    assert_eq!(ed.doc().primitives[0].kind_id(), "poly");
}
