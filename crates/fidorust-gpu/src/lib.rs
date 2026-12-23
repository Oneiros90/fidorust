//! From an [`Editor`](fidorust_core::Editor) to pixels: tessellation, WebGL renderer, SVG and fonts.
//!
//! The core knows nothing about this crate, not even to hit-test the characters of a text:
//! [`font::install_hit_hooks`] gives it their outlines at run time.

mod draft;
pub mod font;
mod label_lines;
mod pane;
mod primitives;
#[cfg(target_arch = "wasm32")]
pub mod renderer;
mod ruler;
mod scene;
mod shapes;
mod svg;
pub mod theme;

pub use pane::tessellate_pane;
pub use primitives::tessellate_primitives;
pub use scene::{
    CircleInstance, FillVertex, Frame, LayerEnd, LineInstance, Marquee, PadHole, Scene,
};
pub use svg::{cursor_svg, export_svg, thumb_svg, CursorSvg};
