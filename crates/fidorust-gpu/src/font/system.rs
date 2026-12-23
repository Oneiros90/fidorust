//! Monospace fonts installed in the operating system.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ttf_parser::{name_id, Face};

use super::registry::{best_mono_face, font_key};

const MAX_FILES: usize = 4000;
const MAX_FILE_BYTES: u64 = 12 * 1024 * 1024;
const MAX_DEPTH: u8 = 6;

/// `(family, font file)` of the monospace fonts of the system, sorted by family. The bundled
/// font is left out.
pub fn load_system_monospace() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for dir in system_font_dirs() {
        collect_font_files(&dir, MAX_DEPTH, &mut files);
    }
    let mut best = BTreeMap::new();
    for path in files {
        let Some((family, score, data)) = read_monospace(&path) else {
            continue;
        };
        let key = font_key(&family);
        if best.get(&key).is_none_or(|(_, s, _)| *s < score) {
            best.insert(key, (family, score, data));
        }
    }
    best.remove(&font_key(""));
    best.into_values()
        .map(|(family, _, data)| (family, data))
        .collect()
}

/// Family, score of the best face and content of a monospace font file.
fn read_monospace(path: &Path) -> Option<(String, i32, Vec<u8>)> {
    let size = fs::metadata(path).ok()?.len();
    if size > MAX_FILE_BYTES {
        return None;
    }
    let data = fs::read(path).ok()?;
    let best = best_mono_face(&data)?;
    let family = family_name(&Face::parse(&data, best.index).ok()?)?;
    Some((family, best.score, data))
}

/// Typographic family, or the last of the plain ones.
fn family_name(face: &Face) -> Option<String> {
    let names = |id| {
        let names = face.names().into_iter();
        let names = names.filter(move |n| n.is_unicode() && n.name_id == id);
        names.filter_map(|n| n.to_string().filter(|s| !s.is_empty()))
    };
    let mut typographic = names(name_id::TYPOGRAPHIC_FAMILY);
    typographic.next().or_else(|| names(name_id::FAMILY).last())
}

fn is_font_file(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    ["ttf", "otf", "ttc", "otc"]
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e))
}

/// Links are not followed.
fn collect_font_files(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= MAX_FILES {
            return;
        }
        let (path, Ok(kind)) = (entry.path(), entry.file_type()) else {
            continue;
        };
        if kind.is_dir() && depth > 1 {
            collect_font_files(&path, depth - 1, out);
        } else if kind.is_file() && is_font_file(&path) {
            out.push(path);
        }
    }
}

#[cfg(windows)]
fn system_font_dirs() -> Vec<PathBuf> {
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
    let mut dirs = vec![PathBuf::from(windows).join("Fonts")];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join(r"Microsoft\Windows\Fonts"));
    }
    dirs
}

#[cfg(not(windows))]
fn system_font_dirs() -> Vec<PathBuf> {
    let (shared, own): (&[&str], &[&str]) = if cfg!(target_os = "macos") {
        (
            &["/System/Library/Fonts", "/Library/Fonts"],
            &["Library/Fonts"],
        )
    } else {
        (
            &["/usr/share/fonts", "/usr/local/share/fonts"],
            &[".local/share/fonts", ".fonts"],
        )
    };
    let mut dirs: Vec<PathBuf> = shared.iter().map(PathBuf::from).collect();
    if let Some(home) = std::env::var_os("HOME") {
        dirs.extend(own.iter().map(|dir| Path::new(&home).join(dir)));
    }
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::{register_font, registered_families};
    use fidorust_core::DEFAULT_FONT;

    #[test]
    fn font_files_are_told_by_their_extension() {
        assert!(is_font_file(Path::new("a/Menlo.TTC")));
        assert!(!is_font_file(Path::new("a/ttf")));
        assert!(!is_font_file(Path::new("a/fonts.dir")));
    }

    #[test]
    fn system_fonts_can_all_be_registered() {
        let fonts = load_system_monospace();
        assert!(!fonts.is_empty(), "every system has a monospace font");
        for (family, data) in &fonts {
            assert!(!family.eq_ignore_ascii_case(DEFAULT_FONT));
            assert!(register_font(family, data), "{family}");
        }
        let listed = registered_families();
        assert!(fonts.iter().all(|(family, _)| listed.contains(family)));
    }

    #[cfg(windows)]
    #[test]
    fn consolas_is_found_and_arial_is_not() {
        let fonts = load_system_monospace();
        let found = |name: &str| fonts.iter().any(|(f, _)| f.eq_ignore_ascii_case(name));
        assert!(found("Consolas"));
        assert!(!found("Arial"));
    }
}
