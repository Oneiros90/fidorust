//! JSON DTOs for the WASM ↔ UI bridge.

use fidorust_core::{DblClickAction, Document, Editor, SameTarget, TextEditSession, Tool};
use serde::{Deserialize, Serialize};

pub fn to_json<T: Serialize>(v: &T, fallback: &'static str) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| fallback.into())
}

#[derive(Serialize)]
pub struct StatusDto {
    pub tool: String,
    pub layer: u8,
    pub x: i32,
    pub y: i32,
    pub xmm: f64,
    pub ymm: f64,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub pcb: bool,
    pub n: usize,
    pub selected: usize,
    pub can_undo: bool,
    pub can_redo: bool,
    pub title: String,
    pub snap: i32,
    pub snap_y: i32,
    pub grid: i32,
    pub grid_y: i32,
    pub snap_enable: bool,
    pub show_grid: bool,
    pub hide_component_origin: bool,
    pub defaults: fidorust_core::PrimitiveDefaults,
    pub pending_component: Option<String>,
    pub duplicate_drag: bool,
    pub hover_hit: bool,
    pub hover_op: Option<String>,
    /// User-given name of the hovered component or pad, for the canvas tooltip.
    pub hover_instance_name: Option<String>,
    /// One component or pad is selected, so its name can be edited in place.
    pub can_rename: bool,
    pub can_create_component: bool,
    pub can_split_component: bool,
    pub can_edit_component: bool,
    pub selected_library_stem: Option<String>,
    pub selected_library_key: Option<String>,
    pub selected_library_name: Option<String>,
    /// What "select all the same" would pick: a primitive type id, or
    /// "component" with `select_same_name` the component's name.
    pub select_same_kind: Option<String>,
    pub select_same_name: Option<String>,
    pub can_common_node: bool,
    pub common_node_on: bool,
    pub common_node_names: Vec<String>,
    pub common_node_count: usize,
    pub editing_component: Option<String>,
    pub editing_component_name: Option<String>,
    pub editing_component_dirty: bool,
    pub libs_rev: u32,
    pub split: bool,
    pub active_pane: usize,
    pub pane_sheets: [usize; 2],
    pub pane_zoom: [f32; 2],
    pub pane_pan_x: [f32; 2],
    pub pane_pan_y: [f32; 2],
    pub sheets: Vec<String>,
}

impl StatusDto {
    pub fn from_editor(ed: &Editor) -> Self {
        let hover = ed.hover().unwrap_or(fidorust_core::Point::new(0, 0));
        let editing = ed
            .editing_component()
            .map(|(stem, key)| format!("{stem}.{key}"));
        let selected_lib = ed.selected_library_component();
        let same = ed.select_same_target();
        Self {
            tool: ed.tool().id().into(),
            layer: ed.layer().0,
            x: hover.x,
            y: hover.y,
            xmm: Document::lu_to_mm(hover.x),
            ymm: Document::lu_to_mm(hover.y),
            zoom: ed.zoom(),
            pan_x: ed.pan().0,
            pan_y: ed.pan().1,
            pcb: ed.doc().pcb_mode,
            n: ed.doc().primitives.len(),
            selected: ed.selected().len(),
            can_undo: ed.can_undo(),
            can_redo: ed.can_redo(),
            title: ed.doc().title.clone(),
            snap: ed.doc().snap,
            snap_y: ed.doc().snap_y,
            grid: ed.doc().grid,
            grid_y: ed.doc().grid_y,
            snap_enable: ed.snap_enable(),
            show_grid: ed.show_grid(),
            hide_component_origin: ed.hide_component_origin(),
            defaults: ed.doc().defaults.clone(),
            pending_component: if ed.tool() == Tool::Component {
                ed.pending_component().map(str::to_string)
            } else {
                None
            },
            duplicate_drag: ed.duplicate_drag(),
            hover_hit: ed.tool() == Tool::Select && ed.hover_hit(),
            hover_op: ed.hover_op(),
            hover_instance_name: ed.hover_instance_name().map(str::to_string),
            can_rename: ed.can_rename(),
            can_create_component: ed.can_create_component(),
            can_split_component: ed.can_split_component(),
            can_edit_component: ed.can_edit_component(),
            selected_library_stem: selected_lib.as_ref().map(|(stem, _, _)| stem.clone()),
            selected_library_key: selected_lib.as_ref().map(|(_, key, _)| key.clone()),
            selected_library_name: selected_lib.as_ref().map(|(_, _, name)| name.clone()),
            select_same_kind: same.as_ref().map(|t| match t {
                SameTarget::Component(_) => "component".to_string(),
                SameTarget::Kind(kind) => (*kind).to_string(),
            }),
            select_same_name: match &same {
                Some(SameTarget::Component(id)) => Some(
                    ed.libs()
                        .lookup(id)
                        .map(|(_, def)| def.name.clone())
                        .unwrap_or_else(|| id.clone()),
                ),
                _ => None,
            },
            can_common_node: ed.can_common_node(),
            common_node_on: ed.common_node_on(),
            common_node_names: ed.selected_common_node_names(),
            common_node_count: ed.selected_component_count(),
            editing_component: editing,
            editing_component_name: ed.editing_component_name(),
            editing_component_dirty: ed.editing_component_dirty(),
            libs_rev: ed.libs_rev(),
            split: ed.split(),
            active_pane: ed.active_pane(),
            pane_sheets: [ed.pane_sheet_index(0), ed.pane_sheet_index(1)],
            pane_zoom: [ed.pane_zoom(0), ed.pane_zoom(1)],
            pane_pan_x: [ed.pane_pan(0).0, ed.pane_pan(1).0],
            pane_pan_y: [ed.pane_pan(0).1, ed.pane_pan(1).1],
            sheets: ed.sheet_names(),
        }
    }
}

#[derive(Serialize)]
pub struct TextEditDto {
    #[serde(flatten)]
    pub session: TextEditSession,
    pub screen_x: f32,
    pub screen_y: f32,
    pub zoom: f32,
}

pub fn text_edit_json(ed: &Editor, session: TextEditSession) -> String {
    let (screen_x, screen_y) = ed.world_to_screen(session.wx as f32, session.wy as f32);
    to_json(
        &TextEditDto {
            session,
            screen_x,
            screen_y,
            zoom: ed.zoom(),
        },
        "null",
    )
}

pub fn dblclick_json(ed: &Editor, action: DblClickAction) -> String {
    match action {
        DblClickAction::TextEdit(session) => text_edit_json(ed, session),
        DblClickAction::OpenProperties => "{\"action\":\"properties\"}".into(),
        DblClickAction::None => "null".into(),
    }
}

#[derive(Serialize)]
pub struct ComponentCursorDto {
    pub svg: String,
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Serialize)]
pub struct CreatedComponentDto {
    pub stem: String,
    pub key: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct UnresolvedComponentDto {
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserLibBlob {
    pub stem: String,
    pub title: String,
    pub fcl: String,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ExportSvgOpts {
    #[serde(default)]
    pub margin_lu: f32,
    #[serde(default)]
    pub bw: bool,
    #[serde(default)]
    pub layers: Vec<ExportLayerOpt>,
}

impl ExportSvgOpts {
    pub fn overlays(&self) -> Vec<fidorust_core::ExportLayerOverlay> {
        self.layers
            .iter()
            .map(|o| fidorust_core::ExportLayerOverlay {
                show: o.show,
                invert: o.invert,
                color: o.color,
            })
            .collect()
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ExportLayerOpt {
    pub show: bool,
    #[serde(default)]
    pub invert: bool,
    #[serde(default)]
    pub color: Option<[u8; 4]>,
}
