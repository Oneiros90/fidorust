//! In-place text editing and canvas double-click dispatch.

use super::{DblClickAction, Editor, TextEditSession, Tool};
use crate::geom::WorldPos;
use crate::labels::labelled_object;
use crate::primitive::{Primitive, Text};

impl Editor {
    /// Text being edited in place.
    pub fn editing_text(&self) -> Option<usize> {
        self.editing_text
    }

    fn text_at(&self, index: usize) -> Option<&Text> {
        match self.doc.primitives.get(index)? {
            Primitive::Text(t) => Some(t),
            _ => None,
        }
    }

    fn text_edit_session(&self, index: usize) -> Option<TextEditSession> {
        let t = self.text_at(index)?;
        Some(TextEditSession {
            index,
            text: t.text.clone(),
            wx: t.pos.x,
            wy: t.pos.y,
            sx: t.sx,
            sy: t.sy,
            angle: t.angle,
            style: t.style,
        })
    }

    pub(super) fn begin_text_edit(&mut self, index: usize) -> Option<TextEditSession> {
        let session = self.text_edit_session(index)?;
        self.view.selected = vec![index];
        self.commit_drag_checkpoint();
        self.drag = None;
        self.editing_text = Some(index);
        self.typed_text = None;
        Some(session)
    }

    /// Show `text` in place of the text being edited, without changing the document. False when
    /// no text is being edited.
    pub fn set_typed_text(&mut self, text: String) -> bool {
        let editing = self.editing_text.is_some();
        self.typed_text = editing.then_some(text);
        editing
    }

    /// The text being edited, as it would be if the edit was confirmed now.
    pub fn text_in_edit(&self) -> Option<(usize, Text)> {
        let index = self.editing_text?;
        let mut t = self.text_at(index)?.clone();
        if let Some(typed) = &self.typed_text {
            t.text.clone_from(typed);
        }
        Some((index, t))
    }

    /// Double-click: finish a polygon draft, edit text in place, or open properties.
    pub fn handle_dblclick(&mut self, at: impl Into<WorldPos>) -> DblClickAction {
        if self.draft_tool() == Some(Tool::Poly) {
            self.finish_poly();
            return DblClickAction::None;
        }
        if self.draft.is_some() {
            return DblClickAction::None;
        }
        self.commit_drag_checkpoint();
        self.drag = None;
        let Some(hit) = self.pick(at.into()) else {
            return DblClickAction::None;
        };
        if let Some(session) = self.begin_text_edit(hit.index) {
            return DblClickAction::TextEdit(session);
        }
        if self.tool != Tool::Select {
            return DblClickAction::None;
        }
        if !self.view.selected.contains(&hit.index) {
            self.view.selected = vec![hit.index];
        }
        DblClickAction::OpenProperties
    }

    pub fn commit_text_edit(&mut self, text: String) {
        let Some(index) = self.editing_text.take() else {
            return;
        };
        if let Some(new) = self.new_label.take() {
            self.settle_new_label(new, index, text);
            return;
        }
        // Emptying a label takes the name away: the text would stay there, but invisible.
        if text.trim().is_empty() && labelled_object(&self.doc.primitives, index).is_some() {
            self.view.selected = vec![index];
            self.delete_selected();
            return;
        }
        if !self.view.selected.contains(&index) {
            self.view.selected = vec![index];
        }
        self.replace_selected_text(&text);
    }

    pub fn cancel_text_edit(&mut self) {
        let index = self.editing_text.take();
        if let (Some(new), Some(index)) = (self.new_label.take(), index) {
            self.settle_new_label(new, index, String::new());
        }
    }

    fn replace_selected_text(&mut self, text: &str) {
        let is_other = |p: &Primitive| matches!(p, Primitive::Text(t) if t.text != text);
        if !self.selected_primitives().any(is_other) {
            return;
        }
        self.push_undo();
        for &i in &self.view.selected {
            if let Some(Primitive::Text(t)) = self.doc.primitives.get_mut(i) {
                t.text = text.to_string();
            }
        }
    }

    /// Text for the selected texts, and for those that the Text tool will insert.
    pub fn set_pending_text(&mut self, text: String) {
        self.replace_selected_text(&text);
        self.pending_text = text;
    }
}
