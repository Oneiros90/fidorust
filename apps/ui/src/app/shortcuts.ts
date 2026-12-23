import { PROJECT_LIBRARY } from '../library/catalog';
import type { AppSession } from './appSession.svelte';

type Shortcut = {
	/** Lower case, as in `KeyboardEvent.key`. */
	key: string;
	/** Ctrl, or Cmd on a Mac. */
	mod?: boolean;
	alt?: boolean;
	/** Only checked when it is here: Ctrl+Shift+S saves like Ctrl+S. */
	shift?: boolean;
	when?: (app: AppSession, e: KeyboardEvent) => boolean;
	run: (app: AppSession, e: KeyboardEvent) => void;
};

const hasSelection = (app: AppSession) => app.status.selected > 0;

/** Those that act on the drawing alone, like R to rotate, are of the engine. */
const SHORTCUTS: Shortcut[] = [
	{ key: 'o', mod: true, run: (app) => app.files.pickProject() },
	{ key: 's', mod: true, run: (app) => app.files.save() },
	{ key: 'x', mod: true, run: (app) => app.edit.cut() },
	{ key: 'c', mod: true, run: (app) => app.edit.copy() },
	{ key: 'v', mod: true, run: (app) => app.edit.paste() },
	{ key: 'd', mod: true, when: hasSelection, run: (app) => app.edit.duplicate() },
	{
		key: 'a',
		mod: true,
		shift: true,
		// Always taken: a mixed selection does not fall through to Ctrl+A.
		run: (app) => app.status.select_same_kind && app.edit.selectSame()
	},
	{
		key: 'm',
		mod: true,
		shift: true,
		// Always taken: a component that cannot be edited does not leave the key to the browser.
		run: (app) => app.status.can_edit_component && app.library.editSelectedOnSheet()
	},
	{
		key: 'm',
		mod: true,
		shift: false,
		when: hasSelection,
		run: (app) => app.library.createFromSelection(PROJECT_LIBRARY)
	},
	{
		// Browsers leave F10 to the page, unlike most combinations with Ctrl or Alt.
		key: 'f10',
		when: (app) => app.pro.available && hasSelection(app),
		run: (app) => app.edit.openAutoroute()
	},
	{
		key: 'escape',
		when: ({ ui, status, library }) =>
			!ui.menuOpen &&
			(status.tool === 'component' || library.focused !== null || library.selection.length > 0),
		run: (app) => app.releaseComponent()
	},
	{
		key: 'enter',
		shift: false,
		when: (app, e) => app.status.can_rename && !app.ui.menuOpen && !pressesButton(e),
		// The Enter that confirmed the last name may still be held down.
		run: (app, e) => !e.repeat && app.edit.renameSelected()
	},
	{ key: 'enter', alt: true, when: hasSelection, run: (app) => app.edit.openProperties() }
];

/** Whether Enter goes to a button that has the focus. */
export function pressesButton(e: KeyboardEvent): boolean {
	return e.target instanceof Element && e.target.closest('button, a, [role="button"]') !== null;
}

/** Returns whether there was a shortcut for the key. */
export function runShortcut(app: AppSession, e: KeyboardEvent): boolean {
	const shortcut = SHORTCUTS.find(
		({ key, mod = false, alt = false, shift = e.shiftKey, when }) =>
			key === e.key.toLowerCase() &&
			// A key held that the shortcut does not name is for something else.
			mod === (e.metaKey || e.ctrlKey) &&
			alt === e.altKey &&
			shift === e.shiftKey &&
			(when?.(app, e) ?? true)
	);
	shortcut?.run(app, e);
	return shortcut !== undefined;
}
