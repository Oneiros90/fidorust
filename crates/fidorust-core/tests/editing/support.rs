//! Shorthands to set up a drawing, use the pointer on it and read it back.

use fidorust_core::fcd::{
    builtin_libraries, parse_library, serialize_document, serialize_primitive,
};
use fidorust_core::{Editor, Point, Primitive};

/// Editor with these lines in it. One LU is one pixel, the origin is in the corner and the snap
/// pitch is 5 unless the lines say otherwise.
pub fn open(lines: &str) -> Editor {
    let mut ed = Editor::new(builtin_libraries());
    ed.load_text(&format!("[FIDOCAD]\n{lines}")).unwrap();
    ed.set_pane_view(0, 1.0, (0.0, 0.0));
    ed
}

/// Like [`open`], with a user library called "Mine" that has these lines in it.
pub fn open_with_user_library(lines: &str, library: &str) -> Editor {
    let mut ed = open(lines);
    let mine = parse_library(&format!("[FIDOLIB Mine]\n{library}")).unwrap();
    ed.load_user_libraries(vec![mine]);
    ed
}

pub fn fcd_lines(prims: &[Primitive]) -> Vec<String> {
    let lines = prims.iter().map(serialize_primitive);
    lines.map(|line| line.trim_end().to_string()).collect()
}

/// The primitives of the sheet in view.
pub fn drawn(ed: &Editor) -> Vec<String> {
    fcd_lines(&ed.doc().primitives)
}

/// The primitives of a component.
pub fn definition(ed: &Editor, stem: &str, key: &str) -> Vec<String> {
    let def = ed.libs().library(stem).unwrap().find(key).unwrap();
    fcd_lines(&def.primitives)
}

/// Keys of the components of a library.
pub fn keys<'a>(ed: &'a Editor, stem: &str) -> Vec<&'a str> {
    let lib = ed.libs().library(stem).unwrap();
    lib.components.iter().map(|def| def.key.as_str()).collect()
}

/// The file of the project.
pub fn saved(ed: &Editor) -> String {
    serialize_document(ed.persistent_doc(), Some(ed.libs()))
}

pub fn press(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_down(Point::new(x, y), (x as f32, y as f32), false, false);
}

pub fn move_to(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_move(Point::new(x, y), (x as f32, y as f32));
}

pub fn release(ed: &mut Editor, x: i32, y: i32) {
    ed.pointer_up(Point::new(x, y));
}

pub fn click(ed: &mut Editor, x: i32, y: i32) {
    move_to(ed, x, y);
    press(ed, x, y);
    release(ed, x, y);
}

pub fn drag(ed: &mut Editor, from: (i32, i32), to: (i32, i32)) {
    press(ed, from.0, from.1);
    move_to(ed, to.0, to.1);
    release(ed, to.0, to.1);
}

/// `do_it` is one undo step: undone and redone, it gives back the same files.
pub fn assert_one_undo_step(ed: &mut Editor, do_it: impl FnOnce(&mut Editor)) {
    let before = saved(ed);
    do_it(ed);
    let after = saved(ed);
    assert_ne!(before, after, "nothing done");
    ed.undo();
    assert_eq!(saved(ed), before, "undone");
    ed.redo();
    assert_eq!(saved(ed), after, "redone");
}
