//! Labels on the sheet: naming the selected object, and the lines that show what they name.

use super::history::SheetSnap;
use super::{Editor, TextEditSession};
use crate::consts::LABEL_GAP;
use crate::geom::Point;
use crate::hit::primitive_selectable;
use crate::labels::{label_of, label_ties, LabelIds, LabelTie};
use crate::library::{expanded_aabb, labelled_parts, Nesting};
use crate::primitive::Primitive;

/// A label being typed for the first time. It enters the history only when it is confirmed.
#[derive(Clone, Debug)]
pub(super) struct NewLabel {
    before: SheetSnap,
    object: usize,
}

/// From the centre of an object to the nearest point of its label, in world LU.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelLine {
    pub object: (f32, f32),
    pub label: (f32, f32),
}

impl Editor {
    fn rename_target(&self) -> Option<usize> {
        let &[index] = self.view.selected.as_slice() else {
            return None;
        };
        let p = self.doc.primitives.get(index)?;
        let editable = p.is_nameable() || matches!(p, Primitive::Text(_));
        (editable && !self.gesture_in_progress()).then_some(index)
    }

    /// True when one component, pad, pin or text is selected and nothing is being dragged or drawn.
    pub fn can_rename(&self) -> bool {
        self.rename_target().is_some()
    }

    /// Edit in place the selected text, or the label of the selected object. An object without
    /// one gets an empty label on its right, on the current layer.
    pub fn begin_label_edit(&mut self) -> Option<TextEditSession> {
        let object = self.rename_target()?;
        if !self.doc.primitives[object].is_nameable() {
            return self.begin_text_edit(object);
        }
        if let Some(label) = label_of(&self.doc.primitives, object) {
            return self.begin_text_edit(label);
        }
        let before = self.capture_sheet();
        let id = LabelIds::after(&self.doc.primitives).fresh();
        let bb = expanded_aabb(&self.doc.primitives[object], &self.libs);
        let text_height = self.doc.defaults.text.sy;
        let pos = Point::new(
            bb.max.x + LABEL_GAP,
            (bb.min.y + bb.max.y - text_height).div_euclid(2),
        );
        let mut label = self.new_text(pos, String::new());
        label.set_label_id(Some(id));
        self.doc.primitives[object].set_label_id(Some(id));
        let label = self.doc.insert(label);
        self.new_label = Some(NewLabel { before, object });
        self.begin_text_edit(label)
    }

    /// End the edit of a new label: keep it as one undo step, or leave no trace of it when it
    /// has no text.
    pub(super) fn settle_new_label(&mut self, new: NewLabel, label: usize, text: String) {
        if text.trim().is_empty() {
            self.restore_sheet(new.before);
            self.view.selected = vec![new.object];
            return;
        }
        if let Some(Primitive::Text(t)) = self.doc.primitives.get_mut(label) {
            t.text = text;
        }
        self.push_undo_sheet(new.before);
        self.view.selected = vec![label];
    }

    /// Show the lines of every label, those inside components included, and not only of the
    /// selected ones (Alt held). Never serialized. Returns whether anything changed.
    pub fn set_show_label_lines(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.show_label_lines, on) != on
    }

    /// Lines to draw on `pane`: those of the selected labels, or all of them.
    pub fn pane_label_lines(&self, pane: usize) -> Vec<LabelLine> {
        let prims = &self.pane_sheet(pane).primitives;
        let mut lines = Vec::new();
        if self.show_label_lines {
            self.push_all_label_lines(prims, &mut Nesting::default(), &mut lines);
        } else {
            let selected = self.pane_selected(pane);
            let ties = label_ties(prims).into_iter();
            let ties = ties.filter(|t| selected.contains(&t.label));
            lines.extend(ties.filter_map(|t| self.label_line(prims, t)));
        }
        lines
    }

    /// Lines of the ties in `prims`, then of those inside its component instances.
    fn push_all_label_lines<'a>(
        &'a self,
        prims: &[Primitive],
        nesting: &mut Nesting<'a>,
        out: &mut Vec<LabelLine>,
    ) {
        let ties = label_ties(prims).into_iter();
        out.extend(ties.filter_map(|t| self.label_line(prims, t)));
        for p in prims {
            let Primitive::Component(c) = p else {
                continue;
            };
            let Some((_, def)) = self.libs.lookup(&c.name) else {
                continue;
            };
            if nesting.enter(def) {
                self.push_all_label_lines(&labelled_parts(c, def), nesting, out);
                nesting.leave();
            }
        }
    }

    /// `None` when either end is on a hidden layer.
    fn label_line(&self, prims: &[Primitive], tie: LabelTie) -> Option<LabelLine> {
        let (object, label) = (&prims[tie.object], &prims[tie.label]);
        let visible = |p: &Primitive| primitive_selectable(p, &self.libs, &self.doc.layers);
        if !visible(object) || !visible(label) {
            return None;
        }
        let object = expanded_aabb(object, &self.libs);
        let label = label.selection_aabb();
        let middle = |a: i32, b: i32| (a + b) as f32 / 2.0;
        let (x, y) = (
            middle(object.min.x, object.max.x),
            middle(object.min.y, object.max.y),
        );
        Some(LabelLine {
            object: (x, y),
            label: (
                x.clamp(label.min.x as f32, label.max.x as f32),
                y.clamp(label.min.y as f32, label.max.y as f32),
            ),
        })
    }
}
