import { releaseFocus, TEXT_FIELD } from '../lib/focus';
import { decodeProject } from '../lib/shareCodec';
import { HeldKeys } from '../canvas/heldKeys.svelte';
import type { Locale } from '../i18n';
import { listenOpenedFiles } from '../desktop/files';
import { registerSystemFonts } from '../desktop/systemFonts';
import { Library } from '../library/library.svelte';
import { ProSession } from '../pro/proSession.svelte';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { Autosave } from './autosave';
import { Dialogs } from './dialogs.svelte';
import { Edit } from './edit';
import { Engine, loadWasm } from './engine.svelte';
import { INITIAL_STATUS } from './engineTypes';
import { Files } from './files.svelte';
import { Layers } from './layers';
import { hasProjectSettings, loadSession, saveSession, type SavedSession } from './savedSession';
import { Settings, type Theme } from './settings.svelte';
import { Sheets } from './sheets.svelte';
import { runShortcut } from './shortcuts';
import { UiState } from './uiState.svelte';
import { loadUserLibraries, saveUserLibraries } from './userLibraries';

/** The whole app: the engine, and the parts of the interface that drive it. */
export class AppSession {
	readonly #saved = loadSession();
	readonly #autosave = new Autosave(() => this.#save());
	/** `null` until the wasm module is loaded. */
	engine = $state.raw<Engine | null>(null);
	readonly settings = new Settings(this.#saved);
	readonly ui = new UiState();
	readonly heldKeys = new HeldKeys(this);
	readonly dialogs = new Dialogs();
	readonly files = new Files(this, this.#saved?.name);
	readonly edit = new Edit(this);
	readonly sheets = new Sheets(this, this.#saved?.splitRatio);
	readonly layers = new Layers(this);
	readonly library = new Library(this);
	readonly pro = new ProSession(this);

	get t() {
		return this.settings.t;
	}

	get status() {
		return this.engine?.status ?? INITIAL_STATUS;
	}

	setLocale(locale: Locale) {
		this.settings.locale = locale;
		this.engine?.query((wasm) => wasm.set_locale(locale));
		this.schedulePersist();
	}

	setTheme(theme: Theme) {
		this.settings.theme = theme;
		this.library.clearDrawings();
		this.engine?.draw((wasm) => wasm.set_theme(theme));
		this.schedulePersist();
	}

	schedulePersist() {
		this.#autosave.schedule();
	}

	/** Back to the selection tool: no library component is in hand, selected or focused. */
	releaseComponent() {
		this.edit.setTool('select');
		// A focused one would still look selected, and take Delete.
		releaseFocus();
	}

	onKeyDown = (e: KeyboardEvent) => {
		if (this.dialogs.current || e.defaultPrevented) return;
		if (e.target instanceof Element && e.target.closest(TEXT_FIELD)) return;
		if (runShortcut(this, e)) {
			e.preventDefault();
			return;
		}
		if (this.engine?.query((wasm) => wasm.key(e.key, e.metaKey || e.ctrlKey))) {
			e.preventDefault();
			this.engine.update();
		}
	};

	// Start

	async start() {
		const wasm = await loadWasm();
		this.#setEngine(wasm, loadUserLibraries());
		await registerSystemFonts(wasm);
		await this.pro.load();
		await this.#openFirstProject();
		this.#autosave.start();
	}

	/** What the app has been asked to open, or what was open the last time. */
	async #openFirstProject() {
		const saved = this.#saved;
		if (saved) {
			this.engine?.mutate((wasm) => wasm.set_hide_component_origin(saved.hideComponentOrigin));
		}
		if (await listenOpenedFiles(this.files)) return;
		const shared = takeSharedProject();
		if (shared) await this.#openShared(shared);
		else if (saved) this.#restore(saved);
		else this.files.markSaved();
	}

	async #openShared(code: string) {
		try {
			this.files.open('shared.fcd', await decodeProject(code));
		} catch (error) {
			this.dialogs.showError(error);
			this.files.markSaved();
		}
	}

	/** Go on with another build of the engine, from where this one is. */
	async replaceEngine(wasm: WasmApp) {
		await registerSystemFonts(wasm);
		const session = this.#capture();
		const libraries = this.engine?.query((old) => old.user_libraries_blob());
		this.#setEngine(wasm, libraries ?? loadUserLibraries());
		if (session) this.#restore(session);
	}

	#setEngine(wasm: WasmApp, userLibraries: string) {
		wasm.set_locale(this.settings.locale);
		wasm.set_theme(this.settings.theme);
		wasm.load_user_libraries(userLibraries);
		this.engine = new Engine(wasm, (librariesChanged) => {
			if (librariesChanged) this.library.clearDrawings();
			this.pro.syncCircuit();
			this.schedulePersist();
		});
		this.engine.refresh();
	}

	// Session

	#save() {
		const session = this.#capture();
		if (!session || !this.engine) return;
		saveSession(session);
		saveUserLibraries(this.engine.query((wasm) => wasm.user_libraries_blob()));
	}

	#capture(): SavedSession | null {
		if (!this.engine) return null;
		const { status, files, settings } = this;
		const pane = (i: 0 | 1) => ({
			sheetIndex: status.pane_sheets[i],
			zoom: status.pane_zoom[i],
			panX: status.pane_pan_x[i],
			panY: status.pane_pan_y[i]
		});
		return {
			version: 1,
			name: files.name,
			fcd: files.contents(),
			savedFcd: files.saved,
			tool: status.tool,
			layer: status.layer,
			snapEnable: status.snap_enable,
			showGrid: status.show_grid,
			hideComponentOrigin: status.hide_component_origin,
			theme: settings.theme,
			locale: settings.locale,
			split: status.split,
			splitRatio: this.sheets.splitRatio,
			panes: [pane(0), pane(1)]
		};
	}

	#restore(session: SavedSession) {
		try {
			this.engine?.mutate((wasm) => {
				wasm.load_fcd(session.fcd);
				wasm.set_split(session.split);
				for (const [i, { sheetIndex, zoom, panX, panY }] of session.panes.entries()) {
					if (i > 0 && !session.split) break;
					wasm.set_pane_sheet(i, sheetIndex);
					wasm.set_pane_view(i, zoom, panX, panY);
				}
				// The component that was about to be placed is not saved.
				wasm.set_tool(session.tool === 'component' ? 'select' : session.tool);
				wasm.set_layer(session.layer);
				if (!hasProjectSettings(session.fcd)) {
					wasm.set_snap_enable(session.snapEnable);
					wasm.set_show_grid(session.showGrid);
					wasm.set_hide_component_origin(session.hideComponentOrigin);
				}
			});
			this.files.name = session.name;
			this.files.saved = session.savedFcd;
		} catch (error) {
			this.dialogs.showError(error);
			this.files.markSaved();
		}
	}
}

/** The project in the address of the page, which is not opened again when the page is reloaded. */
function takeSharedProject(): string | null {
	const url = new URL(location.href);
	const project = url.searchParams.get('project');
	if (project) {
		url.searchParams.delete('project');
		history.replaceState(null, '', url);
	}
	return project;
}
