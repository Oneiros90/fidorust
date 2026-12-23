import { untrack } from 'svelte';
import type { ExportFormat } from '../export/options';
import { download } from '../lib/download';
import { releaseFocus } from '../lib/focus';
import type { Example } from '../lib/examples';
import { encodeProject, looksLikeFcd, shareUrl } from '../lib/shareCodec';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import type { AppSession } from './appSession.svelte';
import { addRecentProject, loadRecentProjects, type RecentProject } from './recentProjects';

export type OpenedFile = { name: string; data: Uint8Array };

const NEW_PROJECT = 'untitled.fcd';

const isProject = ({ name }: { name: string }) => /\.fcd$/i.test(name);
const isLibrary = ({ name }: { name: string }) => /\.fcl$/i.test(name);

/** The files picked in a dialog of the browser, which can then be picked again. */
async function takePicked(input: HTMLInputElement): Promise<OpenedFile[]> {
	const files = [...(input.files ?? [])];
	input.value = '';
	return readFiles(files);
}

function readFiles(files: File[]): Promise<OpenedFile[]> {
	return Promise.all(
		files.map(async (file) => ({
			name: file.name,
			data: new Uint8Array(await file.arrayBuffer())
		}))
	);
}

/** The project as a file: what it is called, and what of it is not saved. */
export class Files {
	name = $state(NEW_PROJECT);
	recent = $state.raw(loadRecentProjects());
	/** Contents when it was last opened or saved. */
	saved = $state.raw('');
	/** They open the file dialogs of the browser. */
	projectPicker: HTMLInputElement | undefined;
	libraryPicker: HTMLInputElement | undefined;

	/** Whether there is something to lose. */
	dirty = $derived.by(() => {
		const engine = this.app.engine;
		if (!engine) return false;
		// The status changes whenever the pointer moves, and comparing the project takes longer.
		void engine.revision;
		return untrack(() => engine.status.editing_component_dirty) || this.contents() !== this.saved;
	});

	title = $derived(this.dirty ? `*${this.name}` : this.name);

	constructor(
		private readonly app: AppSession,
		name = NEW_PROJECT
	) {
		this.name = name;
	}

	contents(): string {
		return this.app.engine?.query((wasm) => wasm.save_fcd()) ?? '';
	}

	markSaved() {
		this.saved = this.contents();
		this.app.schedulePersist();
	}

	// Projects

	askForNew = () => {
		const { dirty, app } = this;
		if (!dirty) {
			this.new();
			return;
		}
		app.dialogs.confirm({
			title: app.t.unsavedTitle,
			body: app.t.discardChanges,
			action: app.t.ok,
			onConfirm: this.new
		});
	};

	new = () => {
		this.app.engine?.mutate((wasm) => wasm.new_doc());
		this.app.library.selection = [];
		this.name = NEW_PROJECT;
		this.markSaved();
	};

	pickProject = () => this.projectPicker?.click();

	onProjectPicked = async (e: Event & { currentTarget: HTMLInputElement }) => {
		const [file] = await takePicked(e.currentTarget);
		if (file) this.#askToOpen(file.name, file.data);
	};

	openExample({ file, fcd }: Example) {
		this.#askToOpen(file, fcd);
	}

	openRecent({ name, fcd }: RecentProject) {
		this.#askToOpen(name, fcd);
	}

	openFromClipboard = async () => {
		const text = await navigator.clipboard.readText();
		if (looksLikeFcd(text)) this.#askToOpen('clipboard.fcd', text);
		else this.app.dialogs.showError(this.app.t.clipboardNotFcd);
	};

	/** Open a project and add libraries, the ones there are. Returns whether there are any. */
	openAll(files: OpenedFile[], { replace = false } = {}): boolean {
		const project = files.find(isProject);
		const libraries = files.filter(isLibrary);
		const importLibraries = () => this.importLibraries(libraries);
		if (project && replace) {
			this.open(project.name, project.data);
			importLibraries();
		} else if (project) {
			this.#askToOpen(project.name, project.data, importLibraries);
		} else if (libraries.length > 0) {
			if (replace) this.new();
			importLibraries();
		}
		return project !== undefined || libraries.length > 0;
	}

	onDragOver = (e: DragEvent) => {
		if (e.dataTransfer?.types.includes('Files')) e.preventDefault();
	};

	onDrop = async (e: DragEvent) => {
		e.preventDefault();
		const files = [...(e.dataTransfer?.files ?? [])];
		this.openAll(await readFiles(files.filter((file) => isProject(file) || isLibrary(file))));
	};

	open(name: string, fcd: string | Uint8Array) {
		const load = (wasm: WasmApp) =>
			typeof fcd === 'string' ? wasm.load_fcd(fcd) : wasm.load_fcd_bytes(fcd);
		if (!this.#load(load)) return;
		this.app.library.selection = [];
		this.name = name;
		this.markSaved();
		this.#remember();
	}

	/** Add the sheets of another project to this one. */
	#include(fcd: string | Uint8Array) {
		this.#load((wasm) =>
			typeof fcd === 'string' ? wasm.import_fcd(fcd) : wasm.import_fcd_bytes(fcd)
		);
	}

	/** Open a project, or add its sheets to this one when it would be lost. Then call `after`. */
	#askToOpen(name: string, fcd: string | Uint8Array, after = () => {}) {
		const open = () => {
			this.open(name, fcd);
			after();
		};
		if (!this.dirty) {
			open();
			return;
		}
		const include = () => {
			this.#include(fcd);
			after();
		};
		this.app.dialogs.open({ kind: 'openProject', onOpen: open, onInclude: include });
	}

	/** Returns whether it has been loaded. */
	#load(load: (wasm: WasmApp) => unknown): boolean {
		const { engine, dialogs } = this.app;
		if (!engine) return false;
		// A text being edited is of the project that was open.
		releaseFocus();
		try {
			engine.mutate(load);
		} catch (error) {
			dialogs.showError(error);
			return false;
		}
		dialogs.close();
		const items = JSON.parse(engine.query((wasm) => wasm.unresolved_components_json()));
		if (items.length > 0) dialogs.open({ kind: 'unresolvedComponents', items });
		return true;
	}

	#remember() {
		this.recent = addRecentProject(this.recent, this.name, this.contents());
	}

	/** Save the component being edited, or the project in a file. */
	save = () => {
		if (!this.app.engine) return;
		if (this.app.status.editing_component) {
			this.app.library.saveComponentEdit();
			return;
		}
		const fcd = this.#portableContents();
		if (!this.name.endsWith('.fcd')) this.name = 'drawing.fcd';
		download(this.name, fcd, 'text/plain');
		this.markSaved();
		this.#remember();
	};

	/** The project, with the components of the user libraries that it needs. */
	#portableContents(): string {
		this.app.engine?.mutate((wasm) => wasm.fold_user_library_components());
		return this.contents();
	}

	// Libraries

	pickLibraries = () => this.libraryPicker?.click();

	onLibrariesPicked = async (e: Event & { currentTarget: HTMLInputElement }) => {
		this.importLibraries(await takePicked(e.currentTarget));
	};

	importLibraries(files: OpenedFile[]) {
		const { engine, library, dialogs } = this.app;
		for (const { name, data } of files) {
			try {
				const fcl = new TextDecoder().decode(data);
				const stem = engine?.mutate((wasm) => wasm.import_library(fcl, name));
				if (stem) library.openLibrary(stem);
			} catch (error) {
				dialogs.showError(error);
			}
		}
	}

	exportLibrary(stem: string) {
		const fcl = this.app.engine?.query((wasm) => wasm.export_library_fcl(stem));
		if (fcl) download(`${stem}.fcl`, fcl, 'text/plain');
	}

	// Share

	openExport(format: ExportFormat) {
		this.app.dialogs.open({ kind: 'export', format });
	}

	shareFcd = () => {
		if (!this.app.engine) return;
		this.app.dialogs.open({ kind: 'shareFcd', text: this.#portableContents() });
	};

	shareLink = async () => {
		const { engine, dialogs } = this.app;
		if (!engine) return;
		const fcd = this.#portableContents();
		dialogs.open({ kind: 'shareLink', url: null });
		try {
			const url = shareUrl(await encodeProject(fcd));
			// Unless it has been closed in the meantime.
			if (dialogs.current?.kind === 'shareLink') dialogs.open({ kind: 'shareLink', url });
		} catch (error) {
			dialogs.showError(error);
		}
	};
}
