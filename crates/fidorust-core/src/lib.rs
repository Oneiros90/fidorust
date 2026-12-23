//! FidoRust core: FidoCAD 0.96 document model, .fcd/.fcl I/O, libraries, hit-testing, undo.

pub mod consts;
pub mod document;
pub mod editor;
pub mod ext;
pub mod fcd;
pub mod geom;
pub mod hit;
pub mod labels;
pub mod layers;
pub mod library;
mod naming;
pub mod primitive;
pub mod properties;
mod reorder;

pub use document::{
    default_sheet_name, Document, GridSettings, PadDefaults, PrimitiveDefaults, ShapeDefaults,
    Sheet, TextDefaults, DEFAULT_SHEET_NAME,
};
pub use editor::{
    CanvasPalette, CanvasTheme, DblClickAction, Editor, EditorError, LabelLine, OverlayStroke,
    OverlayTint, SameTarget, TextEditSession, Tool, ViewOverlay,
};
pub use fcd::{
    parse_document, parse_document_with_project_library, parse_library, serialize_document,
    ParseError,
};
pub use geom::{Aabb, Point, Transform, WorldPos};
pub use layers::{ExportLayerOverlay, LayerId, LayerSet, MAX_LAYERS};
pub use library::{ComponentDef, Library, LibraryKind, LibrarySet, PROJECT_STEM};
pub use primitive::{
    Bezier, ComponentRef, Connection, Ellipse, Line, PadAccess, PadStyle, PcbBoard, PcbPad,
    PcbTrack, Pin, Poly, Primitive, Rect, Text, TextLayout, DEFAULT_FONT,
};
pub use properties::{PropFormField, PropPatch};

/// Insertion origin in component definition space (FidoCAD `MC` local origin).
pub const COMPONENT_ORIGIN: Point = Point { x: 100, y: 100 };
