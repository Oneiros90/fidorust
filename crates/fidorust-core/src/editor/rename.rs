//! Names of component instances, pads and pins on the sheet: all of them at once, and renaming in place.

use serde::Serialize;

use super::tools::Drag;
use super::Editor;
use crate::geom::{Aabb, Point};
use crate::hit::{name_at, HitQuery};
use crate::library::{expand_with_names, NameSpan};
use crate::primitive::Primitive;

/// Name of an object and the world point at its centre.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NameLabel {
    pub name: String,
    pub hovered: bool,
    pub wx: f64,
    pub wy: f64,
}

/// What the name editor starts from.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NameEditSession {
    /// Current name; empty when the object has none.
    pub name: String,
    /// World point the tooltip hangs from.
    pub wx: f64,
    pub wy: f64,
}

impl Editor {
    /// Every name on the sheet of `pane`, also of the parts inside components, without what is
    /// on hidden layers. Empty while
    /// objects are being moved or placed: the labels would cover the place they go to.
    pub fn pane_name_labels(&self, pane: usize) -> Vec<NameLabel> {
        let placing = match &self.drag {
            Some(Drag::Move { offset, .. }) => *offset != Point::new(0, 0),
            Some(Drag::Handle { .. } | Drag::PlaceClone { .. }) => true,
            Some(Drag::Marquee { .. } | Drag::Pan { .. }) | None => false,
        };
        if placing {
            return Vec::new();
        }
        let layers = &self.doc.layers;
        let hover = self.hover_index.filter(|_| pane == self.active_pane());
        let mut labels = Vec::new();
        for (i, p) in self.pane_sheet(pane).primitives.iter().enumerate() {
            if !p.is_nameable() {
                continue;
            }
            let (parts, names) = expand_with_names(p, &self.libs);
            let hovered = if hover == Some(i) {
                self.hovered_name(&parts, &names)
            } else {
                None
            };
            for (n, span) in names.iter().enumerate() {
                let parts = &parts[span.parts.clone()];
                if !parts.iter().any(|q| layers.visible(q.layer())) {
                    continue;
                }
                let mut bb = Aabb::empty();
                for q in parts {
                    bb.include_aabb(&q.aabb());
                }
                labels.push(NameLabel {
                    name: span.name.to_string(),
                    hovered: hovered == Some(n),
                    wx: f64::from(bb.min.x + bb.max.x) / 2.0,
                    wy: f64::from(bb.min.y + bb.max.y) / 2.0,
                });
            }
        }
        labels
    }

    /// Which of the `names` of the hovered object the pointer is on.
    pub(super) fn hovered_name(&self, parts: &[Primitive], names: &[NameSpan]) -> Option<usize> {
        let (sx, sy) = self.pointer?;
        let (x, y) = self.screen_to_world_xy(sx, sy);
        let query = HitQuery {
            x,
            y,
            zoom: self.zoom,
            defaults: &self.doc.defaults,
        };
        name_at(parts, names, &self.doc.layers, query)
    }

    fn rename_target(&self) -> Option<usize> {
        let &[index] = self.selected.as_slice() else {
            return None;
        };
        let nameable = self.doc.primitives.get(index)?.is_nameable();
        (nameable && !self.scene_follows_pointer()).then_some(index)
    }

    /// True when one component, pad or pin is selected and nothing is being dragged or drawn.
    pub fn can_rename(&self) -> bool {
        self.rename_target().is_some()
    }

    /// The tooltip stays where it is if the pointer is on the object, else it goes below it.
    pub fn name_edit_session(&self) -> Option<NameEditSession> {
        let index = self.rename_target()?;
        let name = self.doc.primitives[index].instance_name().unwrap_or("");
        let pointer = self.pointer.filter(|_| self.hover_index == Some(index));
        let (wx, wy) = match pointer {
            Some((sx, sy)) => self.screen_to_world_xy(sx, sy),
            None => {
                let bb = self.doc.selected_aabb(&self.selected, &self.libs);
                (f64::from(bb.min.x + bb.max.x) / 2.0, f64::from(bb.max.y))
            }
        };
        Some(NameEditSession {
            name: name.to_string(),
            wx,
            wy,
        })
    }
}
