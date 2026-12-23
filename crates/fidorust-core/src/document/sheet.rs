//! One drawing sheet, and the names sheets can have.

use super::GridSettings;
use crate::geom::Aabb;
use crate::library::{expanded_aabb, LibrarySet};
use crate::primitive::Primitive;

/// Name of the first sheet in a file that does not say (Italian).
pub const DEFAULT_SHEET_NAME: &str = "Foglio 1";

/// Localized default name for a new sheet (`index` is 0-based).
pub fn default_sheet_name(locale: &str, index: usize) -> String {
    let word = if is_english(locale) {
        "Sheet"
    } else {
        "Foglio"
    };
    format!("{word} {}", index + 1)
}

/// Localized duplicate suffix (`Foglio 1 copia` / `Sheet 1 copy`).
pub(super) fn sheet_copy_name(locale: &str, base: &str) -> String {
    let word = if is_english(locale) { "copy" } else { "copia" };
    format!("{base} {word}")
}

fn is_english(locale: &str) -> bool {
    locale.eq_ignore_ascii_case("en")
}

/// Sheet names are written inside a `[FIDOSHEET <name>]` line.
pub fn sanitize_sheet_name(name: &str) -> String {
    name.trim().replace(']', "")
}

/// Primitives, plus the grid and snap they are drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub primitives: Vec<Primitive>,
    pub grid: i32,
    pub grid_y: i32,
    pub snap: i32,
    pub snap_y: i32,
    pub show_grid: bool,
    pub snap_enable: bool,
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new(DEFAULT_SHEET_NAME, GridSettings::default())
    }
}

impl Sheet {
    /// A blank sheet.
    pub fn new(name: impl Into<String>, s: GridSettings) -> Self {
        Self {
            name: name.into(),
            primitives: Vec::new(),
            grid: s.grid,
            grid_y: s.grid_y,
            snap: s.snap,
            snap_y: s.snap_y,
            show_grid: s.show_grid,
            snap_enable: s.snap_enable,
        }
    }

    pub fn grid_settings(&self) -> GridSettings {
        GridSettings {
            grid: self.grid,
            grid_y: self.grid_y,
            snap: self.snap,
            snap_y: self.snap_y,
            show_grid: self.show_grid,
            snap_enable: self.snap_enable,
        }
    }

    pub fn set_grid_settings(&mut self, s: GridSettings) {
        let s = s.clamped();
        self.grid = s.grid;
        self.grid_y = s.grid_y;
        self.snap = s.snap;
        self.snap_y = s.snap_y;
        self.show_grid = s.show_grid;
        self.snap_enable = s.snap_enable;
    }

    /// Add a primitive on top of the others and return its index.
    pub fn insert(&mut self, p: Primitive) -> usize {
        self.primitives.push(p);
        self.primitives.len() - 1
    }

    pub fn aabb(&self, libs: &LibrarySet) -> Aabb {
        aabb_of(&self.primitives, libs)
    }

    /// Box around the primitives at `indices`.
    pub fn aabb_at(&self, indices: &[usize], libs: &LibrarySet) -> Aabb {
        aabb_of(indices.iter().filter_map(|&i| self.primitives.get(i)), libs)
    }
}

/// Box around `prims`, components included.
pub(crate) fn aabb_of<'a>(
    prims: impl IntoIterator<Item = &'a Primitive>,
    libs: &LibrarySet,
) -> Aabb {
    let mut bb = Aabb::empty();
    for p in prims {
        bb.include_aabb(&expanded_aabb(p, libs));
    }
    bb
}
