//! The views of the project on screen: one pane, or two side by side.

use std::ops::{Deref, DerefMut};

use super::Editor;
use crate::consts::{FIT_MARGIN, ZOOM_DEFAULT};
use crate::document::Sheet;
use crate::geom::Point;

/// What is under the pointer.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hover {
    /// Canvas position of the last pointer move, while the pointer is on this pane.
    pub pointer: Option<(f32, f32)>,
    /// Snapped position on the sheet.
    pub at: Option<Point>,
    /// True over selectable geometry.
    pub hit: bool,
    /// Top-level primitive to tint, with the Select tool.
    pub index: Option<usize>,
}

impl Hover {
    /// What was there may be gone: the next move finds out.
    pub fn forget_hit(&mut self) {
        self.hit = false;
        self.index = None;
    }
}

#[derive(Clone, Debug)]
pub(super) struct Pane {
    pub sheet_index: usize,
    pub zoom: f32,
    pub pan: (f32, f32),
    pub selected: Vec<usize>,
    pub hover: Hover,
}

impl Default for Pane {
    fn default() -> Self {
        Self {
            sheet_index: 0,
            zoom: ZOOM_DEFAULT,
            pan: (FIT_MARGIN, FIT_MARGIN),
            selected: Vec::new(),
            hover: Hover::default(),
        }
    }
}

/// Dereferences to the pane in focus: menus, keyboard and status refer to its sheet.
#[derive(Clone, Debug, Default)]
pub(super) struct Panes {
    panes: [Pane; 2],
    split: bool,
    /// The first pane without split view.
    focused: usize,
}

impl Deref for Panes {
    type Target = Pane;

    fn deref(&self) -> &Pane {
        &self.panes[self.focused]
    }
}

impl DerefMut for Panes {
    fn deref_mut(&mut self) -> &mut Pane {
        &mut self.panes[self.focused]
    }
}

impl Panes {
    pub fn panes_mut(&mut self) -> &mut [Pane; 2] {
        &mut self.panes
    }

    pub fn other_mut(&mut self) -> &mut Pane {
        &mut self.panes[1 - self.focused]
    }

    fn get(&self, pane: usize) -> &Pane {
        &self.panes[pane.min(1)]
    }

    pub fn clear_selections(&mut self) {
        for pane in &mut self.panes {
            pane.selected.clear();
        }
    }

    /// Back to one pane on the first sheet. The pointer does not move.
    pub fn reset(&mut self) {
        let hover = self.hover;
        *self = Self::default();
        self.hover = hover;
    }
}

impl Editor {
    pub fn split(&self) -> bool {
        self.view.split
    }

    /// Show two panes, or the one in focus alone. Definitions are edited in one pane.
    pub fn set_split(&mut self, on: bool) {
        let on = on && self.component_edit.is_none();
        if on == self.view.split {
            return;
        }
        if on {
            let sheet_index = companion_sheet(self.view.sheet_index, self.doc.sheets.len());
            let other = self.view.other_mut();
            other.sheet_index = sheet_index;
            other.selected.clear();
            other.hover = Hover::default();
        } else {
            self.view.panes[0] = Pane::clone(&self.view);
            self.view.focused = 0;
        }
        self.view.split = on;
    }

    pub fn active_pane(&self) -> usize {
        self.view.focused
    }

    /// `pane`, or the only one there is without split view.
    pub fn pane_or_first(&self, pane: usize) -> usize {
        if self.view.split {
            pane.min(1)
        } else {
            0
        }
    }

    pub fn set_active_pane(&mut self, pane: usize) {
        self.view.focused = self.pane_or_first(pane);
        self.sync_view_sheet();
    }

    /// The document follows the pane in focus.
    pub(super) fn sync_view_sheet(&mut self) {
        self.doc.set_view_index(self.view.sheet_index);
    }

    /// Give the focus to `pane`. A drag or a draft left unfinished on the other pane is dropped,
    /// as with Escape: it belongs to that sheet.
    pub fn focus_pane(&mut self, pane: usize) {
        if self.pane_or_first(pane) != self.active_pane() {
            self.cancel_draft();
        }
        self.set_active_pane(pane);
    }

    /// Run `f` on `pane` and leave the focus where it is. A drag or a draft of the pane in focus
    /// is out of its reach.
    pub fn with_pane<R>(&mut self, pane: usize, f: impl FnOnce(&mut Self) -> R) -> R {
        let focused = self.active_pane();
        if self.pane_or_first(pane) == focused {
            return f(self);
        }
        let (drag, draft) = (self.drag.take(), self.draft.take());
        self.set_active_pane(pane);
        let out = f(self);
        self.set_active_pane(focused);
        (self.drag, self.draft) = (drag, draft);
        out
    }

    pub fn pane_zoom(&self, pane: usize) -> f32 {
        self.view.get(pane).zoom
    }

    pub fn pane_pan(&self, pane: usize) -> (f32, f32) {
        self.view.get(pane).pan
    }

    pub fn pane_selected(&self, pane: usize) -> &[usize] {
        &self.view.get(pane).selected
    }

    pub fn pane_hover(&self, pane: usize) -> Option<Point> {
        self.view.get(pane).hover.at
    }

    pub fn pane_hover_hit(&self, pane: usize) -> bool {
        self.view.get(pane).hover.hit
    }

    pub fn pane_hover_index(&self, pane: usize) -> Option<usize> {
        self.view.get(pane).hover.index
    }

    /// Pane under the pointer, and canvas position of the last pointer move there.
    pub(super) fn pointer(&self) -> Option<(usize, (f32, f32))> {
        let count = if self.view.split { 2 } else { 1 };
        (0..count).find_map(|i| Some((i, self.view.get(i).hover.pointer?)))
    }

    pub fn pane_sheet_index(&self, pane: usize) -> usize {
        self.view.get(pane).sheet_index
    }

    pub fn pane_sheet(&self, pane: usize) -> &Sheet {
        let last = self.doc.sheets.len() - 1;
        &self.doc.sheets[self.pane_sheet_index(pane).min(last)]
    }

    pub fn set_pane_sheet(&mut self, pane: usize, sheet: usize) {
        if sheet >= self.doc.sheets.len() {
            return;
        }
        let pane = self.pane_or_first(pane);
        let pane = &mut self.view.panes[pane];
        pane.sheet_index = sheet;
        pane.selected.clear();
        pane.hover = Hover::default();
        self.sync_view_sheet();
    }

    pub fn set_pane_view(&mut self, pane: usize, zoom: f32, pan: (f32, f32)) {
        let pane = self.pane_or_first(pane);
        let pane = &mut self.view.panes[pane];
        (pane.zoom, pane.pan) = (zoom, pan);
    }

    /// The pointer left the canvas.
    pub fn clear_hover(&mut self) {
        for pane in self.view.panes_mut() {
            pane.hover = Hover::default();
        }
    }

    /// On the canvas and, behind a definition being edited, on the project.
    pub(super) fn clear_all_selections(&mut self) {
        self.view.clear_selections();
        if let Some(session) = &mut self.component_edit {
            session.view.clear_selections();
        }
    }

    /// Some sheets may be gone.
    pub(super) fn clamp_pane_sheets(&mut self) {
        let last = self.doc.sheets.len() - 1;
        for pane in self.view.panes_mut() {
            if pane.sheet_index > last {
                pane.sheet_index = last;
                pane.selected.clear();
            }
        }
        self.sync_view_sheet();
    }
}

/// Sheet shown in the pane that appears when split view turns on.
/// The sheet already on screen stays on the left. The right pane takes the next
/// sheet, or the previous one when the current sheet is last. The same sheet
/// is repeated only when the project has a single sheet.
fn companion_sheet(current: usize, count: usize) -> usize {
    if current + 1 < count {
        current + 1
    } else {
        current.saturating_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_pane_takes_the_nearest_other_sheet() {
        assert_eq!(companion_sheet(0, 3), 1);
        assert_eq!(companion_sheet(2, 3), 1);
        assert_eq!(companion_sheet(0, 1), 0);
    }
}
