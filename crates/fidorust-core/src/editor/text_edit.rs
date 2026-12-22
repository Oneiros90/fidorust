//! In-place text editing and canvas double-click dispatch.

use super::{DblClickAction, Editor, TextEditSession, Tool};
use crate::labels::labelled_object;
use crate::primitive::{Primitive, Text};

impl Editor {
    pub fn text_edit_session(&self, index: usize) -> Option<TextEditSession> {
        match self.doc.primitives.get(index)? {
            Primitive::Text(Text {
                pos,
                sy,
                sx,
                angle,
                style,
                text,
                ..
            }) => Some(TextEditSession {
                index,
                text: text.clone(),
                wx: pos.x,
                wy: pos.y,
                sx: *sx,
                sy: *sy,
                angle: *angle,
                style: *style,
            }),
            _ => None,
        }
    }

    pub(super) fn begin_text_edit_index(&mut self, index: usize) -> Option<TextEditSession> {
        let session = self.text_edit_session(index)?;
        self.selected = vec![index];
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
        let Primitive::Text(t) = self.doc.primitives.get(index)? else {
            return None;
        };
        let mut t = t.clone();
        if let Some(typed) = &self.typed_text {
            t.text.clone_from(typed);
        }
        Some((index, t))
    }

    /// Double-click: finish a polygon draft, edit text in place, or open properties.
    pub fn handle_dblclick(&mut self, world: crate::geom::Point) -> DblClickAction {
        self.handle_dblclick_at(world.x as f64, world.y as f64)
    }

    pub fn handle_dblclick_at(&mut self, x: f64, y: f64) -> DblClickAction {
        if self.draft.as_ref().is_some_and(|d| d.tool == Tool::Poly) {
            self.finish_poly();
            return DblClickAction::None;
        }
        if self.draft.is_some() {
            return DblClickAction::None;
        }
        self.commit_drag_checkpoint();
        self.drag = None;
        let Some(hit) = self.pick_at(x, y) else {
            return DblClickAction::None;
        };
        if let Some(session) = self.begin_text_edit_index(hit.index) {
            return DblClickAction::TextEdit(session);
        }
        if self.tool != Tool::Select {
            return DblClickAction::None;
        }
        if !self.selected.contains(&hit.index) {
            self.selected = vec![hit.index];
        }
        DblClickAction::OpenProperties
    }

    /// Double-click handler: finish a polygon draft, or start in-place text edit.
    pub fn begin_text_edit_at(&mut self, world: crate::geom::Point) -> Option<TextEditSession> {
        match self.handle_dblclick(world) {
            DblClickAction::TextEdit(session) => Some(session),
            _ => None,
        }
    }

    pub fn begin_text_edit_selected(&mut self) -> Option<TextEditSession> {
        let index = *self.selected.first()?;
        self.begin_text_edit_index(index)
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
            self.selected = vec![index];
            self.delete_selected();
            return;
        }
        if !self.selected.contains(&index) {
            self.selected = vec![index];
        }
        self.replace_selected_text(text);
    }

    pub fn cancel_text_edit(&mut self) {
        let index = self.editing_text.take();
        if let (Some(new), Some(index)) = (self.new_label.take(), index) {
            self.settle_new_label(new, index, String::new());
        }
    }

    pub fn replace_selected_text(&mut self, text: String) {
        let changed = self.selected.iter().any(|&i| {
            matches!(
                self.doc.primitives.get(i),
                Some(Primitive::Text(Text { text: t, .. })) if *t != text
            )
        });
        if !changed {
            return;
        }
        self.push_undo();
        for &i in &self.selected {
            if let Some(Primitive::Text(Text { text: t, .. })) = self.doc.primitives.get_mut(i) {
                *t = text.clone();
            }
        }
    }
}
