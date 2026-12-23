//! Grid and snap of a sheet, and the drawing defaults of a project.

use crate::consts::{
    DEFAULT_PAD_DX, DEFAULT_PAD_DY, DEFAULT_PAD_HOLE, DEFAULT_STROKE_HUNDREDTHS, DEFAULT_TEXT_SX,
    DEFAULT_TEXT_SY, DEFAULT_TRACK_WIDTH, GRID_PITCH, SNAP_PITCH, STROKE_HUNDREDTHS, TEXT_SIZE,
};
use crate::primitive::{PadStyle, Primitive, DEFAULT_FONT};
use serde::{Deserialize, Serialize};

/// Grid and snap of one sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GridSettings {
    pub grid: i32,
    pub grid_y: i32,
    pub snap: i32,
    pub snap_y: i32,
    pub show_grid: bool,
    pub snap_enable: bool,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            grid: 5,
            grid_y: 5,
            snap: 5,
            snap_y: 5,
            show_grid: true,
            snap_enable: true,
        }
    }
}

impl GridSettings {
    pub fn clamped(self) -> Self {
        Self {
            grid: GRID_PITCH.clamp(self.grid),
            grid_y: GRID_PITCH.clamp(self.grid_y),
            snap: SNAP_PITCH.clamp(self.snap),
            snap_y: SNAP_PITCH.clamp(self.snap_y),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeDefaults {
    pub stroke_hundredths: i32,
    pub filled: bool,
}

impl Default for ShapeDefaults {
    fn default() -> Self {
        Self {
            stroke_hundredths: DEFAULT_STROKE_HUNDREDTHS,
            filled: false,
        }
    }
}

impl ShapeDefaults {
    fn clamped(self) -> Self {
        Self {
            stroke_hundredths: STROKE_HUNDREDTHS.clamp(self.stroke_hundredths),
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextDefaults {
    pub sy: i32,
    pub sx: i32,
    pub style: u32,
    pub font: String,
}

impl Default for TextDefaults {
    fn default() -> Self {
        Self {
            sy: DEFAULT_TEXT_SY,
            sx: DEFAULT_TEXT_SX,
            style: 0,
            font: DEFAULT_FONT.into(),
        }
    }
}

impl TextDefaults {
    fn clamped(mut self) -> Self {
        self.sy = TEXT_SIZE.clamp(self.sy);
        self.sx = TEXT_SIZE.clamp(self.sx);
        if self.font.trim().is_empty() {
            self.font = DEFAULT_FONT.into();
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadDefaults {
    pub dx: i32,
    pub dy: i32,
    pub hole: i32,
    pub style: PadStyle,
}

impl Default for PadDefaults {
    fn default() -> Self {
        Self {
            dx: DEFAULT_PAD_DX,
            dy: DEFAULT_PAD_DY,
            hole: DEFAULT_PAD_HOLE,
            style: PadStyle::Oval,
        }
    }
}

impl PadDefaults {
    fn clamped(self) -> Self {
        Self {
            dx: self.dx.max(1),
            dy: self.dy.max(1),
            hole: self.hole.max(0),
            ..self
        }
    }
}

/// What each drawing tool starts from, stored as `PD` lines.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrimitiveDefaults {
    pub line_stroke_hundredths: i32,
    pub bezier_stroke_hundredths: i32,
    pub rect: ShapeDefaults,
    /// PCB board outline. Missing in older project JSON.
    #[serde(default)]
    pub board: ShapeDefaults,
    pub ellipse: ShapeDefaults,
    pub poly: ShapeDefaults,
    pub text: TextDefaults,
    pub track_width: i32,
    pub pad: PadDefaults,
}

impl Default for PrimitiveDefaults {
    fn default() -> Self {
        Self {
            line_stroke_hundredths: DEFAULT_STROKE_HUNDREDTHS,
            bezier_stroke_hundredths: DEFAULT_STROKE_HUNDREDTHS,
            rect: ShapeDefaults::default(),
            board: ShapeDefaults::default(),
            ellipse: ShapeDefaults::default(),
            poly: ShapeDefaults::default(),
            text: TextDefaults::default(),
            track_width: DEFAULT_TRACK_WIDTH,
            pad: PadDefaults::default(),
        }
    }
}

impl PrimitiveDefaults {
    pub fn clamped(self) -> Self {
        Self {
            line_stroke_hundredths: STROKE_HUNDREDTHS.clamp(self.line_stroke_hundredths),
            bezier_stroke_hundredths: STROKE_HUNDREDTHS.clamp(self.bezier_stroke_hundredths),
            rect: self.rect.clamped(),
            board: self.board.clamped(),
            ellipse: self.ellipse.clamped(),
            poly: self.poly.clamped(),
            text: self.text.clamped(),
            track_width: self.track_width.max(1),
            pad: self.pad.clamped(),
        }
    }

    /// Before `PD` lines, one stroke and one fill flag served every tool.
    pub(crate) fn seed_from_legacy_ps(&mut self, shape: ShapeDefaults) {
        self.line_stroke_hundredths = shape.stroke_hundredths;
        self.bezier_stroke_hundredths = shape.stroke_hundredths;
        for slot in [
            &mut self.rect,
            &mut self.board,
            &mut self.ellipse,
            &mut self.poly,
        ] {
            *slot = shape;
        }
    }

    /// Stroke of `p` in LU. What has no stroke of its own is drawn as a line.
    pub fn stroke_width_for(&self, p: &Primitive) -> f32 {
        let hundredths = match p {
            Primitive::Bezier(_) => self.bezier_stroke_hundredths,
            Primitive::Rect(_) => self.rect.stroke_hundredths,
            Primitive::PcbBoard(_) => self.board.stroke_hundredths,
            Primitive::Ellipse(_) => self.ellipse.stroke_hundredths,
            Primitive::Poly(_) => self.poly.stroke_hundredths,
            _ => self.line_stroke_hundredths,
        };
        hundredths as f32 / 100.0
    }

    /// Stroke of a line in LU.
    pub fn line_stroke_width(&self) -> f32 {
        self.line_stroke_hundredths as f32 / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_within_their_limits() {
        let defaults = PrimitiveDefaults::default();
        assert_eq!(defaults.clone().clamped(), defaults);
        assert_eq!(GridSettings::default().clamped(), GridSettings::default());
    }

    #[test]
    fn values_out_of_range_are_clamped() {
        let mut d = PrimitiveDefaults {
            line_stroke_hundredths: 0,
            track_width: -3,
            ..PrimitiveDefaults::default()
        };
        d.rect.stroke_hundredths = 9999;
        d.pad.dx = 0;
        d.pad.hole = -1;
        d.text.sy = 1000;
        d.text.font = "  ".into();
        let d = d.clamped();
        assert_eq!(d.line_stroke_hundredths, 1);
        assert_eq!(d.rect.stroke_hundredths, 2000);
        assert_eq!((d.track_width, d.pad.dx, d.pad.hole), (1, 1, 0));
        assert_eq!((d.text.sy, d.text.font.as_str()), (100, DEFAULT_FONT));
    }
}
