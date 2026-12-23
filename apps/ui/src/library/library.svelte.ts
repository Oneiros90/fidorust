import { SvelteSet } from 'svelte/reactivity';
import type { AppSession } from '../app/appSession.svelte';
import type { ComponentCursor, LibraryEntry, LibraryRef } from '../app/engineTypes';
import { fullName, PROJECT_LIBRARY, sameComponent } from './catalog';
import { LibraryDrag } from './drag.svelte';
import { PreviewCache } from './previewCache.svelte';

const IS_MAC = navigator.platform.includes('Mac');

/** Ids of the folders of the panel. */
export const folderId = {
	group: (name: 'project' | 'local' | 'builtin') => `group:${name}`,
	library: (stem: string) => `library:${stem}`,
	category: (stem: string, name: string) => `category:${stem}:${name}`
};

/** The panel of the libraries: what is open and selected in it, and its commands. */
export class Library {
	readonly openFolders = new SvelteSet<string>([
		folderId.group('project'),
		folderId.group('local'),
		folderId.group('builtin')
	]);
	/** Last component clicked or revealed. Shift+click extends the selection from here. */
	focused = $state.raw<LibraryRef | null>(null);
	/** Goes up when the panel has to scroll to the component in focus. */
	reveals = $state(0);
	#selection = $state.raw<LibraryRef[]>([]);
	/** Components selected together: at least two, or none. */
	readonly #selected = $derived.by(() => {
		const existing = this.#selection.filter((item) => this.categoryOf(item) !== null);
		return existing.length > 1 ? existing : [];
	});
	readonly drag: LibraryDrag;
	readonly previews = new PreviewCache(
		(name) => this.app.engine?.query((wasm) => wasm.component_preview_svg(name)) ?? ''
	);
	readonly #cursors = new Map<string, ComponentCursor>();

	constructor(private readonly app: AppSession) {
		this.drag = new LibraryDrag(app);
	}

	get list() {
		return this.app.engine?.libraries ?? [];
	}

	get selection() {
		return this.#selected;
	}

	set selection(items: LibraryRef[]) {
		this.#selection = items;
	}

	/** The drawings made so far are out of date. */
	clearDrawings() {
		this.previews.clear();
		this.#cursors.clear();
	}

	/** What is dragged over the interface, `null` when there is nothing to draw. */
	cursorOf(name: string): ComponentCursor | null {
		const { engine } = this.app;
		let cursor = this.#cursors.get(name);
		if (!cursor && engine) {
			cursor = JSON.parse(engine.query((wasm) => wasm.component_cursor_json(name)));
			this.#cursors.set(name, cursor!);
		}
		return cursor?.svg ? cursor : null;
	}

	/** The title of the project library is that of the project. */
	titleOf = ({ stem, title }: LibraryEntry): string =>
		stem === PROJECT_LIBRARY ? this.app.t.projectLibrary : title;

	/** Name of the section or category a component is in, `null` when it does not exist. */
	categoryOf({ stem, key }: LibraryRef): string | null {
		const categories = this.list.find((library) => library.stem === stem)?.categories;
		const holds = categories?.find((category) => category.components.some((c) => c.key === key));
		return holds?.name ?? null;
	}

	#isWritable({ stem }: LibraryRef): boolean {
		return this.list.some((library) => library.stem === stem && library.writable);
	}

	// Folders

	setOpen(id: string, open: boolean) {
		if (open) this.openFolders.add(id);
		else this.openFolders.delete(id);
	}

	openLibrary(stem: string) {
		const kind = this.list.find((library) => library.stem === stem)?.kind ?? 'local';
		this.openFolders.add(folderId.group(kind));
		this.openFolders.add(folderId.library(stem));
	}

	/** Open the folders a component is in, and scroll to it. */
	reveal(item: LibraryRef) {
		this.app.ui.showLibrary();
		this.openLibrary(item.stem);
		const category = this.categoryOf(item);
		if (category) this.openFolders.add(folderId.category(item.stem, category));
		this.focused = item;
		this.reveals += 1;
	}

	revealSelectedOnSheet = () => {
		const { selected_library_stem: stem, selected_library_key: key } = this.app.status;
		if (stem && key) this.reveal({ stem, key });
	};

	// Selection

	isSelected(item: LibraryRef): boolean {
		if (this.selection.length > 0) return this.selection.some((c) => sameComponent(c, item));
		return (
			this.app.status.pending_component === fullName(item) ||
			(this.focused !== null && sameComponent(this.focused, item))
		);
	}

	/** Take a component: it follows the pointer on the sheet until it is placed. */
	pick(item: LibraryRef) {
		this.app.engine?.mutate((wasm) => wasm.pick_component(fullName(item)));
		this.focused = item;
		this.selection = [];
	}

	/** Nothing is selected, or in hand, any more. */
	release() {
		this.focused = null;
		this.selection = [];
	}

	/** The pointer goes down on a component of the panel: select it, and get ready to drag it. */
	press(item: LibraryRef, e: PointerEvent) {
		// Ctrl+click is a right click on a Mac: the context menu event follows.
		if (IS_MAC && e.ctrlKey) return;
		if (this.#isWritable(item)) {
			if (e.shiftKey) return this.#extendSelection(item);
			if (e.metaKey || e.ctrlKey) return this.#toggleSelected(item);
		}
		if (this.selection.some((c) => sameComponent(c, item))) {
			// It may be the start of a drag of the whole selection.
			this.drag.start(this.selection, e, () => this.pick(item));
			return;
		}
		this.pick(item);
		this.drag.start([item], e);
	}

	#toggleSelected(item: LibraryRef) {
		const single = this.focused && this.#isWritable(this.focused) ? [this.focused] : [];
		const current = this.selection.length > 0 ? this.selection : single;
		const others = current.filter((c) => !sameComponent(c, item));
		this.#select(others.length < current.length ? others : [...current, item], item);
	}

	#extendSelection(to: LibraryRef) {
		const from = this.focused ?? to;
		const shown = componentsShown().filter((c) => this.#isWritable(c));
		const ends = [from, to].map((end) => shown.findIndex((c) => sameComponent(c, end)));
		const range = ends.includes(-1) ? [to] : shown.slice(Math.min(...ends), Math.max(...ends) + 1);
		this.#select(range, from);
	}

	/** One component is picked as with a click. More are only selected: none is in hand. */
	#select(items: LibraryRef[], focused: LibraryRef) {
		if (items.length === 1) {
			this.pick(items[0]);
			return;
		}
		this.app.edit.setTool('select');
		if (items.length === 0) return;
		this.selection = items;
		this.focused = focused;
	}

	/** The menu is for the whole selection, or for this component without picking it. */
	openContextMenu(at: MouseEvent, item: LibraryRef) {
		if (!this.selection.some((c) => sameComponent(c, item))) this.app.edit.setTool('select');
		this.app.ui.openContextMenu(at, { kind: 'component', ...item });
		this.focused = item;
	}

	// Components

	createFromSelection(stem: string) {
		const { engine, t } = this.app;
		const json = engine?.mutate((wasm) =>
			wasm.create_component_from_selection(stem, t.newComponent)
		);
		if (!engine || !json) return;
		const created: LibraryRef = JSON.parse(json);
		this.reveal(created);
		const warn = engine.query((wasm) =>
			wasm.local_component_uses_nonzero_layers(created.stem, created.key)
		);
		if (warn) this.#warnAboutLayers();
	}

	editComponent({ stem, key }: LibraryRef) {
		this.app.ui.rightTab = 'library';
		this.app.engine?.mutate((wasm) => wasm.enter_component_edit(stem, key));
	}

	editSelectedOnSheet = () => {
		this.app.ui.rightTab = 'library';
		this.app.engine?.mutate((wasm) => wasm.edit_selected_component());
	};

	saveComponentEdit = () => {
		const { engine } = this.app;
		const warn = engine?.query((wasm) => wasm.editing_local_component_uses_nonzero_layers());
		engine?.mutate((wasm) => wasm.save_component_edit());
		if (warn) this.#warnAboutLayers();
	};

	cancelComponentEdit = () => {
		this.app.engine?.mutate((wasm) => wasm.cancel_component_edit());
	};

	/** A component is not placed inside itself, not even with another one around it. */
	warnAboutNesting() {
		const { dialogs, t } = this.app;
		dialogs.open({
			kind: 'message',
			title: t.componentNestingTitle,
			body: t.componentNestingBody
		});
	}

	/** Other programs draw a component with the layer of its instance only from layer 0. */
	#warnAboutLayers() {
		const { dialogs, t } = this.app;
		dialogs.open({
			kind: 'message',
			title: t.componentLayerWarningTitle,
			body: t.componentLayerWarningBody
		});
	}

	beginRename(item: LibraryRef, field: 'name' | 'key') {
		this.app.ui.rename({ kind: 'component', ...item, field });
		this.focused = item;
	}

	renameComponent({ stem, key }: LibraryRef, name: string) {
		this.app.engine?.mutate((wasm) => wasm.rename_component(stem, key, name));
	}

	changeComponentKey({ stem, key }: LibraryRef, newKey: string) {
		const { engine } = this.app;
		const changed = engine?.mutate((wasm) => wasm.rename_component_key(stem, key, newKey));
		if (changed) this.focused = { stem, key: newKey.trim() };
	}

	askToDeleteComponent({ stem, key }: LibraryRef) {
		const { engine, dialogs, t } = this.app;
		dialogs.confirm({
			title: t.deleteComponentTitle,
			body: t.deleteComponentBody,
			action: t.delete,
			danger: true,
			onConfirm: () => {
				engine?.mutate((wasm) => wasm.delete_component(stem, key));
				if (this.focused && sameComponent(this.focused, { stem, key })) this.focused = null;
			}
		});
	}

	/** Whether some of `items` would change place. */
	canMove(items: LibraryRef[], stem: string, section: string): boolean {
		// Only the project library shows its sections.
		const moves = (item: LibraryRef) =>
			item.stem !== stem || (stem === PROJECT_LIBRARY && this.categoryOf(item) !== section);
		return items.every((item) => this.#isWritable(item)) && items.some(moves);
	}

	moveComponents(items: LibraryRef[], stem: string, section: string) {
		if (!this.canMove(items, stem, section)) return;
		const json = this.app.engine?.mutate((wasm) =>
			wasm.move_components(JSON.stringify(items), stem, section)
		);
		const moved: LibraryRef[] = JSON.parse(json ?? '[]');
		if (moved.length === 0) return;
		this.app.edit.setTool('select');
		if (items.some((item) => item.stem !== stem)) this.reveal(moved[0]);
		else this.focused = moved[0];
		this.selection = moved;
	}

	// Sections of the project library

	createSection() {
		const { engine, ui, t } = this.app;
		const name = engine?.mutate((wasm) => wasm.create_section(t.newSection));
		if (!name) return;
		this.openFolders.add(folderId.group('project'));
		this.openFolders.add(folderId.category(PROJECT_LIBRARY, name));
		ui.rename({ kind: 'section', name });
	}

	renameSection(name: string, newName: string) {
		const next = newName.trim();
		if (!this.app.engine?.mutate((wasm) => wasm.rename_section(name, next))) return;
		const open = this.openFolders.has(folderId.category(PROJECT_LIBRARY, name));
		this.setOpen(folderId.category(PROJECT_LIBRARY, next), open);
	}

	deleteSection(name: string) {
		this.app.engine?.mutate((wasm) => wasm.delete_section(name));
	}

	// User libraries

	createLibrary() {
		const { engine, ui, t } = this.app;
		const stem = engine?.mutate((wasm) => wasm.create_user_library(t.newLibrary));
		if (!stem) return;
		this.openLibrary(stem);
		ui.rename({ kind: 'library', stem });
	}

	renameLibrary(stem: string, title: string) {
		this.app.engine?.mutate((wasm) => wasm.rename_library(stem, title));
	}

	askToDeleteLibrary(stem: string) {
		const { engine, dialogs, t } = this.app;
		const project = stem === PROJECT_LIBRARY;
		dialogs.confirm({
			title: project ? t.deleteProjectLibraryTitle : t.deleteUserLibraryTitle,
			body: project ? t.deleteProjectLibraryBody : t.deleteUserLibraryBody,
			action: t.delete,
			danger: true,
			onConfirm: () => {
				engine?.mutate((wasm) =>
					project ? wasm.clear_project_library() : wasm.remove_user_library(stem)
				);
				this.openFolders.delete(folderId.library(stem));
			}
		});
	}
}

/** Components of the panel, top to bottom, except those in closed folders. */
function componentsShown(): LibraryRef[] {
	const items = document.querySelectorAll<HTMLElement>('#library-tree [data-lib-key]');
	return Array.from(items)
		.filter((el) => !el.closest('details:not([open])'))
		.map((el) => ({ stem: el.dataset.libStem ?? '', key: el.dataset.libKey ?? '' }));
}
