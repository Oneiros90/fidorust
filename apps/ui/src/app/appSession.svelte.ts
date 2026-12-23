import { SvelteMap } from 'svelte/reactivity';
import type { Locale } from '../i18n';
import type { Example } from '../lib/examples';
import { loadRecents, type RecentEntry } from '../lib/recentFiles';
import { loadSession, type SessionState } from '../lib/sessionStore';
import { decodeProject } from '../lib/shareCodec';
import { parsePropForm, type PropPatch } from '../lib/propForm';
import { parseEdit } from '../lib/textEdit';
import { registerSystemMonospace } from '../lib/systemFonts';
import { defaultStatus } from './engineTypes';
import type { ComponentCursor, LibraryRef } from './engineTypes';
import type { LibGhost, Theme } from './types';
import { Engine } from './engine.svelte';
import { ProSession } from './pro.svelte';
import { Dialogs } from './dialogs.svelte';
import { Settings } from './settings.svelte';
import { UiState } from './uiState.svelte';
import * as files from './fileOps';
import * as exportOps from './exportOps';
import * as comps from './componentOps';
import { restoreSession as restoreSessionState, SessionPersist } from './persistSession';
import * as clip from './clipboardOps';
import * as share from './shareOps';
import * as edit from './editCommands';
import * as sheets from './sheetOps';
import { LibraryDragSession, getCursor } from './libraryDrag.svelte';
import { PreviewCache } from '../lib/previewCache';
import { APP_SHORTCUTS, runShortcuts } from './shortcuts';
import type { ExportFormat, ExportPreviewOpts } from '../lib/exportOptions';
import { startDesktopFileBridge } from '../lib/desktopFiles';
import { loadUserLibraries } from '../lib/userLibraries';
import { ensureLegacyPaneApi } from '../lib/wasmCompat';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';

export type { RecentEntry };
export type { LibGhost };

export type SheetSettingsValues = {
	gridX: number;
	gridY: number;
	snapX: number;
	snapY: number;
	showGrid: boolean;
	snapEnable: boolean;
};

export type DrawingDefaultsValues = {
	hideComponentOrigin: boolean;
	defaults: import('./engineTypes').PrimitiveDefaults;
};

export class AppSession {
	#session = loadSession();
	#persist = new SessionPersist(this);
	engine = $state<Engine | null>(null);
	settings = new Settings(
		() => this.engine,
		(theme) => {
			this.cursorCache.clear();
			this.previewCache.clear();
			this.engine?.query((app) => {
				app.set_theme(theme);
				app.render();
			});
			this.schedulePersist();
		},
		this.#session ? { locale: this.#session.locale, theme: this.#session.theme } : undefined
	);
	ui = new UiState();
	dialogs = new Dialogs();
	pro = new ProSession(this);
	fileHandleName = $state(this.#session?.name ?? 'untitled.fcd');
	filePicker: HTMLInputElement | undefined;
	libraryPicker: HTMLInputElement | undefined;
	libGhost = $state<LibGhost | null>(null);
	cursorCache = new SvelteMap<string, ComponentCursor>();
	previewCache = new PreviewCache();
	recents = $state<RecentEntry[]>(loadRecents());
	savedSnapshot = $state('');
	pendingDiscard: (() => void) | null = null;
	pendingInclude: (() => void) | null = null;
	#libraryDrag = new LibraryDragSession(this);
	#titleSig = '';
	#titleEpoch = $state(0);
	splitRatio = $state(this.#session?.splitRatio ?? 0.5);
	/** Right pane to fit once it has a real canvas size. Set when split view opens. */
	fitSplitPane: number | null = null;

	windowTitle = $derived.by(() => {
		void this.#titleEpoch;
		void this.savedSnapshot;
		const name = this.fileHandleName || 'untitled.fcd';
		return files.isDirty(this) ? `*${name}` : name;
	});

	/** Library components selected together: at least two, or none. */
	librarySelection = $derived.by(() => {
		const alive = this.ui.librarySelection.filter((c) => comps.sectionOf(this, c) !== null);
		return alive.length > 1 ? alive : [];
	});

	get locale() {
		return this.settings.locale;
	}
	get theme() {
		return this.settings.theme;
	}
	get t() {
		return this.settings.t;
	}
	get status() {
		return this.engine?.status ?? defaultStatus();
	}
	get layers() {
		return this.engine?.layers ?? { layers: [] };
	}
	get libs() {
		return this.engine?.libs ?? [];
	}
	get menu() {
		return this.ui.menu;
	}
	set menu(v) {
		this.ui.menu = v;
	}
	get ctxMenu() {
		return this.ui.ctxMenu;
	}
	set ctxMenu(v) {
		this.ui.ctxMenu = v;
	}
	get rightTab() {
		return this.ui.rightTab;
	}
	set rightTab(v) {
		this.ui.rightTab = v;
	}
	get rightCollapsed() {
		return this.ui.rightCollapsed;
	}
	set rightCollapsed(v) {
		this.ui.rightCollapsed = v;
	}
	get editingLayerName() {
		return this.ui.editingLayerName;
	}
	set editingLayerName(v) {
		this.ui.editingLayerName = v;
	}
	get editingSheetName() {
		return this.ui.editingSheetName;
	}
	set editingSheetName(v) {
		this.ui.editingSheetName = v;
	}
	get editingLibraryField() {
		return this.ui.editingLibraryField;
	}
	set editingLibraryField(v) {
		this.ui.editingLibraryField = v;
	}
	get editingLibraryTitle() {
		return this.ui.editingLibraryTitle;
	}
	set editingLibraryTitle(v) {
		this.ui.editingLibraryTitle = v;
	}
	get expandedUserLibs() {
		return this.ui.expandedUserLibs;
	}
	set expandedUserLibs(v) {
		this.ui.expandedUserLibs = v;
	}
	get expandedLibGroups() {
		return this.ui.expandedLibGroups;
	}
	set expandedLibGroups(v) {
		this.ui.expandedLibGroups = v;
	}
	get libraryFocus() {
		return this.ui.libraryFocus;
	}
	set libraryFocus(v) {
		this.ui.libraryFocus = v;
	}
	get expandedLibCats() {
		return this.ui.expandedLibCats;
	}
	set expandedLibCats(v) {
		this.ui.expandedLibCats = v;
	}
	get libraryReveal() {
		return this.ui.libraryReveal;
	}
	set libraryReveal(v) {
		this.ui.libraryReveal = v;
	}
	get error() {
		const d = this.dialogs.dialog;
		return d?.kind === 'error' ? d.message : '';
	}
	set error(msg: string) {
		if (msg) this.dialogs.open({ kind: 'error', message: msg });
		else if (this.dialogs.dialog?.kind === 'error') this.dialogs.close();
	}

	assetUrl = (path: string) => `${import.meta.env.BASE_URL}${path.replace(/^\//, '')}`;

	refresh = () => {
		this.engine?.refresh();
		this.syncTitleEpoch();
	};

	afterChange = () => {
		this.engine?.mutate(() => {});
	};

	syncTitleEpoch = () => {
		const s = this.engine?.status;
		const sig = s
			? `${s.can_undo}|${s.can_redo}|${s.n}|${Number(s.editing_component_dirty)}|${s.editing_component ?? ''}|${s.libs_rev}`
			: '';
		if (sig === this.#titleSig) return;
		this.#titleSig = sig;
		this.#titleEpoch += 1;
	};

	toggleMenu = (id: string) => this.ui.toggleMenu(id);
	closeMenu = () => this.ui.closeMenu();

	openContextMenu = (x: number, y: number) => {
		this.ui.menu = null;
		this.ui.editingLayerName = null;
		this.ui.editingLibraryField = null;
		this.ui.editingLibraryTitle = null;
		this.ui.ctxMenu = { kind: 'edit', x, y };
	};

	openLayerContextMenu = (x: number, y: number, index: number) => {
		this.ui.menu = null;
		this.ui.editingLayerName = null;
		this.ui.editingLibraryField = null;
		this.ui.editingLibraryTitle = null;
		this.ui.ctxMenu = { kind: 'layer', x, y, index };
		this.setLayer(index);
	};

	openLibraryItemContextMenu = (x: number, y: number, stem: string, key: string) => {
		// The menu acts on the whole selection, or on this component without picking it up.
		if (!this.librarySelection.some((c) => c.stem === stem && c.key === key)) this.tool('select');
		this.ui.menu = null;
		this.ui.editingLayerName = null;
		this.ui.editingLibraryField = null;
		this.ui.editingLibraryTitle = null;
		this.ui.ctxMenu = { kind: 'libraryItem', x, y, stem, key };
		this.ui.libraryFocus = { stem, key };
	};

	openLibraryContextMenu = (x: number, y: number, stem: string) => {
		this.ui.menu = null;
		this.ui.editingLayerName = null;
		this.ui.editingLibraryField = null;
		this.ui.editingLibraryTitle = null;
		this.ui.ctxMenu = { kind: 'library', x, y, stem };
	};

	openSectionContextMenu = (x: number, y: number, name: string) => {
		this.ui.menu = null;
		this.ui.editingLayerName = null;
		this.ui.editingLibraryField = null;
		this.ui.editingLibraryTitle = null;
		this.ui.ctxMenu = { kind: 'section', x, y, name };
	};

	libraryTitle = (stem: string) => {
		if (stem === 'project') return this.t.projectLibrary;
		return this.libs.find((l) => l.stem === stem)?.title ?? stem;
	};

	beginRenameLayer = (index: number) => {
		this.ui.ctxMenu = null;
		this.ui.editingLayerName = index;
	};

	applyTheme = () => this.settings.applyTheme();
	setLocale = (loc: Locale) => {
		this.settings.setLocale(loc);
		this.schedulePersist();
	};
	setTheme = (theme: Theme) => this.settings.setTheme(theme);

	init = async () => {
		this.applyTheme();
		const initWasm = (await import('../wasm/fidorust_wasm.js')).default;
		const { App } = await import('../wasm/fidorust_wasm.js');
		await initWasm();
		await this.adoptEngine(new App());
		await this.pro.load();
		const userLibs = loadUserLibraries();
		this.engine?.query((app) => {
			app.set_locale(this.locale);
			app.set_theme(this.theme);
			if (userLibs.length) app.load_user_libraries(JSON.stringify(userLibs));
			if (this.#session) {
				app.set_hide_component_origin(this.#session.hideComponentOrigin);
			}
		});
		this.refresh();
		const fromLaunch = await startDesktopFileBridge(this);
		if (!fromLaunch) {
			const project = new URLSearchParams(window.location.search).get('project');
			if (project) {
				const url = new URL(window.location.href);
				url.searchParams.delete('project');
				const search = url.searchParams.toString();
				history.replaceState(null, '', `${url.pathname}${search ? `?${search}` : ''}${url.hash}`);
				try {
					this.loadText(await decodeProject(project), 'shared.fcd');
				} catch (err) {
					this.error = String(err);
					this.markClean();
				}
			} else if (this.#session) {
				this.restoreSession(this.#session);
			} else {
				this.markClean();
			}
		}
		this.syncTitleEpoch();
		this.#persist.enabled = true;
		this.bindEngineRefresh();
		window.addEventListener('pagehide', this.flushPersist);
		document.addEventListener('visibilitychange', this.onVisibilityChange);
		this.schedulePersist();
	};

	bindEngineRefresh = () => {
		if (!this.engine) return;
		let libsRev = this.engine.libsRev;
		this.engine.onRefresh = () => {
			if (this.engine && this.engine.libsRev !== libsRev) {
				libsRev = this.engine.libsRev;
				this.cursorCache.clear();
				this.previewCache.clear();
			}
			this.syncTitleEpoch();
			this.schedulePersist();
		};
		this.pro.bindEngine();
	};

	adoptEngine = async (wasm: WasmApp) => {
		const prev = this.engine;
		const snap = prev
			? {
					fcd: prev.query((app) => app.save_fcd()),
					zoom: prev.status.zoom,
					panX: prev.status.pan_x,
					panY: prev.status.pan_y,
					tool: prev.status.tool,
					layer: prev.status.layer,
					hideComponentOrigin: prev.status.hide_component_origin
				}
			: null;
		this.engine = new Engine(ensureLegacyPaneApi(wasm));
		await registerSystemMonospace(this.engine.app);
		const userLibs = loadUserLibraries();
		this.engine.query((app) => {
			app.set_locale(this.locale);
			app.set_theme(this.theme);
			if (userLibs.length) app.load_user_libraries(JSON.stringify(userLibs));
		});
		if (snap) {
			this.engine.mutate((app) => {
				app.load_fcd(snap.fcd);
				app.set_view(snap.zoom, snap.panX, snap.panY);
				const tool = snap.tool === 'component' || snap.tool === 'macro' ? 'select' : snap.tool;
				app.set_tool(tool);
				app.set_layer(snap.layer);
				app.set_hide_component_origin(snap.hideComponentOrigin);
			});
		} else {
			this.engine.app.render();
		}
		this.bindEngineRefresh();
		this.refresh();
	};

	restoreFreeEngine = async () => {
		const initWasm = (await import('../wasm/fidorust_wasm.js')).default;
		const { App } = await import('../wasm/fidorust_wasm.js');
		await initWasm();
		await this.adoptEngine(new App());
	};

	restoreSession = (session: SessionState) => restoreSessionState(this, session);

	schedulePersist = () => this.#persist.schedule();

	flushPersist = () => this.#persist.flush();

	onVisibilityChange = () => this.#persist.onVisibilityChange();

	persistNow = () => this.#persist.persistNow();

	onKey = (e: KeyboardEvent) => {
		if (
			e.key === 'Escape' &&
			(this.dialogs.dialog?.kind === 'deleteLayer' ||
				this.dialogs.dialog?.kind === 'deleteComponent' ||
				this.dialogs.dialog?.kind === 'deleteLibrary')
		) {
			this.dialogs.close();
			e.preventDefault();
			return;
		}
		if (this.dialogs.isOpen) return;
		if (e.defaultPrevented) return;
		const target = e.target as HTMLElement | null;
		if (target?.closest('input, textarea, select, [contenteditable]')) return;
		runShortcuts(this, e, APP_SHORTCUTS);
		if (e.defaultPrevented) return;
		const meta = e.metaKey || e.ctrlKey;
		if (this.engine?.query((app) => app.key(e.key, meta))) {
			e.preventDefault();
			this.engine.query((app) => {
				app.render();
			});
			this.engine.refresh();
		}
	};

	onDragOver = files.onDragOver;
	onDropFile = (e: DragEvent) => files.onDropFile(this, e);

	/** Back to the selection tool: no library component is in hand, selected or focused. */
	releaseComponent = () => {
		this.tool('select');
		// A focused item would still look selected and take Delete.
		(document.activeElement as HTMLElement | null)?.blur();
	};

	tool = (id: string) => {
		this.engine?.query((app) => {
			app.set_tool(id);
		});
		if (id !== 'component') {
			this.libraryFocus = null;
			this.ui.librarySelection = [];
		}
		if (id === 'text') {
			const txt = prompt(this.t.textPrompt, 'TEXT');
			if (txt)
				this.engine?.query((app) => {
					app.set_pending_text(txt);
				});
		}
		this.afterChange();
	};

	openAbout = () => this.dialogs.open({ kind: 'about' });
	openTechnologies = () => this.dialogs.open({ kind: 'technologies' });
	openProjectSettings = (section?: import('./projectSettings').ProjectSettingsSection) =>
		this.dialogs.open({ kind: 'projectSettings', section });

	hoverPane = (pane: number) => sheets.hoverPane(this, pane);
	toggleSplit = () => sheets.toggleSplit(this);
	selectSheet = (pane: number, index: number) => sheets.selectSheet(this, pane, index);
	addSheet = (pane: number) => sheets.addSheet(this, pane);
	duplicateSheet = (pane: number, index: number) => sheets.duplicateSheet(this, pane, index);
	renameSheet = (index: number, name: string) => sheets.renameSheet(this, index, name);
	beginRenameSheet = (pane: number, index: number) => sheets.beginRenameSheet(this, pane, index);
	reorderSheets = (from: number, to: number) => sheets.reorderSheets(this, from, to);
	requestDeleteSheet = (index: number) => sheets.requestDeleteSheet(this, index);
	confirmDeleteSheet = () => sheets.confirmDeleteSheet(this);
	cancelDeleteSheet = () => sheets.cancelDeleteSheet(this);
	openSheetSettings = (pane: number, index: number) => sheets.openSheetSettings(this, pane, index);
	openSheetContextMenu = (x: number, y: number, pane: number, index: number) =>
		sheets.openSheetContextMenu(this, x, y, pane, index);
	openToolContextMenu = (x: number, y: number, toolId: string) => {
		this.closeMenu();
		this.ui.ctxMenu = { kind: 'tool', x, y, toolId };
	};
	applySheetSettings = (v: SheetSettingsValues) => sheets.applySheetSettings(this, v);
	applyDrawingDefaults = (v: DrawingDefaultsValues) => sheets.applyDrawingDefaults(this, v);

	openProperties = () => {
		if (!this.engine || this.status.selected === 0) return;
		const fields = parsePropForm(this.engine.query((app) => app.selection_props_form_json()));
		this.dialogs.open({ kind: 'properties', fields });
	};

	/** Edit the label of the selected object, creating it when there is none. */
	beginRename = () => {
		if (!this.engine || this.ui.textEdit) return;
		let raw = 'null';
		this.engine.mutate((app) => {
			raw = app.begin_label_edit();
		});
		const edit = parseEdit(raw);
		if (edit) this.ui.textEdit = { ...edit, pane: this.status.active_pane ?? 0 };
	};

	openAutoroute = () => {
		if (!this.engine || this.status.selected === 0) return;
		this.dialogs.open({ kind: 'autoroute' });
	};

	applyProperties = (patch: PropPatch) => {
		if (!this.engine) return;
		try {
			this.engine.mutate((app) => {
				app.apply_selection_props(JSON.stringify(patch));
			});
		} catch (e) {
			this.error = e instanceof Error ? e.message : String(e);
		}
		if (this.dialogs.dialog?.kind === 'properties') this.dialogs.close();
	};

	setLayer = (n: number) => {
		this.engine?.mutate((app) => {
			app.set_layer(n);
		});
	};

	isDirty = () => files.isDirty(this);
	markClean = () => {
		files.markClean(this);
		this.schedulePersist();
	};
	rememberCurrent = (name: string) => files.rememberCurrent(this, name);
	confirmDiscard = (action: () => void) => files.confirmDiscard(this, action);
	acceptDiscard = () => files.acceptDiscard(this);
	acceptIncludeFcd = () => files.acceptIncludeFcd(this);
	cancelDiscard = () => files.cancelDiscard(this);
	loadBytes = (bytes: Uint8Array, name: string) => files.loadBytes(this, bytes, name);
	loadText = (text: string, name: string) => files.loadText(this, text, name);
	openExample = (ex: Example) => files.openExample(this, ex);
	openFile = () => files.openFile(this);
	onPickedFile = (e: Event) => files.onPickedFile(this, e);
	onPickedLibraries = (e: Event) => files.onPickedLibraries(this, e);
	openRecent = (entry: RecentEntry) => files.openRecent(this, entry);
	requestNewDoc = () => files.requestNewDoc(this);
	newDoc = () => files.newDoc(this);
	saveFile = () => files.saveFile(this);
	importLibrary = () => files.importLibrary(this);
	exportLibrary = (stem: string) => files.exportLibrary(this, stem);
	openExport = (format: ExportFormat) => files.openExport(this, format);
	confirmExport = (opts: ExportPreviewOpts, svg: string) =>
		exportOps.confirmExport(this, opts, svg);
	copyFcd = () => clip.copyFcd(this);
	cutFcd = () => clip.cutFcd(this);
	pasteFcd = () => clip.pasteFcd(this);
	pasteNewDoc = () => clip.pasteNewDoc(this);
	openShareLink = () => share.openShareLink(this);
	openShareFcd = () => share.openShareFcd(this);
	closeShare = () => share.closeShare(this);
	doDelete = () => edit.doDelete(this);
	doUndo = () => edit.doUndo(this);
	doRedo = () => edit.doRedo(this);
	doRotate = () => edit.doRotate(this);
	doMirror = () => edit.doMirror(this);
	doSplit = () => edit.doSplit(this);
	doToggleCommonNode = () => edit.doToggleCommonNode(this);
	doSelectAll = () => edit.doSelectAll(this);
	doInvert = () => edit.doInvert(this);
	doSelectSame = () => edit.doSelectSame(this);
	fit = () => edit.fit(this);
	duplicateSelection = () => edit.duplicateSelection(this);

	pickComponent = (stem: string, key: string) => comps.pickComponent(this, stem, key);

	pressLibraryItem = (item: LibraryRef, e: PointerEvent) => comps.pressLibraryItem(this, item, e);

	isLibraryItemSelected = (stem: string, key: string) =>
		comps.isLibraryItemSelected(this, stem, key);

	revealLibraryItem = (stem: string, key: string) => comps.revealLibraryItem(this, stem, key);

	selectSelectedLibraryComponent = () => comps.selectSelectedLibraryComponent(this);

	createComponentFromSelection = (target: string) =>
		comps.createComponentFromSelection(this, target);

	enterComponentEdit = (stem: string, key: string) => comps.enterComponentEdit(this, stem, key);

	editSelectedComponent = () => comps.editSelectedComponent(this);

	saveComponentEdit = () => comps.saveComponentEdit(this);

	cancelComponentEdit = () => comps.cancelComponentEdit(this);

	beginRenameComponent = (stem: string, key: string) => comps.beginRenameComponent(this, stem, key);

	beginEditComponentKey = (stem: string, key: string) =>
		comps.beginEditComponentKey(this, stem, key);

	renameComponent = (stem: string, key: string, name: string) =>
		comps.renameComponent(this, stem, key, name);

	renameComponentKey = (stem: string, key: string, newKey: string) =>
		comps.renameComponentKey(this, stem, key, newKey);

	canMoveComponents = (items: LibraryRef[], destStem: string, section: string) =>
		comps.canMoveComponents(this, items, destStem, section);

	moveComponents = (items: LibraryRef[], destStem: string, section: string) =>
		comps.moveComponents(this, items, destStem, section);

	createSection = () => comps.createSection(this);

	beginRenameSection = (name: string) => comps.beginRenameSection(this, name);

	renameSection = (name: string, newName: string) => comps.renameSection(this, name, newName);

	deleteSection = (name: string) => comps.deleteSection(this, name);

	requestDeleteComponent = (stem: string, key: string) =>
		comps.requestDeleteComponent(this, stem, key);

	confirmDeleteComponent = (stem: string, key: string) =>
		comps.confirmDeleteComponent(this, stem, key);

	cancelDeleteComponent = () => comps.cancelDeleteComponent(this);

	createUserLibrary = () => comps.createUserLibrary(this);

	beginRenameLibrary = (stem: string) => comps.beginRenameLibrary(this, stem);

	renameLibrary = (stem: string, title: string) => comps.renameLibrary(this, stem, title);

	requestDeleteLibrary = (stem: string) => comps.requestDeleteLibrary(this, stem);

	confirmDeleteLibrary = (stem: string) => comps.confirmDeleteLibrary(this, stem);

	cancelDeleteLibrary = () => comps.cancelDeleteLibrary(this);

	getCursor = (name: string) => getCursor(this, name);
	armLibraryDrag = (items: LibraryRef[], e: PointerEvent, onClick?: () => void) =>
		this.#libraryDrag.arm(items, e, onClick);

	setGrid = (x: number, y: number) => {
		this.engine?.mutate((app) => {
			app.set_grid(x, y);
		});
	};

	setSnap = (x: number, y: number) => {
		this.engine?.mutate((app) => {
			app.set_snap(x, y);
		});
	};

	setShowGrid = (on: boolean) => {
		this.engine?.mutate((app) => {
			app.set_show_grid(on);
		});
	};

	setSnapEnable = (on: boolean) => {
		this.engine?.mutate((app) => {
			app.set_snap_enable(on);
		});
	};

	addLayer = () => {
		this.engine?.mutate((app) => {
			app.add_layer();
		});
	};

	reorderLayer = (from: number, to: number) => {
		if (from === to) return;
		this.engine?.mutate((app) => {
			app.reorder_layer(from, to);
		});
	};

	requestDeleteLayer = (i: number) => {
		if (this.layers.layers.length <= 1) return;
		const n = this.engine?.query((app) => app.layer_object_count(i)) ?? 0;
		if (n === 0) {
			this.engine?.mutate((app) => {
				app.delete_layer(i, 'objects', 0);
			});
			return;
		}
		this.dialogs.open({ kind: 'deleteLayer', index: i });
	};

	confirmDeleteLayer = (mode: 'objects' | 'move', moveTo: number) => {
		const d = this.dialogs.dialog;
		const i = d?.kind === 'deleteLayer' ? d.index : null;
		this.dialogs.close();
		if (i === null) return;
		this.applyDeleteLayer(i, mode, moveTo);
	};

	applyDeleteLayer = (i: number, mode: 'objects' | 'move', moveTo: number) => {
		this.editingLayerName = null;
		this.engine?.mutate((app) => {
			app.delete_layer(i, mode, moveTo);
		});
	};

	cancelDeleteLayer = () => {
		if (this.dialogs.dialog?.kind === 'deleteLayer') this.dialogs.close();
	};

	setLayerColor = (i: number, r: number, g: number, b: number, a = 255) => {
		this.engine?.mutate((app) => {
			app.set_layer_color(i, r, g, b, a);
		});
	};

	setLayerName = (i: number, name: string) => {
		this.engine?.query((app) => {
			app.set_layer_name(i, name);
		});
		this.editingLayerName = null;
		this.refresh();
	};

	setLayerShow = (i: number, show: boolean) => {
		this.engine?.mutate((app) => {
			app.set_layer_show(i, show);
		});
	};
}
