//! Grid, snap and drawing defaults.

use super::{Editor, Tool};
use crate::document::{GridSettings, PrimitiveDefaults};

impl Editor {
    pub fn show_grid(&self) -> bool {
        self.doc.show_grid
    }

    pub fn set_show_grid(&mut self, on: bool) {
        self.doc.show_grid = on;
    }

    pub fn snap_enable(&self) -> bool {
        self.doc.snap_enable
    }

    pub fn set_snap_enable(&mut self, on: bool) {
        self.doc.snap_enable = on;
    }

    pub fn set_grid(&mut self, x: i32, y: i32) {
        self.apply_sheet_settings(GridSettings {
            grid: x,
            grid_y: y,
            ..self.doc.grid_settings()
        });
    }

    pub fn set_snap(&mut self, x: i32, y: i32) {
        self.apply_sheet_settings(GridSettings {
            snap: x,
            snap_y: y,
            ..self.doc.grid_settings()
        });
    }

    /// Grid and snap of the sheet in view.
    pub fn apply_sheet_settings(&mut self, settings: GridSettings) {
        let settings = settings.clamped();
        if self.doc.grid_settings() != settings {
            self.push_undo();
            self.doc.set_grid_settings(settings);
        }
    }

    pub fn hide_component_origin(&self) -> bool {
        self.doc.hide_component_origin
    }

    pub fn set_hide_component_origin(&mut self, on: bool) {
        self.apply_drawing_defaults(on, self.doc.defaults.clone());
    }

    pub fn apply_drawing_defaults(&mut self, hide_origin: bool, defaults: PrimitiveDefaults) {
        let defaults = defaults.clamped();
        if self.doc.hide_component_origin != hide_origin || self.doc.defaults != defaults {
            self.push_project_undo();
            self.doc.hide_component_origin = hide_origin;
            self.doc.defaults = defaults;
        }
    }

    /// Whether the shape being drawn, or the next one, is filled.
    pub fn filled(&self) -> bool {
        let defaults = &self.doc.defaults;
        let shape = match self.draft_tool().unwrap_or(self.tool) {
            Tool::Ellipse => &defaults.ellipse,
            Tool::Poly => &defaults.poly,
            Tool::PcbBoard => &defaults.board,
            _ => &defaults.rect,
        };
        shape.filled
    }
}
