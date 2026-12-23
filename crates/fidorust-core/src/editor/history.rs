//! Undo / redo history (hybrid: sheet geometry vs project-wide).

use super::components::EditedComponent;
use super::Editor;
use crate::consts::UNDO_CAP;
use crate::document::{Document, Sheet};
use crate::library::Library;

/// State of a sheet before an edit.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SheetSnap {
    index: usize,
    sheet: Sheet,
}

/// State of the project before an edit that is not of one sheet alone.
#[derive(Clone, Debug)]
pub(super) struct ProjectSnap {
    pub doc: Document,
    pub libraries: Vec<Library>,
    /// Set while a definition takes the place of the project.
    edited: Option<EditedComponent>,
}

#[derive(Clone, Debug)]
pub(super) enum HistoryOp {
    Sheet(SheetSnap),
    Project(Box<ProjectSnap>),
}

#[derive(Clone, Debug, Default)]
pub(super) struct History {
    undo: Vec<HistoryOp>,
    redo: Vec<HistoryOp>,
}

impl History {
    fn push(&mut self, op: HistoryOp) {
        self.undo.push(op);
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
}

impl Editor {
    pub(super) fn capture_sheet(&self) -> SheetSnap {
        self.capture_sheet_at(self.doc.view_index())
    }

    fn capture_sheet_at(&self, index: usize) -> SheetSnap {
        SheetSnap {
            index,
            sheet: self.doc.sheets.get(index).cloned().unwrap_or_default(),
        }
    }

    pub(super) fn capture_project(&self) -> ProjectSnap {
        ProjectSnap {
            doc: self.doc.clone(),
            libraries: self.libs.writable().cloned().collect(),
            edited: self.component_edit.as_ref().map(|s| s.edited.clone()),
        }
    }

    pub(super) fn restore_sheet(&mut self, SheetSnap { index, sheet }: SheetSnap) {
        if let Some(slot) = self.doc.sheets.get_mut(index) {
            *slot = sheet;
        }
        for pane in self.view.panes_mut() {
            if pane.sheet_index == index {
                pane.selected.clear();
            }
        }
    }

    fn restore_project(&mut self, snap: ProjectSnap) {
        let ProjectSnap {
            doc,
            libraries,
            edited,
        } = snap;
        self.doc = doc;
        if let (Some(session), Some(edited)) = (&mut self.component_edit, edited) {
            session.edited = edited;
        }
        if !self.libs.writable().eq(&libraries) {
            self.libs.restore_writable(libraries);
            self.bump_libs_rev();
        }
        self.clamp_pane_sheets();
        self.clamp_current_layer();
        // Behind a definition being edited the selection is still good, or already empty.
        self.view.clear_selections();
    }

    /// Geometry / grid-snap of the view sheet.
    pub(super) fn push_undo(&mut self) {
        self.push_undo_sheet(self.capture_sheet());
    }

    pub(super) fn push_undo_sheet(&mut self, before: SheetSnap) {
        self.layer_color_edit = None;
        self.history.push(HistoryOp::Sheet(before));
    }

    /// Undo step for an edit made outside the editor (extension commands).
    pub fn snapshot_sheet_undo(&mut self) {
        self.push_undo();
    }

    /// Layers, libraries, and project drawing defaults.
    pub(super) fn push_project_undo(&mut self) {
        self.push_undo_project(self.capture_project());
    }

    /// A drag in progress ends here, as a step of its own: what it goes back to is of a sheet as
    /// it was before this edit.
    pub(super) fn push_undo_project(&mut self, before: ProjectSnap) {
        self.commit_drag_checkpoint();
        self.drag = None;
        self.layer_color_edit = None;
        self.history.push(HistoryOp::Project(Box::new(before)));
    }

    pub(super) fn begin_drag_checkpoint(&mut self) {
        if self.drag_checkpoint.is_none() {
            self.drag_checkpoint = Some(self.capture_sheet());
        }
    }

    pub(super) fn commit_drag_checkpoint(&mut self) {
        if let Some(before) = self.drag_checkpoint.take() {
            if self.doc.sheets.get(before.index) != Some(&before.sheet) {
                self.push_undo_sheet(before);
            }
        }
    }

    pub(super) fn clear_history(&mut self) {
        self.history = History::default();
        self.drag_checkpoint = None;
        self.layer_color_edit = None;
    }

    pub fn undo(&mut self) {
        self.settle_edits();
        if let Some(op) = self.history.undo.pop() {
            let back = self.apply(op);
            self.history.redo.push(back);
        }
    }

    pub fn redo(&mut self) {
        self.settle_edits();
        if let Some(op) = self.history.redo.pop() {
            let back = self.apply(op);
            self.history.undo.push(back);
        }
    }

    /// End what the pointer or the keyboard is in the middle of.
    fn settle_edits(&mut self) {
        self.cancel_text_edit();
        self.commit_drag_checkpoint();
        self.layer_color_edit = None;
        self.drag = None;
    }

    /// Returns what brings the present state back.
    fn apply(&mut self, op: HistoryOp) -> HistoryOp {
        match op {
            HistoryOp::Sheet(snap) => {
                let back = self.capture_sheet_at(snap.index);
                self.restore_sheet(snap);
                HistoryOp::Sheet(back)
            }
            HistoryOp::Project(snap) => {
                let back = self.capture_project();
                self.restore_project(*snap);
                HistoryOp::Project(Box::new(back))
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
}
