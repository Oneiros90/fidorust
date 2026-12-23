//! Editing a component definition on the canvas, in place of the project.

use crate::consts::DEFAULT_CANVAS;
use crate::document::Document;
use crate::editor::history::History;
use crate::editor::panes::Panes;
use crate::editor::{Editor, Tool};
use crate::layers::LayerId;
use crate::library::{embed_user_components, Library};
use crate::primitive::Primitive;

/// The definition being edited, and what to go back to.
#[derive(Clone, Debug)]
pub(in crate::editor) struct ComponentEditSession {
    pub stem: String,
    pub key: String,
    original: Vec<Primitive>,
    pub doc: Document,
    view: Panes,
    history: History,
    tool: Tool,
    pub pending_component: Option<String>,
    layer: LayerId,
    libraries: Vec<Library>,
}

impl Editor {
    /// Edit the definition of the selected components. Those of a user library are first copied
    /// into the project library.
    pub fn edit_selected_component(&mut self) -> bool {
        if self.component_edit.is_some() {
            return false;
        }
        let names = self.selected_component_names();
        if names.iter().any(|name| self.libs.is_user_component(name)) {
            self.push_project_undo();
            let renames = embed_user_components(&mut self.libs, &names);
            self.doc
                .for_each_primitives_mut(|prims| renames.apply(prims));
            self.bump_libs_rev();
        }
        self.selected_editable_component()
            .is_some_and(|(stem, key)| self.enter_component_edit(&stem, &key))
    }

    pub fn enter_component_edit(&mut self, stem: &str, key: &str) -> bool {
        if self.component_edit.is_some() {
            return false;
        }
        let Some(def) = self.writable_def(stem, key).cloned() else {
            return false;
        };
        self.cancel_draft();
        let mut work = self.doc.isolate_view_sheet();
        work.pcb_ext_lines.clone_from(&self.doc.pcb_ext_lines);
        work.primitives.clone_from(&def.primitives);
        work.name = def.name;
        self.component_edit = Some(ComponentEditSession {
            stem: stem.to_string(),
            key: key.to_string(),
            original: def.primitives,
            doc: std::mem::replace(&mut self.doc, work),
            view: self.view.clone(),
            history: std::mem::take(&mut self.history),
            tool: std::mem::replace(&mut self.tool, Tool::Select),
            pending_component: self.pending_component.take(),
            layer: self.layer,
            libraries: self.libs.writable().cloned().collect(),
        });
        self.drag_checkpoint = None;
        self.view.reset();
        self.fit_view(DEFAULT_CANVAS.0, DEFAULT_CANVAS.1);
        true
    }

    pub fn save_component_edit(&mut self) -> bool {
        let Some(session) = self.component_edit.take() else {
            return false;
        };
        let primitives = std::mem::take(&mut self.doc.primitives);
        let layers = std::mem::take(&mut self.doc.layers);
        let layer = self.layer;
        let (stem, key) = (session.stem.clone(), session.key.clone());
        self.leave_component_edit(session);
        self.push_project_undo();
        self.doc.layers = layers;
        self.layer = layer;
        self.clamp_current_layer();
        let lib = self.libs.library_mut(&stem);
        let Some(def) = lib.and_then(|lib| lib.find_mut(&key)) else {
            return false;
        };
        def.primitives = primitives;
        self.bump_libs_rev();
        true
    }

    /// The libraries, too, go back to what they were.
    pub fn cancel_component_edit(&mut self) -> bool {
        let Some(mut session) = self.component_edit.take() else {
            return false;
        };
        self.libs
            .restore_writable(std::mem::take(&mut session.libraries));
        self.bump_libs_rev();
        self.leave_component_edit(session);
        true
    }

    fn leave_component_edit(&mut self, session: ComponentEditSession) {
        self.doc = session.doc;
        self.view = session.view;
        self.history = session.history;
        self.tool = session.tool;
        self.pending_component = session.pending_component;
        self.layer = session.layer;
        self.drag = None;
        self.draft = None;
        self.drag_checkpoint = None;
        self.clamp_current_layer();
        // The pointer has moved since.
        self.clear_hover();
    }

    /// Stem and key of the definition being edited.
    pub fn editing_component(&self) -> Option<(&str, &str)> {
        let session = self.component_edit.as_ref()?;
        Some((&session.stem, &session.key))
    }

    pub fn editing_component_name(&self) -> Option<String> {
        let (stem, key) = self.editing_component()?;
        Some(self.libs.library(stem)?.find(key)?.name.clone())
    }

    pub fn editing_component_dirty(&self) -> bool {
        self.component_edit
            .as_ref()
            .is_some_and(|s| s.original != self.doc.primitives || self.can_undo())
    }

    /// The project as it is saved, even while a definition takes its place on the canvas.
    pub fn persistent_doc(&self) -> &Document {
        self.component_edit.as_ref().map_or(&self.doc, |s| &s.doc)
    }

    pub(super) fn persistent_doc_mut(&mut self) -> &mut Document {
        match &mut self.component_edit {
            Some(session) => &mut session.doc,
            None => &mut self.doc,
        }
    }
}
