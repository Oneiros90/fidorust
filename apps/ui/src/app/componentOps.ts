import { componentFullName } from '../lib/libraryDrag';
import { categoryForComponent, libraryCatKey, visibleLibraryItems } from '../library/libraryList';
import type { AppSession } from './appSession.svelte';
import type { LibraryRef } from './engineTypes';

const sameItem = (a: LibraryRef, b: LibraryRef) => a.stem === b.stem && a.key === b.key;

/** Take a library component: its ghost follows the pointer on the sheet until it is placed. */
export function pickComponent(s: AppSession, stem: string, key: string) {
	const name = componentFullName(stem, key);
	s.engine?.mutate((app) => {
		app.set_pending_component(name);
	});
	s.libraryFocus = { stem, key };
	s.ui.librarySelection = [];
}

export function isLibraryItemSelected(s: AppSession, stem: string, key: string): boolean {
	if (s.librarySelection.length > 0) {
		return s.librarySelection.some((c) => sameItem(c, { stem, key }));
	}
	return (
		s.status.pending_component === componentFullName(stem, key) ||
		(s.libraryFocus?.stem === stem && s.libraryFocus?.key === key)
	);
}

const IS_MAC = /Mac/.test(navigator.platform);

/** Pointer down on a library item: select it, and get ready to drag it. */
export function pressLibraryItem(s: AppSession, item: LibraryRef, e: PointerEvent) {
	// Ctrl+click is a right click on a Mac: the context menu event follows.
	if (IS_MAC && e.ctrlKey) return;
	if (isWritable(s, item.stem)) {
		if (e.shiftKey) return selectLibraryRange(s, item);
		if (e.metaKey || e.ctrlKey) return toggleLibraryItem(s, item);
	}
	const pick = () => pickComponent(s, item.stem, item.key);
	if (s.librarySelection.some((c) => sameItem(c, item))) {
		// It may be the start of a drag of the whole selection.
		s.armLibraryDrag(s.librarySelection, e, pick);
		return;
	}
	pick();
	s.armLibraryDrag([item], e);
}

function isWritable(s: AppSession, stem: string): boolean {
	return s.libs.some((l) => l.stem === stem && l.writable);
}

function toggleLibraryItem(s: AppSession, item: LibraryRef) {
	const focus = s.libraryFocus;
	const single = focus && isWritable(s, focus.stem) ? [focus] : [];
	const current = s.librarySelection.length > 0 ? s.librarySelection : single;
	const rest = current.filter((c) => !sameItem(c, item));
	selectLibraryItems(s, rest.length < current.length ? rest : [...current, item], item);
}

function selectLibraryRange(s: AppSession, to: LibraryRef) {
	const from = s.libraryFocus ?? to;
	const shown = visibleLibraryItems().filter((c) => isWritable(s, c.stem));
	const a = shown.findIndex((c) => sameItem(c, from));
	const b = shown.findIndex((c) => sameItem(c, to));
	const range = a < 0 || b < 0 ? [to] : shown.slice(Math.min(a, b), Math.max(a, b) + 1);
	selectLibraryItems(s, range, from);
}

/** One component is picked as with a click. More are only selected: nothing goes on the sheet. */
function selectLibraryItems(s: AppSession, items: LibraryRef[], focus: LibraryRef) {
	if (items.length === 1) {
		pickComponent(s, items[0].stem, items[0].key);
		return;
	}
	s.tool('select');
	if (items.length === 0) return;
	s.ui.librarySelection = items;
	s.libraryFocus = focus;
}

/** Name of the section or category a component is in, or null when it does not exist. */
export function sectionOf(s: AppSession, item: LibraryRef): string | null {
	return categoryForComponent(s.libs, item.stem, item.key);
}

/** Only the project library shows its sections: moving within another one changes nothing. */
export function canMoveComponents(
	s: AppSession,
	items: LibraryRef[],
	destStem: string,
	section: string
): boolean {
	return (
		items.every((c) => isWritable(s, c.stem)) &&
		items.some(
			(c) => c.stem !== destStem || (destStem === 'project' && sectionOf(s, c) !== section)
		)
	);
}

export function revealLibraryItem(s: AppSession, stem: string, key: string) {
	s.rightCollapsed = false;
	s.rightTab = 'library';
	s.expandedUserLibs = { ...s.expandedUserLibs, [stem]: true };
	expandLibGroup(s, libGroupForStem(s, stem));
	const cat = categoryForComponent(s.libs, stem, key);
	if (cat) {
		s.expandedLibCats = { ...s.expandedLibCats, [libraryCatKey(stem, cat)]: true };
	}
	s.libraryFocus = { stem, key };
	s.libraryReveal += 1;
}

export function selectSelectedLibraryComponent(s: AppSession) {
	const stem = s.status.selected_library_stem;
	const key = s.status.selected_library_key;
	if (!stem || !key) return;
	revealLibraryItem(s, stem, key);
}

function expandLibGroup(s: AppSession, group: 'project' | 'user' | 'builtin') {
	if (s.expandedLibGroups[group]) return;
	s.expandedLibGroups = { ...s.expandedLibGroups, [group]: true };
}

function libGroupForStem(s: AppSession, stem: string): 'project' | 'user' | 'builtin' {
	if (stem === 'project') return 'project';
	const kind = s.libs.find((l) => l.stem === stem)?.kind;
	if (kind === 'builtin') return 'builtin';
	if (kind === 'project') return 'project';
	return 'user';
}

export function createComponentFromSelection(s: AppSession, target: string) {
	if (!s.engine) return;
	const created = { stem: '', key: '' };
	s.engine.mutate((app) => {
		const json = app.create_component_from_selection(target, s.t.newComponent);
		if (!json) return;
		try {
			const parsed = JSON.parse(json) as { stem?: string; key?: string };
			if (parsed.stem && parsed.key) {
				created.stem = parsed.stem;
				created.key = parsed.key;
			}
		} catch {
			/* ignore */
		}
	});
	if (created.stem && created.key) {
		revealLibraryItem(s, created.stem, created.key);
		const warn = s.engine.query((app) =>
			app.local_component_uses_nonzero_layers(created.stem, created.key)
		);
		if (warn) s.dialogs.open({ kind: 'componentLayerWarning' });
	}
}

export function enterComponentEdit(s: AppSession, stem: string, key: string) {
	s.ui.ctxMenu = null;
	s.rightTab = 'library';
	s.engine?.mutate((app) => {
		app.enter_component_edit(stem, key);
	});
}

export function editSelectedComponent(s: AppSession) {
	s.rightTab = 'library';
	s.engine?.mutate((app) => {
		app.edit_selected_component();
	});
}

export function saveComponentEdit(s: AppSession) {
	if (!s.engine) return;
	const warn = s.engine.query((app) => app.editing_local_component_uses_nonzero_layers());
	s.engine.mutate((app) => {
		app.save_component_edit();
	});
	if (warn) s.dialogs.open({ kind: 'componentLayerWarning' });
}

export function cancelComponentEdit(s: AppSession) {
	s.engine?.mutate((app) => {
		app.cancel_component_edit();
	});
}

export function beginRenameComponent(s: AppSession, stem: string, key: string) {
	s.ui.ctxMenu = null;
	s.ui.editingLibraryField = { stem, key, field: 'name' };
	s.ui.libraryFocus = { stem, key };
}

export function beginEditComponentKey(s: AppSession, stem: string, key: string) {
	s.ui.ctxMenu = null;
	s.ui.editingLibraryField = { stem, key, field: 'key' };
	s.ui.libraryFocus = { stem, key };
}

export function renameComponent(s: AppSession, stem: string, key: string, name: string) {
	s.engine?.mutate((app) => {
		app.rename_component(stem, key, name);
	});
	s.editingLibraryField = null;
}

export function renameComponentKey(s: AppSession, stem: string, key: string, newKey: string) {
	let ok = false;
	s.engine?.mutate((app) => {
		ok = app.rename_component_key(stem, key, newKey);
	});
	s.editingLibraryField = null;
	if (ok) s.libraryFocus = { stem, key: newKey.trim() };
}

export function moveComponents(
	s: AppSession,
	items: LibraryRef[],
	destStem: string,
	section: string
) {
	if (!canMoveComponents(s, items, destStem, section)) return;
	let moved: LibraryRef[] = [];
	s.engine?.mutate((app) => {
		moved = JSON.parse(app.move_components(JSON.stringify(items), destStem, section));
	});
	if (moved.length === 0) return;
	s.tool('select');
	const changedLibrary = items.some((c) => c.stem !== destStem);
	if (changedLibrary) revealLibraryItem(s, moved[0].stem, moved[0].key);
	else s.libraryFocus = moved[0];
	s.ui.librarySelection = moved;
}

export function createSection(s: AppSession) {
	s.ui.ctxMenu = null;
	let name = '';
	s.engine?.mutate((app) => {
		name = app.create_section(s.t.newSection);
	});
	if (!name) return;
	expandLibGroup(s, 'project');
	s.expandedLibCats = { ...s.expandedLibCats, [libraryCatKey('project', name)]: true };
	beginRenameSection(s, name);
}

export function beginRenameSection(s: AppSession, name: string) {
	s.ui.ctxMenu = null;
	s.ui.editingSection = name;
}

export function renameSection(s: AppSession, name: string, newName: string) {
	s.ui.editingSection = null;
	const next = newName.trim();
	let ok = false;
	s.engine?.mutate((app) => {
		ok = app.rename_section(name, next);
	});
	if (!ok) return;
	const open = s.expandedLibCats[libraryCatKey('project', name)] ?? false;
	s.expandedLibCats = { ...s.expandedLibCats, [libraryCatKey('project', next)]: open };
}

export function deleteSection(s: AppSession, name: string) {
	s.ui.ctxMenu = null;
	s.engine?.mutate((app) => {
		app.delete_section(name);
	});
}

export function requestDeleteComponent(s: AppSession, stem: string, key: string) {
	s.ui.ctxMenu = null;
	s.dialogs.open({ kind: 'deleteComponent', stem, key });
}

export function confirmDeleteComponent(s: AppSession, stem: string, key: string) {
	s.dialogs.close();
	s.engine?.mutate((app) => {
		app.delete_component(stem, key);
	});
	if (s.libraryFocus?.stem === stem && s.libraryFocus?.key === key) {
		s.libraryFocus = null;
	}
}

export function cancelDeleteComponent(s: AppSession) {
	if (s.dialogs.dialog?.kind === 'deleteComponent') s.dialogs.close();
}

export function createUserLibrary(s: AppSession) {
	s.ui.ctxMenu = null;
	s.ui.closeMenu();
	let stem = '';
	s.engine?.mutate((app) => {
		stem = app.create_user_library(s.t.newLibrary);
	});
	if (!stem) return;
	s.rightTab = 'library';
	s.expandedUserLibs = { ...s.expandedUserLibs, [stem]: true };
	expandLibGroup(s, 'user');
	beginRenameLibrary(s, stem);
}

export function beginRenameLibrary(s: AppSession, stem: string) {
	if (stem === 'project') return;
	s.ui.ctxMenu = null;
	s.ui.editingLibraryTitle = stem;
}

export function renameLibrary(s: AppSession, stem: string, title: string) {
	let next = stem;
	s.engine?.mutate((app) => {
		const renamed = app.rename_library(stem, title);
		if (renamed) next = renamed;
	});
	s.editingLibraryTitle = null;
	if (next !== stem) {
		const expanded = { ...s.expandedUserLibs };
		expanded[next] = expanded[stem] ?? true;
		delete expanded[stem];
		s.expandedUserLibs = expanded;
	}
}

export function requestDeleteLibrary(s: AppSession, stem: string) {
	s.ui.ctxMenu = null;
	s.dialogs.open({ kind: 'deleteLibrary', stem });
}

export function confirmDeleteLibrary(s: AppSession, stem: string) {
	s.dialogs.close();
	s.engine?.mutate((app) => {
		if (stem === 'project') app.clear_project_library();
		else app.remove_user_library(stem);
	});
	if (stem !== 'project') {
		const expanded = { ...s.expandedUserLibs };
		delete expanded[stem];
		s.expandedUserLibs = expanded;
	}
}

export function cancelDeleteLibrary(s: AppSession) {
	if (s.dialogs.dialog?.kind === 'deleteLibrary') s.dialogs.close();
}
