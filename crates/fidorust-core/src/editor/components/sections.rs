//! Sections: folders that organize the project library.

use super::Editor;
use crate::library::{sanitize_section_name, Library};

impl Editor {
    /// Add an empty section. Returns its name, which gets a number when `name` is taken.
    pub fn create_section(&mut self, name: &str) -> Option<String> {
        let name = sanitize_section_name(name);
        if name.is_empty() {
            return None;
        }
        self.libs.ensure_user_libraries();
        let name = self.libs.project()?.unique_section_name(&name);
        self.edit_sections(|project| project.sections.push(name.clone()));
        Some(name)
    }

    pub fn rename_section(&mut self, name: &str, new_name: &str) -> bool {
        let new_name = sanitize_section_name(new_name);
        let Some(project) = self.libs.project() else {
            return false;
        };
        if new_name.is_empty() || !project.has_section(name) || project.has_section(&new_name) {
            return false;
        }
        self.edit_sections(|project| {
            for section in project.sections.iter_mut().filter(|s| *s == name) {
                *section = new_name.clone();
            }
            for c in project.components.iter_mut().filter(|c| c.category == name) {
                c.category = new_name.clone();
            }
        });
        true
    }

    /// Remove a section. Its components stay in the project library, outside every section.
    pub fn delete_section(&mut self, name: &str) -> bool {
        if !self.libs.project().is_some_and(|p| p.has_section(name)) {
            return false;
        }
        self.edit_sections(|project| {
            project.sections.retain(|s| s != name);
            for c in project.components.iter_mut().filter(|c| c.category == name) {
                c.category.clear();
            }
        });
        true
    }

    fn edit_sections(&mut self, edit: impl FnOnce(&mut Library)) {
        self.push_project_undo();
        if let Some(project) = self.libs.project_mut() {
            project.sections = project
                .section_names()
                .into_iter()
                .map(Into::into)
                .collect();
            edit(project);
        }
        self.bump_libs_rev();
    }
}
