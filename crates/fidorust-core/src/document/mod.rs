//! In-memory drawing: a project with one or more sheets.

mod common_nodes;
mod settings;
mod sheet;

pub use settings::{GridSettings, PadDefaults, PrimitiveDefaults, ShapeDefaults, TextDefaults};
pub(crate) use sheet::aabb_of;
pub use sheet::{default_sheet_name, sanitize_sheet_name, Sheet, DEFAULT_SHEET_NAME};

use std::ops::{Deref, DerefMut};

use crate::layers::LayerSet;
use crate::library::{LibrarySet, Renames};
use crate::naming::unique_name;
use crate::primitive::Primitive;
use crate::reorder;
use sheet::sheet_copy_name;

/// Dereferences to the sheet in view.
#[derive(Clone, Debug)]
pub struct Document {
    pub title: String,
    pub layers: LayerSet,
    pub hide_component_origin: bool,
    pub defaults: PrimitiveDefaults,
    /// Groups of `MC` names treated as one electrical node (`CN` lines): the names on one line
    /// share it. Opaque to the free editor.
    pub common_node_groups: Vec<Vec<String>>,
    /// Lines of a `[FIDOEXT pcb]` block, preserved on save. Opaque to the free editor.
    pub pcb_ext_lines: Vec<String>,
    /// Never empty.
    pub sheets: Vec<Sheet>,
    /// Lines of the file that nothing could read.
    pub warnings: u32,
    /// True when the layer table was inferred (no `LD` lines in the file).
    pub inferred_layers: bool,
    /// Sheet in view. Not written to the file.
    view_index: usize,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            title: String::new(),
            layers: LayerSet::default(),
            hide_component_origin: true,
            defaults: PrimitiveDefaults::default(),
            common_node_groups: Vec::new(),
            pcb_ext_lines: Vec::new(),
            sheets: vec![Sheet::default()],
            warnings: 0,
            inferred_layers: false,
            view_index: 0,
        }
    }
}

impl Deref for Document {
    type Target = Sheet;

    fn deref(&self) -> &Sheet {
        &self.sheets[self.view_index()]
    }
}

impl DerefMut for Document {
    fn deref_mut(&mut self) -> &mut Sheet {
        let i = self.view_index();
        &mut self.sheets[i]
    }
}

impl Document {
    pub fn view_index(&self) -> usize {
        self.view_index.min(self.sheets.len().saturating_sub(1))
    }

    pub fn set_view_index(&mut self, i: usize) {
        self.view_index = i.min(self.sheets.len() - 1);
    }

    pub fn for_each_primitives_mut(&mut self, mut f: impl FnMut(&mut Vec<Primitive>)) {
        for sheet in &mut self.sheets {
            f(&mut sheet.primitives);
        }
    }

    /// Give the components their new names, on the sheets and in the common nodes.
    pub(crate) fn rename_components(&mut self, renames: &Renames) {
        self.for_each_primitives_mut(|prims| renames.apply(prims));
        self.rename_common_node_keys(|key| renames.get(key));
    }

    /// Add generic layers until every layer drawn on, components included, exists.
    pub fn cover_used_layers(&mut self, libs: &LibrarySet) {
        for sheet in &self.sheets {
            self.layers.cover_used(&sheet.primitives, libs);
        }
    }

    pub fn sheet_name_taken(&self, name: &str, except: Option<usize>) -> bool {
        self.sheets
            .iter()
            .enumerate()
            .any(|(i, s)| except != Some(i) && s.name.eq_ignore_ascii_case(name))
    }

    /// `wanted`, numbered when another sheet has that name.
    pub fn unique_sheet_name(&self, wanted: &str) -> String {
        let wanted = match sanitize_sheet_name(wanted) {
            name if name.is_empty() => DEFAULT_SHEET_NAME.into(),
            name => name,
        };
        unique_name(&wanted, |name| self.sheet_name_taken(name, None))
    }

    /// First of `Foglio 1`, `Foglio 2`, … that no sheet has.
    pub(crate) fn next_default_sheet_name(&self) -> String {
        (0..)
            .map(|i| default_sheet_name("it", i))
            .find(|name| !self.sheet_name_taken(name, None))
            .expect("fewer sheets than names")
    }

    /// Append `sheet`, giving it another name when its own is taken. Returns its index.
    pub fn push_sheet(&mut self, mut sheet: Sheet) -> usize {
        sheet.name = self.unique_sheet_name(&sheet.name);
        self.sheets.push(sheet);
        self.sheets.len() - 1
    }

    /// Append a copy of sheet `index`. Returns the index of the copy.
    pub fn duplicate_sheet(&mut self, index: usize, locale: &str) -> Option<usize> {
        let source = self.sheets.get(index)?;
        let copy = Sheet {
            name: sheet_copy_name(locale, &source.name),
            ..source.clone()
        };
        Some(self.push_sheet(copy))
    }

    /// The last sheet stays: `false` when it is the only one, or `index` is not a sheet.
    pub fn remove_sheet(&mut self, index: usize) -> bool {
        if self.sheets.len() <= 1 || index >= self.sheets.len() {
            return false;
        }
        self.sheets.remove(index);
        if self.view_index >= self.sheets.len() {
            self.view_index = self.sheets.len() - 1;
        } else if self.view_index > index {
            self.view_index -= 1;
        }
        true
    }

    pub fn reorder_sheets(&mut self, from: usize, to: usize) -> bool {
        let n = self.sheets.len();
        if from >= n || to >= n || from == to {
            return false;
        }
        reorder::move_item(&mut self.sheets, from, to);
        self.view_index = reorder::index_after_move(self.view_index, from, to);
        true
    }

    /// A project with the sheet in view alone, used to copy it.
    pub fn isolate_view_sheet(&self) -> Document {
        Document {
            sheets: vec![Sheet::clone(self)],
            view_index: 0,
            pcb_ext_lines: Vec::new(),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_sheets(names: &[&str]) -> Document {
        let grid = GridSettings::default();
        Document {
            sheets: names.iter().map(|&name| Sheet::new(name, grid)).collect(),
            ..Document::default()
        }
    }

    fn names(doc: &Document) -> Vec<&str> {
        doc.sheets.iter().map(|s| s.name.as_str()).collect()
    }

    #[test]
    fn sheet_names_are_unique_ignoring_case() {
        let mut doc = with_sheets(&["Power"]);
        doc.push_sheet(Sheet::new("power", GridSettings::default()));
        doc.push_sheet(Sheet::new(" Po]wer ", GridSettings::default()));
        doc.push_sheet(Sheet::new("]", GridSettings::default()));
        assert_eq!(names(&doc), ["Power", "power 2", "Power 3", "Foglio 1"]);
        assert_eq!(doc.next_default_sheet_name(), "Foglio 2");
    }

    #[test]
    fn duplicate_goes_last_with_a_localized_name() {
        let mut doc = with_sheets(&["A", "B"]);
        assert_eq!(doc.duplicate_sheet(0, "en"), Some(2));
        assert_eq!(doc.duplicate_sheet(0, "it"), Some(3));
        assert_eq!(doc.duplicate_sheet(9, "it"), None);
        assert_eq!(names(&doc), ["A", "B", "A copy", "A copia"]);
    }

    #[test]
    fn view_follows_its_sheet() {
        let mut doc = with_sheets(&["A", "B", "C"]);
        doc.set_view_index(2);
        assert!(doc.reorder_sheets(0, 2));
        assert_eq!((names(&doc), doc.view_index()), (vec!["B", "C", "A"], 1));
        assert!(doc.remove_sheet(0));
        assert_eq!(doc.name, "C");
        assert!(doc.remove_sheet(1));
        assert!(!doc.remove_sheet(0), "the last sheet stays");
        assert!(!doc.reorder_sheets(0, 1));
    }

    #[test]
    fn isolated_sheet_is_the_one_in_view() {
        let mut doc = with_sheets(&["A", "B"]);
        doc.pcb_ext_lines.push("x".into());
        doc.set_view_index(1);
        let alone = doc.isolate_view_sheet();
        assert_eq!((names(&alone), alone.view_index()), (vec!["B"], 0));
        assert!(alone.pcb_ext_lines.is_empty());
    }
}
