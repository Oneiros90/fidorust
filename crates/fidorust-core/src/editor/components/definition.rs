//! Editing a component definition on the canvas, in place of the project.

use crate::consts::DEFAULT_CANVAS;
use crate::document::Document;
use crate::editor::history::{History, ProjectSnap};
use crate::editor::panes::Panes;
use crate::editor::{Editor, Tool};
use crate::layers::LayerId;
use crate::library::PROJECT_STEM;
use crate::primitive::{component_names, Primitive};

/// The definition that takes the place of the project on the canvas.
#[derive(Clone, Debug)]
pub(in crate::editor) struct EditedComponent {
    pub stem: String,
    pub key: String,
    /// The project, out of sight. It follows what happens to layers and libraries meanwhile.
    pub project: Document,
}

impl EditedComponent {
    pub fn is(&self, stem: &str, key: &str) -> bool {
        self.stem.eq_ignore_ascii_case(stem) && self.key.eq_ignore_ascii_case(key)
    }
}

/// The definition being edited, and what to go back to.
#[derive(Clone, Debug)]
pub(in crate::editor) struct ComponentEditSession {
    pub edited: EditedComponent,
    original: Vec<Primitive>,
    /// The project and the libraries when the edit began.
    before: ProjectSnap,
    pub view: Panes,
    history: History,
    tool: Tool,
    pub pending_component: Option<String>,
    layer: LayerId,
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
            let renames = self.embed_user_components(&names);
            self.doc.rename_components(&renames);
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
        let before = self.capture_project();
        self.component_edit = Some(ComponentEditSession {
            edited: EditedComponent {
                stem: stem.to_string(),
                key: key.to_string(),
                project: std::mem::replace(&mut self.doc, work),
            },
            original: def.primitives,
            before,
            view: self.view.clone(),
            history: std::mem::take(&mut self.history),
            tool: std::mem::replace(&mut self.tool, Tool::Select),
            pending_component: self.pending_component.take(),
            layer: self.layer,
        });
        self.drag_checkpoint = None;
        self.view.reset();
        self.fit_view(DEFAULT_CANVAS.0, DEFAULT_CANVAS.1);
        true
    }

    /// One undo step, with what happened to layers and libraries during the edit.
    pub fn save_component_edit(&mut self) -> bool {
        let Some(session) = self.component_edit.take() else {
            return false;
        };
        let primitives = std::mem::take(&mut self.doc.primitives);
        let names: Vec<String> = component_names(&primitives).map(str::to_string).collect();
        let layers = std::mem::take(&mut self.doc.layers);
        let layer = self.layer;
        let (stem, key) = (session.edited.stem.clone(), session.edited.key.clone());
        let before = self.leave_component_edit(session);
        self.push_undo_project(before);
        self.doc.layers = layers;
        self.layer = layer;
        self.clamp_current_layer();
        let lib = self.libs.library_mut(&stem);
        let Some(def) = lib.and_then(|lib| lib.find_mut(&key)) else {
            return false;
        };
        def.primitives = primitives;
        if stem.eq_ignore_ascii_case(PROJECT_STEM) {
            // It may have been in a user library when the edit began.
            self.embed_user_components(&names);
        }
        self.bump_libs_rev();
        true
    }

    /// The libraries, too, go back to what they were.
    pub fn cancel_component_edit(&mut self) -> bool {
        let Some(session) = self.component_edit.take() else {
            return false;
        };
        let before = self.leave_component_edit(session);
        self.doc = before.doc;
        self.libs.restore_writable(before.libraries);
        self.clamp_current_layer();
        self.bump_libs_rev();
        true
    }

    /// Start the undo step of an edit that removes the components `is_removed` tells by stem and
    /// key. If the one being edited is among them the edit ends here, as part of the same step.
    pub(super) fn push_undo_of_removal(&mut self, is_removed: impl Fn(&EditedComponent) -> bool) {
        let session = self.component_edit.take_if(|s| is_removed(&s.edited));
        let before = match session {
            Some(session) => self.leave_component_edit(session),
            None => self.capture_project(),
        };
        self.push_undo_project(before);
    }

    /// Put the project back on the canvas. Returns what it was when the edit began.
    fn leave_component_edit(&mut self, session: ComponentEditSession) -> ProjectSnap {
        self.doc = session.edited.project;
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
        session.before
    }

    /// Stem and key of the definition being edited.
    pub fn editing_component(&self) -> Option<(&str, &str)> {
        let edited = &self.component_edit.as_ref()?.edited;
        Some((&edited.stem, &edited.key))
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
        let session = self.component_edit.as_ref();
        session.map_or(&self.doc, |s| &s.edited.project)
    }

    pub(super) fn persistent_doc_mut(&mut self) -> &mut Document {
        match &mut self.component_edit {
            Some(session) => &mut session.edited.project,
            None => &mut self.doc,
        }
    }

    /// What is on the canvas and, behind a definition being edited, the project.
    pub(in crate::editor) fn docs(&self) -> impl Iterator<Item = &Document> {
        let session = self.component_edit.as_ref();
        std::iter::once(&self.doc).chain(session.map(|s| &s.edited.project))
    }

    pub(in crate::editor) fn docs_mut(&mut self) -> impl Iterator<Item = &mut Document> {
        let session = self.component_edit.as_mut();
        std::iter::once(&mut self.doc).chain(session.map(|s| &mut s.edited.project))
    }
}
