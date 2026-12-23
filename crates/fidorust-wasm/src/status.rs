//! What the UI needs to know after every change.

use fidorust_core::geom::lu_to_mm;
use fidorust_core::{Editor, PrimitiveDefaults, SameTarget, Tool};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{to_json, App};

#[wasm_bindgen]
impl App {
    pub fn status_json(&self) -> String {
        to_json(&Status::new(&self.editor))
    }
}

#[derive(Serialize)]
struct Status {
    tool: &'static str,
    layer: u8,
    /// Pointer.
    x: i32,
    y: i32,
    xmm: f64,
    ymm: f64,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    /// Primitives on the sheet.
    n: usize,
    /// How many of them are selected.
    selected: usize,
    can_undo: bool,
    can_redo: bool,
    title: String,
    snap: i32,
    snap_y: i32,
    grid: i32,
    grid_y: i32,
    snap_enable: bool,
    show_grid: bool,
    hide_component_origin: bool,
    defaults: PrimitiveDefaults,
    /// Component about to be placed.
    pending_component: Option<String>,
    duplicate_drag: bool,
    /// What is under the pointer.
    hover_op: Option<String>,
    /// One component, pad or pin is selected, so its label can be edited in place.
    can_rename: bool,
    can_split_component: bool,
    can_edit_component: bool,
    selected_library_stem: Option<String>,
    selected_library_key: Option<String>,
    selected_library_name: Option<String>,
    /// What "select all the same" would pick: a primitive type id, or "component" with
    /// `select_same_name` the name of the component.
    select_same_kind: Option<&'static str>,
    select_same_name: Option<String>,
    can_common_node: bool,
    common_node_on: bool,
    common_node_names: Vec<String>,
    common_node_count: usize,
    editing_component: Option<String>,
    editing_component_name: Option<String>,
    editing_component_dirty: bool,
    libs_rev: u32,
    split: bool,
    active_pane: usize,
    pane_sheets: [usize; 2],
    pane_zoom: [f32; 2],
    pane_pan_x: [f32; 2],
    pane_pan_y: [f32; 2],
    pane_hover_hit: [bool; 2],
    sheets: Vec<String>,
}

impl Status {
    fn new(ed: &Editor) -> Self {
        let doc = ed.doc();
        let hover = ed.hover().unwrap_or_default();
        let (selected_library_stem, selected_library_key, selected_library_name) =
            ed.selected_library_component().map_or_else(
                || (None, None, None),
                |(stem, key, name)| (Some(stem), Some(key), Some(name)),
            );
        let (select_same_kind, select_same_name) = match ed.select_same_target() {
            None => (None, None),
            Some(SameTarget::Kind(kind)) => (Some(kind), None),
            Some(SameTarget::Component(id)) => {
                let name = ed.libs().lookup(&id).map(|(_, def)| def.name.clone());
                (Some("component"), Some(name.unwrap_or(id)))
            }
        };
        Self {
            tool: ed.tool().id(),
            layer: ed.layer().0,
            x: hover.x,
            y: hover.y,
            xmm: lu_to_mm(hover.x),
            ymm: lu_to_mm(hover.y),
            zoom: ed.zoom(),
            pan_x: ed.pan().0,
            pan_y: ed.pan().1,
            n: doc.primitives.len(),
            selected: ed.selected().len(),
            can_undo: ed.can_undo(),
            can_redo: ed.can_redo(),
            title: doc.title.clone(),
            snap: doc.snap,
            snap_y: doc.snap_y,
            grid: doc.grid,
            grid_y: doc.grid_y,
            snap_enable: ed.snap_enable(),
            show_grid: ed.show_grid(),
            hide_component_origin: ed.hide_component_origin(),
            defaults: doc.defaults.clone(),
            pending_component: ed
                .pending_component()
                .filter(|_| ed.tool() == Tool::Component)
                .map(str::to_string),
            duplicate_drag: ed.duplicate_drag(),
            hover_op: ed.hover_op(),
            can_rename: ed.can_rename(),
            can_split_component: ed.can_split_component(),
            can_edit_component: ed.can_edit_component(),
            selected_library_stem,
            selected_library_key,
            selected_library_name,
            select_same_kind,
            select_same_name,
            can_common_node: ed.can_common_node(),
            common_node_on: ed.common_node_on(),
            common_node_names: ed.selected_common_node_names(),
            common_node_count: ed.selected_component_count(),
            editing_component: ed
                .editing_component()
                .map(|(stem, key)| format!("{stem}.{key}")),
            editing_component_name: ed.editing_component_name(),
            editing_component_dirty: ed.editing_component_dirty(),
            libs_rev: ed.libs_rev(),
            split: ed.split(),
            active_pane: ed.active_pane(),
            pane_sheets: [0, 1].map(|pane| ed.pane_sheet_index(pane)),
            pane_zoom: [0, 1].map(|pane| ed.pane_zoom(pane)),
            pane_pan_x: [0, 1].map(|pane| ed.pane_pan(pane).0),
            pane_pan_y: [0, 1].map(|pane| ed.pane_pan(pane).1),
            pane_hover_hit: [0, 1].map(|pane| ed.tool() == Tool::Select && ed.pane_hover_hit(pane)),
            sheets: ed.sheet_names(),
        }
    }
}
