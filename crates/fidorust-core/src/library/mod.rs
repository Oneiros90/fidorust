//! FidoCAD libraries (`.fcl`): what is in them, and the components a drawing takes from them.

mod embed;
mod expand;
mod merge;
mod missing;
mod model;
mod nesting;
mod renames;
mod set;
mod tree;

pub use embed::{embed_user_components, placed_names};
pub use expand::{
    artwork, expand_component, expand_primitive, expanded_aabb, max_used_layer_index,
    unresolved_components,
};
pub(crate) use expand::{explode_components, explode_where, labelled_parts};
pub use missing::MissingComponents;
pub use model::{ComponentDef, Library, LibraryKind};
pub(crate) use nesting::Nesting;
pub use renames::Renames;
pub use set::LibrarySet;
pub use tree::{LibCategory, LibComponentItem, LibTreeNode};

pub const PROJECT_STEM: &str = "project";
const STDLIB_STEM: &str = "stdlib";

/// Name of a component in `MC` lines. Those of the standard library have no prefix.
pub fn component_full_name(stem: &str, key: &str) -> String {
    if stem == STDLIB_STEM {
        key.to_string()
    } else {
        format!("{stem}.{key}")
    }
}

/// Section names are written as `{name}` lines.
pub fn sanitize_section_name(raw: &str) -> String {
    raw.replace(|c: char| matches!(c, '{' | '}') || c.is_control(), "")
        .trim()
        .to_string()
}
