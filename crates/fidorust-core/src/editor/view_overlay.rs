//! Ephemeral canvas presentation. Not saved, not undoable, not part of the `.fcd`.

use super::Editor;
use crate::geom::Point;

/// Canvas chrome (background / grid / selection) independent of the UI theme picker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasPalette {
    pub bg: [f32; 3],
    pub grid: [f32; 3],
    pub selection: [f32; 3],
}

/// Top-level primitive indices painted a colour other than [`ViewOverlay::ink`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayTint {
    pub ids: Vec<usize>,
    pub color: [u8; 4],
}

/// Extra stroke not tied to a document primitive (partial wire highlights).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayStroke {
    pub a: Point,
    pub b: Point,
    pub color: [u8; 4],
    /// `None` draws a schematic line (document stroke). `Some(w)` draws a PCB
    /// track of width `w` LU, matching the underlying primitive.
    pub width: Option<i32>,
}

/// Non-document colours applied at tessellation time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewOverlay {
    /// Replace layer ink for primitives that are not tinted or selected.
    /// With [`Self::other_ink`], this colour is only the first layer.
    pub ink: Option<[u8; 4]>,
    /// Ink for layers after the first. `None` keeps [`Self::ink`] on every layer.
    pub other_ink: Option<[u8; 4]>,
    /// First match wins.
    pub tints: Vec<OverlayTint>,
    /// Top-level primitives drawn again above every layer (same tint rules).
    pub foreground_ids: Vec<usize>,
    pub canvas: Option<CanvasPalette>,
    pub strokes: Vec<OverlayStroke>,
}

impl ViewOverlay {
    pub fn tint_color(&self, index: usize) -> Option<[u8; 4]> {
        self.tints
            .iter()
            .find(|t| t.ids.contains(&index))
            .map(|t| t.color)
    }
}

impl Editor {
    pub fn view_overlay(&self) -> Option<&ViewOverlay> {
        self.view_overlay_for_pane(self.active_pane())
    }

    pub fn view_overlay_for_pane(&self, pane: usize) -> Option<&ViewOverlay> {
        self.view_overlay[pane.min(1)].as_ref()
    }

    pub fn set_view_overlay(&mut self, overlay: Option<ViewOverlay>) {
        self.view_overlay = [overlay.clone(), overlay];
    }

    pub fn set_view_overlay_for_pane(&mut self, pane: usize, overlay: Option<ViewOverlay>) {
        self.view_overlay[pane.min(1)] = overlay;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::LibrarySet;

    fn with_ink(ink: [u8; 4]) -> Option<ViewOverlay> {
        Some(ViewOverlay {
            ink: Some(ink),
            ..Default::default()
        })
    }

    #[test]
    fn overlay_is_not_in_undo() {
        let mut ed = Editor::new(LibrarySet::new());
        ed.set_grid(10, 10);
        ed.set_view_overlay(with_ink([0, 0, 0, 255]));
        ed.undo();
        assert_eq!(ed.view_overlay(), with_ink([0, 0, 0, 255]).as_ref());
    }

    #[test]
    fn overlay_is_independent_per_pane() {
        let mut ed = Editor::new(LibrarySet::new());
        ed.set_split(true);
        let (left, right) = (with_ink([1, 0, 0, 255]), with_ink([0, 1, 0, 255]));
        ed.set_view_overlay_for_pane(0, left.clone());
        ed.set_view_overlay_for_pane(1, right.clone());
        ed.set_active_pane(0);
        assert_eq!(ed.view_overlay(), left.as_ref());
        ed.set_active_pane(1);
        assert_eq!(ed.view_overlay(), right.as_ref());
        assert_eq!(ed.view_overlay_for_pane(0), left.as_ref());
    }
}
