//! Pointer events. Coordinates are canvas pixels.

use fidorust_core::{DblClickAction, Editor, WorldPos};
use wasm_bindgen::prelude::*;

use crate::{to_json, App};

impl App {
    /// A click gives the focus to the pane it is on. Returns the point of the sheet clicked.
    fn click(&mut self, pane: usize, sx: f32, sy: f32) -> WorldPos {
        self.editor.focus_pane(pane);
        self.editor.screen_to_world(sx, sy)
    }
}

#[wasm_bindgen]
impl App {
    pub fn pointer_down_on(&mut self, pane: usize, sx: f32, sy: f32, shift: bool, pan: bool) {
        let at = self.click(pane, sx, sy);
        self.editor.pointer_down(at, (sx, sy), shift, pan);
    }

    /// Returns whether the scene must be redrawn.
    pub fn pointer_move_on(&mut self, pane: usize, sx: f32, sy: f32) -> bool {
        let hovered = |ed: &Editor| [0, 1].map(|pane| ed.pane_hover_index(pane));
        let before = hovered(&self.editor);
        let follows = self.editor.scene_follows_pointer();
        self.editor.pointer_move_on_pane(pane, (sx, sy));
        follows || before != hovered(&self.editor)
    }

    pub fn pointer_up_on(&mut self, pane: usize, sx: f32, sy: f32) {
        // Not pressed on the other pane: there is nothing to finish there.
        if self.editor.pane_or_first(pane) == self.editor.active_pane() {
            let at = self.editor.screen_to_world(sx, sy);
            self.editor.pointer_up(at);
        }
    }

    /// The pointer left the canvases.
    pub fn clear_hover(&mut self) {
        self.editor.clear_hover();
    }

    pub fn begin_marquee_on(&mut self, pane: usize, sx: f32, sy: f32, shift: bool) {
        self.editor.focus_pane(pane);
        self.editor.begin_marquee((sx, sy), shift);
    }

    /// Returns the text to edit in place, `{"action":"properties"}` or `null`.
    pub fn dblclick_on(&mut self, pane: usize, sx: f32, sy: f32) -> String {
        let at = self.click(pane, sx, sy);
        match self.editor.handle_dblclick(at) {
            DblClickAction::TextEdit(session) => to_json(&session),
            DblClickAction::OpenProperties => r#"{"action":"properties"}"#.into(),
            DblClickAction::None => "null".into(),
        }
    }

    /// Returns whether the click has done something, so that there is no menu to open.
    pub fn pointer_right_on(&mut self, pane: usize, sx: f32, sy: f32) -> bool {
        let at = self.click(pane, sx, sy);
        self.editor.right_click(at.rounded())
    }

    /// Select what is under the pointer, unless it already is.
    pub fn prepare_context_menu_on(&mut self, pane: usize, sx: f32, sy: f32) {
        let at = self.click(pane, sx, sy);
        self.editor.prepare_context_menu(at);
    }

    /// Whether the selection being dragged stays in place and copies of it move.
    pub fn set_move_duplicate(&mut self, on: bool) {
        self.editor.set_move_duplicate(on);
    }

    /// Leave a copy of what is being dragged where it is now. False when nothing is.
    pub fn stamp_drag_copy(&mut self) -> bool {
        self.editor.stamp_drag_copy()
    }

    /// Snap as if the pitch were 1 while `on` (Alt). Returns whether the scene must be redrawn.
    pub fn set_snap_bypass(&mut self, on: bool) -> bool {
        self.editor.set_snap_bypass(on)
    }

    /// Show the lines of every label while `on` (Alt). Returns whether the scene must be redrawn.
    pub fn set_show_label_lines(&mut self, on: bool) -> bool {
        self.editor.set_show_label_lines(on)
    }
}
