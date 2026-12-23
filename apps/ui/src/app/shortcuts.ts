import type { AppSession } from './appSession.svelte';

export type Shortcut = {
	key: string;
	meta?: boolean;
	alt?: boolean;
	/** Only checked when set: Ctrl+Shift+S still saves like Ctrl+S. */
	shift?: boolean;
	when?: (app: AppSession) => boolean;
	run: (app: AppSession, e: KeyboardEvent) => void;
};

export const APP_SHORTCUTS: Shortcut[] = [
	{
		key: 'o',
		meta: true,
		run: (app, e) => {
			e.preventDefault();
			app.openFile();
		}
	},
	{
		key: 's',
		meta: true,
		run: (app, e) => {
			e.preventDefault();
			app.saveFile();
		}
	},
	{
		key: 'x',
		meta: true,
		run: (app, e) => {
			e.preventDefault();
			void app.cutFcd();
		}
	},
	{
		key: 'c',
		meta: true,
		run: (app, e) => {
			e.preventDefault();
			void app.copyFcd();
		}
	},
	{
		key: 'v',
		meta: true,
		run: (app, e) => {
			e.preventDefault();
			void app.pasteFcd();
		}
	},
	{
		key: 'd',
		meta: true,
		when: (app) => app.status.selected > 0,
		run: (app, e) => {
			e.preventDefault();
			app.duplicateSelection();
		}
	},
	{
		// Ctrl+Shift+A: Ctrl+A selects all, Shift narrows it to the same kind.
		key: 'a',
		meta: true,
		shift: true,
		// Always taken, so a mixed selection does not fall through to Ctrl+A.
		run: (app, e) => {
			e.preventDefault();
			if (app.status.select_same_kind) app.doSelectSame();
		}
	},
	{
		// Always taken, so an instance that cannot be edited does not reach the browser.
		key: 'm',
		meta: true,
		shift: true,
		run: (app, e) => {
			e.preventDefault();
			if (app.status.can_edit_component) app.editSelectedComponent();
		}
	},
	{
		key: 'm',
		meta: true,
		shift: false,
		when: (app) => app.status.selected > 0,
		run: (app, e) => {
			e.preventDefault();
			app.createComponentFromSelection('project');
		}
	},
	{
		// A function key: autoroute is a special operation, not an everyday
		// edit like R or S. Browsers leave F10 to the page (VS Code for the web
		// uses it too), unlike most Ctrl/Alt combinations.
		key: 'F10',
		when: (app) => (app.pro.licensed || app.pro.wasmPro) && app.status.selected > 0,
		run: (app, e) => {
			e.preventDefault();
			app.openAutoroute();
		}
	},
	{
		key: 'Escape',
		when: (app) =>
			!app.menu &&
			!app.ctxMenu &&
			(app.status.tool === 'component' ||
				app.libraryFocus !== null ||
				app.librarySelection.length > 0),
		run: (app, e) => {
			e.preventDefault();
			app.releaseComponent();
		}
	},
	{
		key: 'Enter',
		shift: false,
		when: (app) => app.status.can_rename && !app.menu && !app.ctxMenu,
		run: (app, e) => {
			// Enter on a focused button presses it.
			if (e.target instanceof Element && e.target.closest('button, a, [role="button"]')) return;
			e.preventDefault();
			// The Enter that confirmed the last edit may still be held down.
			if (!e.repeat) app.beginRename();
		}
	},
	{
		key: 'Enter',
		alt: true,
		when: (app) => app.status.selected > 0,
		run: (app, e) => {
			e.preventDefault();
			app.openProperties();
		}
	}
];

export function shortcutMatches(e: KeyboardEvent, s: Shortcut, app: AppSession): boolean {
	const key = s.key === 'Enter' ? e.key === 'Enter' : e.key.toLowerCase() === s.key.toLowerCase();
	if (!key) return false;
	// A modifier the shortcut does not name means another shortcut (Ctrl+A is
	// select all, not A).
	if (!!s.meta !== (e.metaKey || e.ctrlKey)) return false;
	if (!!s.alt !== e.altKey) return false;
	if (s.shift !== undefined && s.shift !== e.shiftKey) return false;
	if (s.when && !s.when(app)) return false;
	return true;
}

export function runShortcuts(app: AppSession, e: KeyboardEvent, table: Shortcut[]) {
	for (const s of table) {
		if (shortcutMatches(e, s, app)) s.run(app, e);
	}
}
