//! Colours of the canvas.

use fidorust_core::{CanvasPalette, CanvasTheme};

/// Components from 0 to 1.
pub type Rgba = [f32; 4];
type Rgb = [f32; 3];

/// Dashed line between a label and what it names; readable on every canvas.
pub(crate) const LABEL_LINE: Rgba = [0.90, 0.13, 0.13, 1.0];

/// How much white is mixed into the colour of what is under the pointer.
const HOVER_WHITE: f32 = 0.15;

const ORANGE: Rgb = [0.85, 0.42, 0.22];
/// `#3b8eea`
const BLUE: Rgb = [59.0 / 255.0, 142.0 / 255.0, 234.0 / 255.0];

#[derive(Debug, PartialEq)]
pub struct Theme {
    pub canvas: CanvasPalette,
    /// What is being drawn, and the selection rectangle.
    pub preview: Rgb,
    /// Rulers. The same as `--accent` in the UI.
    pub accent: Rgb,
}

impl Theme {
    const LIGHT: Self = Self {
        canvas: CanvasPalette {
            bg: [0.97, 0.95, 0.92],
            grid: [0.78, 0.72, 0.66],
            selection: ORANGE,
        },
        preview: [0.72, 0.42, 0.22],
        // #b56a3c
        accent: [181.0 / 255.0, 106.0 / 255.0, 60.0 / 255.0],
    };
    const DARK: Self = Self {
        canvas: CanvasPalette {
            bg: [0.10, 0.09, 0.08],
            grid: [0.32, 0.26, 0.22],
            selection: ORANGE,
        },
        preview: [0.85, 0.55, 0.32],
        // #d4a07a
        accent: [212.0 / 255.0, 160.0 / 255.0, 122.0 / 255.0],
    };
    const WHITE: Self = Self {
        canvas: CanvasPalette {
            bg: [1.0, 1.0, 1.0],
            grid: [0.80, 0.80, 0.80],
            selection: BLUE,
        },
        preview: [90.0 / 255.0, 163.0 / 255.0, 235.0 / 255.0],
        accent: BLUE,
    };

    pub const fn of(theme: CanvasTheme) -> &'static Self {
        match theme {
            CanvasTheme::Light => &Self::LIGHT,
            CanvasTheme::Dark => &Self::DARK,
            CanvasTheme::White => &Self::WHITE,
        }
    }
}

pub fn opaque([r, g, b]: Rgb) -> Rgba {
    [r, g, b, 1.0]
}

pub fn from_u8(color: [u8; 4]) -> Rgba {
    color.map(|v| f32::from(v) / 255.0)
}

/// Colour of something under the pointer.
pub fn hovered([r, g, b, a]: Rgba) -> Rgba {
    let [r, g, b] = [r, g, b].map(|v| v + (1.0 - v) * HOVER_WHITE);
    [r, g, b, a]
}

pub fn css_color([r, g, b, a]: Rgba) -> String {
    let [r, g, b] = [r, g, b].map(|v| (v * 255.0).round() as u8);
    if a >= 0.999 {
        format!("rgb({r},{g},{b})")
    } else {
        format!("rgba({r},{g},{b},{})", (a * 1000.0).round() / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_colors_have_an_alpha_only_when_it_matters() {
        assert_eq!(css_color(from_u8([0, 128, 255, 255])), "rgb(0,128,255)");
        assert_eq!(css_color(from_u8([1, 2, 3, 128])), "rgba(1,2,3,0.502)");
        assert_eq!(css_color([-1.0, 2.0, 0.5, 0.0]), "rgba(0,255,128,0)");
    }

    #[test]
    fn hovering_lightens_without_touching_the_alpha() {
        assert_eq!(hovered([1.0, 0.0, 0.5, 0.25]), [1.0, 0.15, 0.575, 0.25]);
    }

    #[test]
    fn the_white_canvas_is_white() {
        assert_eq!(Theme::of(CanvasTheme::White).canvas.bg, [1.0; 3]);
    }
}
