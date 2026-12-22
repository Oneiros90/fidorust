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
pub mod primitive;
pub mod properties;

pub use document::{
    default_sheet_name, sheet_copy_name, Document, PadDefaults, PadLink, PrimitiveDefaults,
    ProjectSettings, ShapeDefaults, Sheet, TextDefaults, DEFAULT_SHEET_NAME,
};
pub use editor::{
    CanvasPalette, CanvasTheme, DblClickAction, Editor, EditorError, LabelLine, OverlayMarker,
    OverlayPad, OverlayStroke, OverlayTint, PaneState, SameTarget, TextEditSession, Tool,
    ViewOverlay,
};
pub use fcd::{
    parse_document, parse_document_with_project_library, parse_library, serialize_document,
    serialize_document_with_policy, ParseError, SaveLibraryPolicy,
};
pub use geom::{Aabb, Point, Transform};
pub use layers::{ExportLayerOverlay, LayerId, LayerSet, MAX_LAYERS, MICRON_PER_LU};
pub use library::{ComponentDef, Library, LibraryKind, LibrarySet, LOCAL_STEM, PROJECT_STEM};
pub use primitive::{
    Bezier, ComponentRef, Connection, Ellipse, Line, PadAccess, PadStyle, PcbBoard, PcbPad,
    PcbTrack, Pin, Poly, Primitive, Rect, Text, TextLayout, TextStyle, DEFAULT_FONT,
};
pub use properties::{PropFormField, PropPatch};

/// Compatibility path used by tests and sibling crates (`fidorust_core::parse::…`).
pub use fcd as parse;
/// Compatibility path used by tests and sibling crates (`fidorust_core::serialize::…`).
pub use fcd as serialize;

/// Insertion origin in component definition space (FidoCAD `MC` local origin).
pub const COMPONENT_ORIGIN: Point = Point { x: 100, y: 100 };
