//! Interactive editor: view, history, tools, layers, and text edit.

mod components;
mod draft;
mod dragging;
mod history;
mod label_edit;
mod layers;
mod panes;
mod pointer;
mod properties;
mod selection;
mod settings;
mod sheets;
mod text_edit;
mod tools;
mod view;
mod view_overlay;

pub use label_edit::LabelLine;
pub use selection::SameTarget;
pub use tools::{DblClickAction, EditorError, TextEditSession, Tool};
pub use view_overlay::{CanvasPalette, OverlayStroke, OverlayTint, ViewOverlay};

use crate::consts::DEFAULT_CANVAS;
use crate::document::Document;
use crate::fcd::{parse_document_with_project_library, ParseError};
use crate::geom::Point;
use crate::layers::LayerId;
use crate::library::LibrarySet;

use components::ComponentEditSession;
use draft::Draft;
use dragging::Drag;
use history::{History, SheetSnap};
use label_edit::NewLabel;
use panes::Panes;

/// Screen chrome only: overlay colours. Not saved with the document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CanvasTheme {
    #[default]
    Light,
    Dark,
    White,
}

impl CanvasTheme {
    pub fn parse(id: &str) -> Self {
        match id {
            "dark" => Self::Dark,
            "white" => Self::White,
            _ => Self::Light,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Editor {
    /// Dereferences to the sheet of the pane in focus.
    doc: Document,
    libs: LibrarySet,
    /// Changes with every change to `libs`.
    libs_rev: u32,
    history: History,
    /// The sheet before the drag in progress; becomes an undo step at its end, if it changed.
    drag_checkpoint: Option<SheetSnap>,
    /// Layer whose colour was the last thing to change.
    layer_color_edit: Option<usize>,
    /// Set while a component definition takes the place of the project.
    component_edit: Option<ComponentEditSession>,

    tool: Tool,
    layer: LayerId,
    draft: Option<Draft>,
    drag: Option<Drag>,
    pending_component: Option<String>,
    pending_rotations: u8,
    pending_text: String,

    /// Text being edited in place.
    editing_text: Option<usize>,
    /// What `editing_text` says so far, drawn instead of its text until the edit ends.
    typed_text: Option<String>,
    /// Set while `editing_text` is a label that did not exist before.
    new_label: Option<NewLabel>,

    view: Panes,
    canvas_theme: CanvasTheme,
    /// Snap as if the pitch were 1, whatever the sheet says (Alt held).
    snap_bypass: bool,
    /// Lines from every label to its object (Alt held).
    show_label_lines: bool,
    ruler_segments: Vec<(Point, Point)>,
    /// One slot per pane.
    view_overlay: [Option<ViewOverlay>; 2],
    locale: String,
}

impl Editor {
    pub fn new(mut libs: LibrarySet) -> Self {
        libs.ensure_project();
        Self {
            doc: Document::default(),
            libs,
            libs_rev: 0,
            history: History::default(),
            drag_checkpoint: None,
            layer_color_edit: None,
            component_edit: None,
            tool: Tool::Select,
            layer: LayerId(0),
            draft: None,
            drag: None,
            pending_component: None,
            pending_rotations: 0,
            pending_text: "TEXT".into(),
            editing_text: None,
            typed_text: None,
            new_label: None,
            view: Panes::default(),
            canvas_theme: CanvasTheme::Light,
            snap_bypass: false,
            show_label_lines: false,
            ruler_segments: Vec::new(),
            view_overlay: [None, None],
            locale: "it".into(),
        }
    }

    /// Open a drawing in place of the one there is.
    pub fn load_text(&mut self, text: &str) -> Result<(), ParseError> {
        let (doc, project) = parse_document_with_project_library(text)?;
        self.doc = doc;
        self.set_project_library(project);
        if self.doc.inferred_layers {
            self.doc.cover_used_layers(&self.libs);
        }
        self.component_edit = None;
        self.view.reset();
        self.editing_text = None;
        self.new_label = None;
        self.drag = None;
        self.draft = None;
        self.clear_history();
        self.ruler_segments.clear();
        self.clamp_current_layer();
        self.fit_view(DEFAULT_CANVAS.0, DEFAULT_CANVAS.1);
        Ok(())
    }

    pub fn doc(&self) -> &Document {
        &self.doc
    }

    pub fn doc_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    pub fn libs(&self) -> &LibrarySet {
        &self.libs
    }

    pub fn libs_rev(&self) -> u32 {
        self.libs_rev
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.cancel_draft();
        if tool != Tool::Component {
            self.pending_component = None;
        }
    }

    pub fn canvas_theme(&self) -> CanvasTheme {
        self.canvas_theme
    }

    pub fn set_canvas_theme(&mut self, theme: CanvasTheme) {
        self.canvas_theme = theme;
    }
}
