//! Named limits shared by the file format, hit-testing, and the editor.

/// Inclusive range of an integer setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub min: i32,
    pub max: i32,
}

impl Limits {
    pub const fn new(min: i32, max: i32) -> Self {
        Self { min, max }
    }

    pub fn clamp(self, v: i32) -> i32 {
        v.clamp(self.min, self.max)
    }
}

/// Wheel, pinch and zoom-tool lower bound.
pub const ZOOM_MIN: f32 = 0.4;
/// Wheel, pinch and zoom-tool upper bound.
pub const ZOOM_MAX_WHEEL: f32 = 40.0;
/// `fit_view` upper bound (intentionally tighter than wheel zoom).
pub const ZOOM_MAX_FIT: f32 = 20.0;
/// Zoom of an empty sheet.
pub const ZOOM_DEFAULT: f32 = 4.0;
/// Zoom-tool click multiplier.
pub const ZOOM_TOOL_FACTOR: f32 = 1.3;
/// Mouse-wheel zoom step.
pub const WHEEL_ZOOM_FACTOR: f32 = 1.12;
/// Default / empty-document pan and `fit_view` margin in canvas pixels.
pub const FIT_MARGIN: f32 = 40.0;
/// Canvas size to fit to before the real one is known.
pub const DEFAULT_CANVAS: (f32, f32) = (800.0, 600.0);
/// Undo stack cap (oldest snapshot dropped).
pub const UNDO_CAP: usize = 64;
/// Extra world units around the viewport AABB when culling.
pub const VIEW_CULL_MARGIN: i32 = 50;
/// Extra expand on primitive AABB when testing viewport intersection.
pub const AABB_CULL_EXPAND: i32 = 30;
/// Components inside each other that are drawn. Far more than any drawing has.
pub const COMPONENT_MAX_DEPTH: usize = 32;
/// Default `TY` font size inserted by the Text tool (a `TE` line is always 5 by 3).
pub const DEFAULT_TEXT_SY: i32 = 4;
pub const DEFAULT_TEXT_SX: i32 = 3;
/// Character size of the text defaults.
pub const TEXT_SIZE: Limits = Limits::new(1, 100);
/// Character size in the properties dialog.
pub const FONT_SIZE: Limits = Limits::new(2, 100);
/// Degrees.
pub const TEXT_ANGLE: Limits = Limits::new(0, 359);
/// Space between an object and the label created for it, in LU.
pub const LABEL_GAP: i32 = 3;
/// Default schematic stroke in hundredths of LU (`25` = 0.25 LU).
pub const DEFAULT_STROKE_HUNDREDTHS: i32 = 25;
pub const STROKE_HUNDREDTHS: Limits = Limits::new(1, 2000);
/// Grid pitch (original FidoCAD `m_xgrid` / `m_ygrid`).
pub const GRID_PITCH: Limits = Limits::new(1, 40);
/// Snap pitch (original FidoCAD `m_xsnap` / `m_ysnap`).
pub const SNAP_PITCH: Limits = Limits::new(1, 20);
/// PCB track width in the properties dialog.
pub const TRACK_WIDTH: Limits = Limits::new(1, 100);
/// Pad sides and hole in the properties dialog.
pub const PAD_SIZE: Limits = Limits::new(2, 100);
/// PCB track width and pad size for new objects.
pub const DEFAULT_TRACK_WIDTH: i32 = 4;
pub const DEFAULT_PAD_DX: i32 = 18;
pub const DEFAULT_PAD_DY: i32 = 18;
pub const DEFAULT_PAD_HOLE: i32 = 8;
/// Selection-handle radius in canvas pixels (screen-space, independent of zoom).
pub const HANDLE_RADIUS_PX: f32 = 6.0;
/// Click/hover slop around drawn geometry, in canvas pixels.
pub const HIT_TOLERANCE_PX: f64 = 6.0;
/// Drawn connection-dot radius in LU (matches tessellation).
pub const CONNECTION_RADIUS: f64 = 1.0;
/// Drawn pin-dot radius in LU: half a connection dot.
pub const PIN_RADIUS: f64 = CONNECTION_RADIUS / 2.0;
/// Unexpanded-component origin hit radius² (fallback when children miss).
pub const COMPONENT_HIT_R2: f64 = 64.0;
