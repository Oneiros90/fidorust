//! Token helpers for FidoCAD line-oriented opcodes.

use std::fmt::Write;

use crate::consts::Limits;
use crate::geom::Point;
use crate::layers::LayerId;
use crate::primitive::DEFAULT_FONT;

/// Windows line ending, as the original program writes it.
pub const EOL: &str = "\r\n";

/// Whitespace-separated words that follow an opcode.
pub struct TokenCursor<'a> {
    words: Vec<&'a str>,
    line: &'a str,
}

impl<'a> TokenCursor<'a> {
    pub fn new(line: &'a str) -> Self {
        Self {
            words: line.split_whitespace().collect(),
            line,
        }
    }

    pub fn get(&self, i: usize) -> Option<&'a str> {
        self.words.get(i).copied()
    }

    pub fn i32(&self, i: usize) -> Option<i32> {
        self.get(i)?.parse().ok()
    }

    pub fn point(&self, i: usize) -> Option<Point> {
        Some(Point::new(self.i32(i)?, self.i32(i + 1)?))
    }

    /// Layer in position `i`, or the first one when the line does not say.
    pub fn layer(&self, i: usize) -> LayerId {
        self.i32(i).map(LayerId::from_i32).unwrap_or_default()
    }

    /// Every word that is a number.
    pub fn numbers(&self) -> Vec<i32> {
        self.words.iter().filter_map(|w| w.parse().ok()).collect()
    }

    /// Text after `skip` words, spaces included (original `ExtractString`).
    pub fn text(&self, skip: usize) -> String {
        let mut rest = self.line.trim_ascii_start();
        for _ in 0..skip {
            rest = rest
                .trim_start_matches(|c: char| !c.is_ascii_whitespace())
                .trim_ascii_start();
        }
        rest.trim_end_matches(|c: char| u32::from(c) < 32)
            .to_string()
    }

    /// Store number `i` in `slot`, within `limits`. Without one, `slot` keeps its value.
    pub fn read_i32(&self, i: usize, limits: Limits, slot: &mut i32) {
        if let Some(v) = self.i32(i) {
            *slot = limits.clamp(v);
        }
    }

    /// Store flag `i` (`0` is off) in `slot`. Without one, `slot` keeps its value.
    pub fn read_flag(&self, i: usize, slot: &mut bool) {
        if let Some(v) = self.i32(i) {
            *slot = v != 0;
        }
    }
}

/// True when `line` begins with `prefix`, ignoring ASCII case.
pub fn has_prefix(line: &str, prefix: &str) -> bool {
    line.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

/// What follows `opcode` on its line; `None` when the line begins with another word.
pub fn opcode_args<'a>(line: &'a str, opcode: &str) -> Option<&'a str> {
    let args = line
        .get(opcode.len()..)
        .filter(|_| has_prefix(line, opcode))?;
    let separated = args.is_empty() || args.starts_with(|c: char| c.is_ascii_whitespace());
    separated.then_some(args)
}

pub fn font_from_token(token: &str) -> String {
    if token == "*" {
        DEFAULT_FONT.into()
    } else {
        token.replace("++", " ")
    }
}

pub fn font_token(font: &str) -> String {
    if font.eq_ignore_ascii_case(DEFAULT_FONT) {
        "*".into()
    } else {
        font.replace(' ', "++")
    }
}

/// Append each number with a space before it.
pub fn push_numbers(out: &mut String, numbers: impl IntoIterator<Item = i32>) {
    for n in numbers {
        // Writing to a `String` cannot fail.
        let _ = write!(out, " {n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_is_the_default_font() {
        assert_eq!(font_from_token("*"), DEFAULT_FONT);
        assert_eq!(font_token(DEFAULT_FONT), "*");
        assert_eq!(font_token("courier prime"), "*");
    }

    #[test]
    fn font_spaces_roundtrip_via_plus() {
        assert_eq!(font_from_token("Lucida++Console"), "Lucida Console");
        assert_eq!(font_token("Lucida Console"), "Lucida++Console");
    }

    #[test]
    fn opcode_needs_a_separator() {
        assert_eq!(opcode_args("LD 1 2", "LD"), Some(" 1 2"));
        assert_eq!(opcode_args("ld\t1", "LD"), Some("\t1"));
        assert_eq!(opcode_args("LD", "LD"), Some(""));
        assert_eq!(opcode_args("LDX 1", "LD"), None);
        assert_eq!(opcode_args("L", "LD"), None);
    }

    #[test]
    fn opcode_of_a_non_ascii_line_is_no_match() {
        for line in ["€", "aé", "é 1 2", "L€D"] {
            assert_eq!(opcode_args(line, "LD"), None, "{line}");
        }
    }

    #[test]
    fn text_keeps_inner_spaces() {
        let t = TokenCursor::new(" 10  20 two  words ");
        assert_eq!(t.text(2), "two  words ");
        assert_eq!(t.text(0), "10  20 two  words ");
        assert_eq!(t.text(9), "");
    }

    #[test]
    fn missing_or_malformed_numbers_leave_the_slot_alone() {
        let t = TokenCursor::new("99 x 0");
        let limits = Limits::new(1, 40);
        let (mut a, mut b, mut on) = (5, 5, true);
        t.read_i32(0, limits, &mut a);
        t.read_i32(1, limits, &mut b);
        t.read_flag(1, &mut on);
        assert_eq!((a, b, on), (40, 5, true));
        t.read_flag(2, &mut on);
        assert!(!on);
    }
}
