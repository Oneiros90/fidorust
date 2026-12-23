//! Drawings: `.fcd` files. Unknown lines are skipped, and counted as warnings.

use super::header::{
    find_header, is_pcb_ext_header, parse_sheet_header, push_header, section_lines,
};
use super::library::{parse_library, serialize_library};
use super::primitives::{push_primitives, PrimitiveReader};
use super::settings::{
    apply_pd_line, parse_cn_line, parse_ld_line, parse_ps_line, push_cn_line, push_ld_line,
    push_pd_lines, push_ps_line,
};
use super::tokens::{has_prefix, EOL};
use super::ParseError;
use crate::document::{Document, GridSettings, Sheet, DEFAULT_SHEET_NAME};
use crate::labels::compact_label_ids;
use crate::layers::{standard_layer_name, LayerInfo, LayerSet};
use crate::library::{Library, LibrarySet};

pub fn parse_document(text: &str) -> Result<Document, ParseError> {
    parse_document_with_project_library(text).map(|(doc, _)| doc)
}

/// The drawing, and the project library saved with it.
pub fn parse_document_with_project_library(
    text: &str,
) -> Result<(Document, Option<Library>), ParseError> {
    if text.trim().is_empty() {
        return Err(ParseError::Empty);
    }
    let header = find_header(text, 0);
    if header.as_ref().is_some_and(|h| h.is_library) {
        return Err(ParseError::BadLibrary);
    }
    // Without a header, the whole text is a drawing.
    let (title, start) = header.map_or(("", 0), |h| (h.title, h.end));
    let library_at = find_header(text, start)
        .filter(|h| h.is_library)
        .map(|h| h.start);
    let project = library_at
        .and_then(|at| parse_library(&text[at..]).ok())
        .map(Library::into_project);

    let mut reader = DocumentReader::default();
    reader.doc.title = title.to_string();
    for line in section_lines(&text[start..library_at.unwrap_or(text.len())]) {
        reader.read(line);
    }
    Ok((reader.finish(project.as_ref()), project))
}

/// Lines of FidoCadJ (`FCJ`, `FJC`, `CV`, `CP`), comments and stray brackets.
fn is_ignored(line: &str) -> bool {
    const FIDOCADJ: [&str; 6] = ["FCJ", "FJC", "CV ", "CV\t", "CP ", "CP\t"];
    line.starts_with(['[', '{', '*']) || FIDOCADJ.iter().any(|prefix| has_prefix(line, prefix))
}

const HAS_A_SHEET: &str = "a document has at least one sheet";

#[derive(Default)]
struct DocumentReader {
    doc: Document,
    layers: Vec<LayerInfo>,
    primitives: PrimitiveReader,
    /// The current sheet comes from a `[FIDOSHEET]` line.
    in_named_sheet: bool,
    in_pcb_ext: bool,
    saw_ps: bool,
    saw_pd: bool,
}

impl DocumentReader {
    fn sheet(&mut self) -> &mut Sheet {
        self.doc.sheets.last_mut().expect(HAS_A_SHEET)
    }

    fn read(&mut self, line: &str) {
        self.in_pcb_ext &= !line.starts_with('[');
        if self.in_pcb_ext {
            self.doc.pcb_ext_lines.push(line.to_string());
        } else if !self.read_setting(line) {
            let sheet = self.doc.sheets.last_mut().expect(HAS_A_SHEET);
            if !self.primitives.read(line, &mut sheet.primitives) {
                self.doc.warnings += 1;
            }
            return;
        }
        self.primitives.interrupt();
    }

    /// Anything but a primitive. False when `line` is none of the known ones.
    fn read_setting(&mut self, line: &str) -> bool {
        if let Some(name) = parse_sheet_header(line) {
            self.open_sheet(name);
        } else if is_pcb_ext_header(line) {
            self.in_pcb_ext = true;
        } else if is_ignored(line) {
            // Nothing to keep.
        } else if let Some(layer) = parse_ld_line(line) {
            self.layers.push(layer);
        } else if let Some(names) = parse_cn_line(line) {
            self.doc.merge_common_node_keys(&names);
        } else if apply_pd_line(line, &mut self.doc.defaults) {
            self.saw_pd = true;
        } else if let Some(settings) = parse_ps_line(line) {
            self.sheet().set_grid_settings(settings.grid);
            // The first line speaks for the project too.
            if !std::mem::replace(&mut self.saw_ps, true) {
                self.doc.hide_component_origin = settings.hide_component_origin;
                if !self.saw_pd {
                    self.doc.defaults.seed_from_legacy_ps(settings.legacy_shape);
                }
            }
        } else {
            return false;
        }
        true
    }

    /// The first header names the sheet that is already there, unless something was drawn on it.
    fn open_sheet(&mut self, name: String) {
        if !self.in_named_sheet && self.sheet().primitives.is_empty() {
            self.sheet().name = if name.is_empty() {
                DEFAULT_SHEET_NAME.into()
            } else {
                name
            };
        } else {
            let name = if name.is_empty() {
                self.doc.next_default_sheet_name()
            } else {
                name
            };
            self.doc
                .push_sheet(Sheet::new(name, GridSettings::default()));
        }
        self.in_named_sheet = true;
    }

    fn finish(self, project: Option<&Library>) -> Document {
        let Self {
            mut doc,
            mut layers,
            ..
        } = self;
        doc.inferred_layers = layers.is_empty();
        if doc.inferred_layers {
            let mut libs = LibrarySet::new();
            libs.libraries.extend(project.cloned());
            doc.cover_used_layers(&libs);
        } else {
            for (i, layer) in layers.iter_mut().enumerate() {
                if layer.name.is_empty() {
                    layer.name = standard_layer_name(i);
                }
            }
            doc.layers = LayerSet::from_vec(layers);
        }
        for sheet in &mut doc.sheets {
            compact_label_ids(&mut sheet.primitives);
            for p in &mut sheet.primitives {
                p.set_layer(doc.layers.clamp_id(p.layer()));
            }
        }
        doc
    }
}

/// CRLF text. `libs` adds the project library, when it has anything in it.
pub fn serialize_document(doc: &Document, libs: Option<&LibrarySet>) -> String {
    let mut out = String::new();
    push_header(&mut out, "FIDOCAD", &doc.title);
    for layer in doc.layers.iter() {
        push_ld_line(&mut out, layer);
    }
    for group in &doc.common_node_groups {
        push_cn_line(&mut out, group);
    }
    push_pd_lines(&mut out, &doc.defaults);
    for sheet in &doc.sheets {
        if doc.sheets.len() > 1 {
            push_header(&mut out, "FIDOSHEET", &sheet.name);
        }
        push_ps_line(&mut out, sheet, doc.hide_component_origin);
        push_primitives(&mut out, &sheet.primitives);
    }
    if !doc.pcb_ext_lines.is_empty() {
        push_header(&mut out, "FIDOEXT", "pcb");
        for line in &doc.pcb_ext_lines {
            out.push_str(line);
            out.push_str(EOL);
        }
    }
    if let Some(project) = libs.and_then(LibrarySet::project) {
        if !project.is_empty() {
            out.push_str(&serialize_library(project));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_allows_spaces_before_keyword() {
        let doc = parse_document("[  FIDOCAD  titled]\nLI 0 0 1 1\n").unwrap();
        assert_eq!(doc.title, "titled");
        assert_eq!(doc.primitives.len(), 1);
    }

    #[test]
    fn a_drawing_needs_no_header() {
        let doc = parse_document("LI 0 0 1 1\nnonsense").unwrap();
        assert_eq!((doc.primitives.len(), doc.warnings), (1, 1));
        assert!(matches!(parse_document(" \n"), Err(ParseError::Empty)));
        assert!(matches!(
            parse_document("[FIDOLIB x]"),
            Err(ParseError::BadLibrary)
        ));
    }

    #[test]
    fn non_ascii_lines_are_warnings() {
        let doc = parse_document("[FIDOCAD]\n€ 5\naé\nLI 0 0 1 1").unwrap();
        assert_eq!((doc.primitives.len(), doc.warnings), (1, 2));
    }

    #[test]
    fn known_foreign_lines_are_not_warnings() {
        let doc = parse_document("[FIDOCAD]\nFCJ 1 0\nfjc A\nCP 1\n* note\n{x}\n[y]\nCV").unwrap();
        assert_eq!(doc.warnings, 1, "a lone CV is not a FidoCadJ line");
    }

    #[test]
    fn first_ps_speaks_for_the_project() {
        let doc = parse_document(
            "[FIDOCAD]\n[FIDOSHEET a]\nPS 7 7 2 2 1 1 0 50 1\n[FIDOSHEET b]\nPS 9 9 3 3 0 0 1 90 0",
        )
        .unwrap();
        assert_eq!((doc.sheets[0].grid, doc.sheets[1].grid), (7, 9));
        assert!(!doc.hide_component_origin);
        assert_eq!(doc.defaults.line_stroke_hundredths, 50);
        assert!(doc.defaults.rect.filled);
    }

    #[test]
    fn pcb_ext_block_is_kept_as_it_is() {
        let text = "[FIDOCAD]\n[FIDOEXT pcb]\nLI 0 0 1 1\nanything\n[FIDOSHEET b]\nLI 0 0 1 1";
        let doc = parse_document(text).unwrap();
        assert_eq!(doc.pcb_ext_lines, ["LI 0 0 1 1", "anything"]);
        assert_eq!((doc.primitives.len(), doc.warnings), (1, 0));
        let saved = serialize_document(&doc, None);
        assert!(saved.ends_with("[FIDOEXT pcb]\r\nLI 0 0 1 1\r\nanything\r\n"));
    }

    #[test]
    fn unnamed_sheets_get_a_default_name() {
        let text = "[FIDOCAD]\nLI 0 0 1 1\n[FIDOSHEET]\n[FIDOSHEET]\n[FIDOSHEET Foglio 1]";
        let doc = parse_document(text).unwrap();
        let names: Vec<&str> = doc.sheets.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Foglio 1", "Foglio 2", "Foglio 3", "Foglio 1 2"]);
    }
}
