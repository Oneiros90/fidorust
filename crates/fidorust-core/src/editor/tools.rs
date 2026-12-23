//! Drawing tools and what the editor answers to a double-click.

use serde::Serialize;
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Line,
    Rect,
    Ellipse,
    Poly,
    Bezier,
    Text,
    Pin,
    Connection,
    PcbTrack,
    PcbPad,
    PcbBoard,
    Component,
    Zoom,
    Pan,
    Ruler,
}

impl Tool {
    const ALL: [Self; 16] = [
        Self::Select,
        Self::Line,
        Self::Rect,
        Self::Ellipse,
        Self::Poly,
        Self::Bezier,
        Self::Text,
        Self::Pin,
        Self::Connection,
        Self::PcbTrack,
        Self::PcbPad,
        Self::PcbBoard,
        Self::Component,
        Self::Zoom,
        Self::Pan,
        Self::Ruler,
    ];

    /// The Select tool when there is no such one.
    pub fn from_id(id: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|tool| tool.id() == id)
            .unwrap_or(Self::Select)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Line => "line",
            Self::Rect => "rect",
            Self::Ellipse => "ellipse",
            Self::Poly => "poly",
            Self::Bezier => "bezier",
            Self::Text => "text",
            Self::Pin => "pin",
            Self::Connection => "connection",
            Self::PcbTrack => "pcb-track",
            Self::PcbPad => "pcb-pad",
            Self::PcbBoard => "pcb-board",
            Self::Component => "component",
            Self::Zoom => "zoom",
            Self::Pan => "pan",
            Self::Ruler => "ruler",
        }
    }
}

#[derive(Debug, Error)]
pub enum EditorError {
    #[error(transparent)]
    Parse(#[from] crate::fcd::ParseError),
    #[error("cannot import while editing a component")]
    EditingComponent,
}

/// Result of a canvas double-click.
#[derive(Clone, Debug, PartialEq)]
pub enum DblClickAction {
    None,
    TextEdit(TextEditSession),
    OpenProperties,
}

/// Layout of a text primitive for an in-scene editor overlay.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TextEditSession {
    pub index: usize,
    pub text: String,
    pub wx: i32,
    pub wy: i32,
    pub sx: i32,
    pub sy: i32,
    pub angle: i32,
    pub style: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_roundtrip() {
        for tool in Tool::ALL {
            assert_eq!(Tool::from_id(tool.id()), tool);
        }
        assert_eq!(Tool::from_id("macro"), Tool::Select);
    }
}
