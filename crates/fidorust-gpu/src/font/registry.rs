//! Fonts registered at run time, and Courier Prime for everything else.

use std::cell::RefCell;
use std::collections::BTreeMap;

use fidorust_core::DEFAULT_FONT;
use ttf_parser::{Face, Style};

/// Courier Prime (SIL OFL).
const BUNDLED: &[u8] = include_bytes!("../../fonts/CourierPrime-Regular.ttf");

/// Monospace face of a font file. The higher the `score`, the closer it is to a regular one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MonoFace {
    pub index: u32,
    pub score: i32,
}

struct RegisteredFont {
    name: String,
    data: Vec<u8>,
    face: MonoFace,
}

thread_local! {
    /// By [`font_key`].
    static FONTS: RefCell<BTreeMap<String, RegisteredFont>> = const { RefCell::new(BTreeMap::new()) };
}

/// Font names are case-insensitive; an empty one is the default font.
pub(super) fn font_key(name: &str) -> String {
    let name = name.trim();
    let name = if name.is_empty() { DEFAULT_FONT } else { name };
    name.to_ascii_lowercase()
}

fn regularity(face: &Face) -> i32 {
    let upright = if face.is_italic() { 0 } else { 100 };
    let normal = if face.style() == Style::Normal { 50 } else { 0 };
    let weight = i32::from(face.weight().to_number());
    upright + normal - (weight - 400).abs()
}

/// True if the face says so, or if letters of different widths take the same space.
fn is_monospace(face: &Face) -> bool {
    let advance = |ch| face.glyph_hor_advance(face.glyph_index(ch)?);
    let mut advances = ['i', 'M', 'W', '.', '0'].into_iter().filter_map(advance);
    face.is_monospaced()
        || advances
            .next()
            .is_some_and(|first| first > 0 && advances.all(|a| a == first))
}

/// Most regular of the monospace faces in `data`, a font or a collection of them.
pub(super) fn best_mono_face(data: &[u8]) -> Option<MonoFace> {
    let faces = ttf_parser::fonts_in_collection(data).unwrap_or(1);
    let mono = (0..faces).filter_map(|index| {
        let face = Face::parse(data, index).ok()?;
        let score = regularity(&face);
        is_monospace(&face).then_some(MonoFace { index, score })
    });
    mono.reduce(|best, face| if face.score > best.score { face } else { best })
}

/// Make a TTF, OTF or TTC font available to texts. Returns `false` if it is not monospace.
/// Of the files registered with the same name, the most regular one is kept.
pub fn register_font(name: &str, data: &[u8]) -> bool {
    let name = name.trim();
    if name.is_empty() {
        return false;
    }
    let Some(face) = best_mono_face(data) else {
        return false;
    };
    FONTS.with_borrow_mut(|fonts| {
        let key = font_key(name);
        if fonts.get(&key).is_none_or(|f| f.face.score < face.score) {
            let font = RegisteredFont {
                name: name.to_string(),
                data: data.to_vec(),
                face,
            };
            fonts.insert(key, font);
        }
    });
    true
}

/// Font file for `name`: the bundled one for Courier Prime, nothing for unknown fonts.
pub fn font_file_bytes(name: &str) -> Vec<u8> {
    let key = font_key(name);
    if key == font_key(DEFAULT_FONT) {
        return BUNDLED.to_vec();
    }
    FONTS.with_borrow(|fonts| fonts.get(&key).map(|f| f.data.clone()).unwrap_or_default())
}

/// Courier Prime, then the registered fonts by name.
pub fn registered_families() -> Vec<String> {
    FONTS.with_borrow(|fonts| {
        let default = font_key(DEFAULT_FONT);
        let others = fonts.iter().filter(|(key, _)| **key != default);
        [DEFAULT_FONT.to_string()]
            .into_iter()
            .chain(others.map(|(_, f)| f.name.clone()))
            .collect()
    })
}

/// Calls `f` with the font behind `key`, or with the bundled one, and with the index of its face.
pub(super) fn with_font_data<R>(key: &str, f: impl FnOnce(&[u8], u32) -> R) -> R {
    FONTS.with_borrow(|fonts| match fonts.get(key) {
        Some(font) => f(&font.data, font.face.index),
        None => f(BUNDLED, 0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests share a thread when there is only one.
    fn forget_fonts() {
        FONTS.with_borrow_mut(BTreeMap::clear);
    }

    #[test]
    fn courier_prime_is_monospace() {
        assert_eq!(best_mono_face(BUNDLED).unwrap().index, 0);
    }

    #[test]
    fn only_named_monospace_fonts_are_registered() {
        forget_fonts();
        assert!(!register_font("Nope", b"not a font"));
        assert!(!register_font("Nope", b""));
        assert!(!register_font("  ", BUNDLED));
        assert_eq!(registered_families(), [DEFAULT_FONT]);
    }

    #[test]
    fn registered_fonts_are_listed_by_name_after_the_default() {
        forget_fonts();
        for name in ["zeta Mono", "Alpha Mono", "ALPHA mono", "courier prime"] {
            assert!(register_font(name, BUNDLED));
        }
        assert_eq!(
            registered_families(),
            [DEFAULT_FONT, "Alpha Mono", "zeta Mono"]
        );
    }

    #[test]
    fn font_files_are_found_by_name_whatever_the_case() {
        forget_fonts();
        assert_eq!(font_file_bytes(""), BUNDLED);
        assert_eq!(font_file_bytes("courier PRIME"), BUNDLED);
        assert!(font_file_bytes("Test Mono").is_empty());
        assert!(register_font("Test Mono", BUNDLED));
        assert_eq!(font_file_bytes(" test mono "), BUNDLED);
    }
}
