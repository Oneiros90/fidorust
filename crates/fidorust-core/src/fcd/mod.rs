//! FidoCAD 0.96 text codec (`.fcd` / `.fcl`). Every module both reads and writes its lines.

mod document;
mod header;
mod library;
mod primitives;
mod settings;
mod tokens;

pub use document::{parse_document, parse_document_with_project_library, serialize_document};
pub use library::{builtin_libraries, parse_library, serialize_library};
pub use primitives::{parse_primitive_line, serialize_clipboard, serialize_primitive};

use encoding_rs::WINDOWS_1252;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("empty input")]
    Empty,
    #[error("invalid library header")]
    BadLibrary,
}

/// Decode bytes as UTF-8 if valid, otherwise CP-1252 (Windows FidoCAD).
pub fn decode_bytes(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}
