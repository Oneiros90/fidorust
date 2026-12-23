//! Bracketed lines that open a drawing, a library, a sheet or an extension block.

use super::tokens::{opcode_args, EOL};
use crate::document::sanitize_sheet_name;

/// Keywords that open a section, and whether it is a library.
const SECTIONS: [(&str, bool); 3] = [("FIDOCAD", false), ("MACROCAD", false), ("FIDOLIB", true)];

/// `[FIDOCAD <title>]`, `[MACROCAD <title>]` or `[FIDOLIB <title>]`, found anywhere in a text.
pub struct Header<'a> {
    pub is_library: bool,
    pub title: &'a str,
    /// Offset of the opening bracket.
    pub start: usize,
    /// Offset of what follows the closing bracket.
    pub end: usize,
}

/// First header at or after the byte offset `from`. What comes before it is ignored: mails and
/// forum posts often quote a drawing in the middle of other text.
pub fn find_header(text: &str, from: usize) -> Option<Header<'_>> {
    text[from..].match_indices('[').find_map(|(offset, _)| {
        let start = from + offset;
        let inner = text[start + 1..].trim_start();
        let (is_library, rest) = SECTIONS
            .iter()
            .find_map(|&(keyword, is_library)| Some((is_library, inner.strip_prefix(keyword)?)))?;
        let (title, body) = rest.split_once(']')?;
        Some(Header {
            is_library,
            title: title.trim(),
            start,
            end: text.len() - body.len(),
        })
    })
}

/// Lines of a section that are not blank, trimmed, up to the header of the next section.
pub fn section_lines(body: &str) -> impl Iterator<Item = &str> {
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take_while(|line| !is_section_header(line))
}

fn is_section_header(line: &str) -> bool {
    line.starts_with('[') && {
        let inner = line.trim_start_matches('[').trim_start();
        let inner = inner.to_ascii_uppercase();
        SECTIONS
            .iter()
            .any(|(keyword, _)| inner.starts_with(keyword))
    }
}

/// What is inside the brackets of a `[…]` line, other brackets included.
pub fn bracketed(line: &str) -> Option<&str> {
    line.strip_prefix('[')?.strip_suffix(']')
}

/// Name in a `[FIDOSHEET <name>]` line, which opens a sheet. It may be empty.
pub fn parse_sheet_header(line: &str) -> Option<String> {
    let name = opcode_args(bracketed(line)?.trim(), "FIDOSHEET")?;
    Some(sanitize_sheet_name(name))
}

/// `[FIDOEXT pcb]` opens a block of lines that are kept as they are.
pub fn is_pcb_ext_header(line: &str) -> bool {
    let words = bracketed(line).unwrap_or_default().split_whitespace();
    words.map(str::to_ascii_lowercase).eq(["fidoext", "pcb"])
}

/// `[<keyword> <title>]`, or `[<keyword>]` without a title.
pub fn push_header(out: &mut String, keyword: &str, title: &str) {
    let space = if title.is_empty() { "" } else { " " };
    out.push_str(&format!("[{keyword}{space}{title}]{EOL}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_is_found_inside_other_text() {
        let text = "hello [world]\n[  FIDOCAD  my title ]\nLI 0 0 1 1";
        let header = find_header(text, 0).unwrap();
        assert!(!header.is_library);
        assert_eq!(header.title, "my title");
        assert!(text[header.start..].starts_with("[  FIDOCAD"));
        assert_eq!(&text[header.end..], "\nLI 0 0 1 1");
        assert!(find_header(text, header.end).is_none());
    }

    #[test]
    fn header_needs_a_closing_bracket() {
        assert!(find_header("[FIDOCAD", 0).is_none());
        assert!(find_header("", 0).is_none());
    }

    #[test]
    fn written_headers_can_be_read() {
        let mut out = String::new();
        push_header(&mut out, "FIDOLIB", "My lib");
        push_header(&mut out, "FIDOSHEET", "");
        assert_eq!(out, "[FIDOLIB My lib]\r\n[FIDOSHEET]\r\n");
        let header = find_header(&out, 0).unwrap();
        assert!(header.is_library);
        assert_eq!(header.title, "My lib");
    }

    #[test]
    fn section_ends_at_the_next_header() {
        let lines: Vec<&str> = section_lines("\n a \n\n[x]\n[fidolib y]\nb").collect();
        assert_eq!(lines, ["a", "[x]"]);
    }

    #[test]
    fn sheet_header_names() {
        assert_eq!(parse_sheet_header("[FIDOSHEET]").as_deref(), Some(""));
        assert_eq!(
            parse_sheet_header("[ fidosheet  Power  supply ]").as_deref(),
            Some("Power  supply")
        );
        assert_eq!(parse_sheet_header("[FIDOSHEETS a]"), None);
        assert_eq!(parse_sheet_header("[FIDOSHEÈT a]"), None);
        assert_eq!(parse_sheet_header("FIDOSHEET a"), None);
    }

    #[test]
    fn pcb_ext_header_is_exact() {
        assert!(is_pcb_ext_header("[FIDOEXT pcb]"));
        assert!(is_pcb_ext_header("[ fidoext  PCB ]"));
        assert!(!is_pcb_ext_header("[FIDOEXT pcb 2]"));
        assert!(!is_pcb_ext_header("[FIDOEXT]"));
    }
}
