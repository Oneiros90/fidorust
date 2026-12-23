//! SVG output: native shapes for the file export, the [`Scene`](crate::Scene) for the previews of
//! components.

mod export;
mod preview;

pub use export::export_svg;
pub use preview::{cursor_svg, thumb_svg, CursorSvg};
