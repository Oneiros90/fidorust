//! Names of component instances and pads on the sheet: all of them at once, and renaming in place.

use serde::Serialize;

use super::tools::Drag;
use super::Editor;
use crate::geom::Point;
use crate::hit::primitive_selectable;
use crate::library::expanded_aabb;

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
    /// Every name on the sheet of `pane`, without the objects on hidden layers. Empty while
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
        let hover = self.pane_hover_index(pane);
        let primitives = self.pane_sheet(pane).primitives.iter().enumerate();
        primitives
            .filter_map(|(i, p)| {
                let name = p.instance_name()?;
                if !primitive_selectable(p, &self.libs, &self.doc.layers) {
                    return None;
                }
                let bb = expanded_aabb(p, &self.libs);
                Some(NameLabel {
                    name: name.to_string(),
                    hovered: hover == Some(i),
                    wx: f64::from(bb.min.x + bb.max.x) / 2.0,
                    wy: f64::from(bb.min.y + bb.max.y) / 2.0,
                })
            })
            .collect()
    }

    fn rename_target(&self) -> Option<usize> {
        let &[index] = self.selected.as_slice() else {
            return None;
        };
        let nameable = self.doc.primitives.get(index)?.is_nameable();
        (nameable && !self.scene_follows_pointer()).then_some(index)
    }

    /// True when one component or pad is selected and nothing is being dragged or drawn.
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
