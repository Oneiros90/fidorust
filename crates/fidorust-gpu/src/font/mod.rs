//! Bundled Courier Prime plus the monospace fonts registered at run time.

mod glyphs;
mod registry;
#[cfg(not(target_arch = "wasm32"))]
mod system;

pub(crate) use glyphs::for_each_glyph;
pub use glyphs::install_hit_hooks;
pub use registry::{font_file_bytes, register_font, registered_families};
#[cfg(not(target_arch = "wasm32"))]
pub use system::load_system_monospace;
