//! Properties of the selection.

use super::Editor;
use crate::labels::object_name;
use crate::primitive::Primitive;
use crate::properties::{
    apply_selection_props, selection_props_form, PropField, PropFieldKind, PropFieldValue,
    PropFormField, PropPatch,
};

impl Editor {
    pub fn selection_props_form(&self) -> Vec<PropFormField> {
        let selected: Vec<&Primitive> = self.selected_primitives().collect();
        let mut form = selection_props_form(&selected);
        form.splice(0..0, self.name_field());
        form
    }

    /// Name of the selection, read from the labels; an empty string when there is none. `None`
    /// when the selection has something that cannot be named.
    fn name_field(&self) -> Option<PropFormField> {
        let prims = &self.doc.primitives;
        let mut names = Vec::new();
        for &i in &self.view.selected {
            if !prims.get(i)?.is_nameable() {
                return None;
            }
            names.push(object_name(prims, i).unwrap_or(""));
        }
        let first = *names.first()?;
        let is_shared = names.iter().all(|name| *name == first);
        Some(PropFormField {
            id: PropField::Name,
            kind: PropFieldKind::String,
            value: if is_shared {
                first.into()
            } else {
                PropFieldValue::Unset
            },
            read_only: true,
        })
    }

    /// Returns `false` when there is nothing to change.
    pub fn apply_selection_props_patch(&mut self, patch: &PropPatch) -> bool {
        let mut changed: Vec<Primitive> = self.selected_primitives().cloned().collect();
        if !apply_selection_props(&mut changed, patch) {
            return false;
        }
        if patch.layer.is_some() {
            for p in &mut changed {
                p.set_layer(self.doc.layers.clamp_id(p.layer()));
            }
        }
        self.push_undo();
        for (&i, p) in self.view.selected.iter().zip(changed) {
            self.doc.primitives[i] = p;
        }
        true
    }
}
