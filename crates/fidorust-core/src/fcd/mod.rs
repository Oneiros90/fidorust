//! FidoCAD 0.96 text codec (`.fcd` / `.fcl`).

mod parse;
mod serialize;
mod tokens;

pub use parse::{
    apply_pd_line, builtin_libraries, decode_bytes, parse_cn_line, parse_document,
    parse_document_with_project_library, parse_fidosheet_header, parse_ld_line, parse_library,
    parse_library_set, parse_lk_line, parse_nm_line, parse_primitive_line, parse_ps_line,
    ParseError,
};
pub use serialize::{
    serialize_clipboard, serialize_document, serialize_document_with_policy, serialize_layer,
    serialize_library, serialize_primitive, serialize_primitive_defaults,
    serialize_project_settings, SaveLibraryPolicy,
};
