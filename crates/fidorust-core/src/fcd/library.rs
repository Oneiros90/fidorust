//! Libraries: `.fcl` files, and the `[FIDOLIB project]` section at the end of a drawing.

use super::header::{bracketed, find_header, push_header, section_lines};
use super::primitives::{push_primitives, PrimitiveReader};
use super::tokens::EOL;
use super::{decode_bytes, ParseError};
use crate::labels::compact_label_ids;
use crate::library::{ComponentDef, Library, LibraryKind, LibrarySet};

pub fn parse_library(text: &str) -> Result<Library, ParseError> {
    let header = find_header(text, 0)
        .filter(|h| h.is_library)
        .ok_or(ParseError::BadLibrary)?;
    let mut lib = Library {
        name: header.title.to_string(),
        ..Library::default()
    };
    let mut section = String::new();
    let mut in_component = false;
    let mut reader = PrimitiveReader::default();
    for line in section_lines(&text[header.end..]) {
        if line.starts_with('{') && line.ends_with('}') {
            in_component = false;
            section = line.trim_matches(['{', '}']).to_string();
            if !section.is_empty() && !lib.sections.contains(&section) {
                lib.sections.push(section.clone());
            }
        } else if let Some(title) = bracketed(line).map(str::trim) {
            in_component = true;
            let (key, name) = title
                .split_once(char::is_whitespace)
                .unwrap_or((title, title));
            lib.components.push(ComponentDef {
                key: key.to_string(),
                name: name.trim().to_string(),
                category: section.clone(),
                primitives: Vec::new(),
            });
        } else if let Some(def) = lib.components.last_mut().filter(|_| in_component) {
            reader.read(line, &mut def.primitives);
        }
    }
    lib.components.retain(|def| !def.key.is_empty());
    for def in &mut lib.components {
        compact_label_ids(&mut def.primitives);
    }
    Ok(lib)
}

pub fn serialize_library(lib: &Library) -> String {
    let title = if lib.kind == LibraryKind::Project || lib.name.is_empty() {
        &lib.file_stem
    } else {
        &lib.name
    };
    let mut out = String::new();
    push_header(&mut out, "FIDOLIB", title);
    // A component belongs to the last `{section}` line above it: loose ones come first.
    push_components(&mut out, lib, "");
    for section in lib.section_names() {
        out.push_str(&format!("{{{section}}}{EOL}"));
        push_components(&mut out, lib, section);
    }
    out
}

fn push_components(out: &mut String, lib: &Library, section: &str) {
    for def in lib.components_in(section) {
        out.push_str(&format!("[{} {}]{EOL}", def.key, def.name));
        push_primitives(out, &def.primitives);
    }
}

/// The libraries every project starts from, and an empty project library.
pub fn builtin_libraries() -> LibrarySet {
    let files: [(&str, &[u8]); 3] = [
        ("stdlib", include_bytes!("../../libraries/stdlib.fcl")),
        ("PCB", include_bytes!("../../libraries/PCB.fcl")),
        ("lib1", include_bytes!("../../libraries/lib1.fcl")),
    ];
    let mut set = LibrarySet::new();
    for (stem, bytes) in files {
        let mut lib = parse_library(&decode_bytes(bytes)).expect("built-in library");
        lib.file_stem = stem.to_string();
        lib.standard = stem != "lib1";
        set.add(lib);
    }
    set.ensure_project();
    set
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::MissingComponents;

    #[test]
    fn components_belong_to_the_section_above() {
        let text = "[FIDOLIB My lib]\n[A1 Loose part]\nLI 0 0 1 1\n{Relays}\nLI 9 9 9 9\n\
                    [K1]\nPN 0 0\nLB 4\nTY 0 0 4 3 0 0 0 * K1\nLB 4\n{Empty}\n[ ]\nPN 1 1\n";
        let lib = parse_library(text).unwrap();
        assert_eq!(lib.name, "My lib");
        assert_eq!(lib.sections, ["Relays", "Empty"]);
        let summary: Vec<_> = lib
            .components
            .iter()
            .map(|c| {
                let (key, name) = (c.key.as_str(), c.name.as_str());
                (key, name, c.category.as_str(), c.primitives.len())
            })
            .collect();
        assert_eq!(
            summary,
            [("A1", "Loose part", "", 1), ("K1", "K1", "Relays", 2)]
        );
        assert_eq!(lib.components[1].primitives[0].label_id(), Some(1));
    }

    #[test]
    fn names_can_have_brackets() {
        let mut lib = Library::empty_user("mine", "Mine");
        lib.components = ["Relay [5V]", "[NC]", "a]b"]
            .into_iter()
            .map(|name| ComponentDef {
                key: lib.next_key(&MissingComponents::default()),
                name: name.into(),
                category: String::new(),
                primitives: Vec::new(),
            })
            .collect();
        let read = parse_library(&serialize_library(&lib)).unwrap();
        assert_eq!(read.components, lib.components);
    }

    #[test]
    fn a_drawing_is_not_a_library() {
        assert!(parse_library("[FIDOCAD]\nLI 0 0 1 1").is_err());
        assert!(parse_library("").is_err());
    }

    #[test]
    fn unknown_lines_are_ignored() {
        let lib = parse_library("[FIDOLIB x]\n[A1 a]\nDS note\n€\nLI 0 0 1 1").unwrap();
        assert_eq!(lib.components[0].primitives.len(), 1);
    }
}
