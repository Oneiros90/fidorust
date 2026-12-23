import type { Locale } from '../i18n';
import { clamp } from '../lib/num';
import { isRecord, readStoredJson, writeStored } from '../lib/storage';
import { LOCALES, THEMES, type Theme } from './settings.svelte';

const KEY = 'fidorust.session';

export type PaneView = {
	sheetIndex: number;
	zoom: number;
	panX: number;
	panY: number;
};

/** What the app goes back to when it is opened again. */
export type SavedSession = {
	version: 1;
	name: string;
	fcd: string;
	/** Contents of the file, which may not have the last changes. */
	savedFcd: string;
	tool: string;
	layer: number;
	snapEnable: boolean;
	showGrid: boolean;
	hideComponentOrigin: boolean;
	theme: Theme;
	locale: Locale;
	split: boolean;
	splitRatio: number;
	panes: [PaneView, PaneView];
};

const DEFAULT_PANE: PaneView = { sheetIndex: 0, zoom: 4, panX: 40, panY: 40 };

const DEFAULTS = {
	name: 'untitled.fcd',
	savedFcd: '',
	tool: 'select',
	layer: 0,
	snapEnable: true,
	showGrid: true,
	hideComponentOrigin: true,
	split: false,
	splitRatio: 0.5
};

export function saveSession(session: SavedSession) {
	writeStored(KEY, JSON.stringify(session));
}

export function loadSession(): SavedSession | null {
	return parseSession(readStoredJson(KEY));
}

/** Only the project is needed: older versions of the app did not save the rest. */
export function parseSession(stored: unknown): SavedSession | null {
	if (!isRecord(stored) || typeof stored.fcd !== 'string') return null;
	const session = withDefaults(stored, DEFAULTS);
	const panes = Array.isArray(stored.panes) ? stored.panes : [];
	const pane = (i: number) => withDefaults(isRecord(panes[i]) ? panes[i] : {}, DEFAULT_PANE);
	return {
		...session,
		version: 1,
		fcd: stored.fcd,
		theme: THEMES.find((theme) => theme === stored.theme) ?? 'light',
		locale: LOCALES.find((locale) => locale === stored.locale) ?? 'it',
		splitRatio: clamp(session.splitRatio, 0.2, 0.8),
		panes: [pane(0), pane(1)]
	};
}

/** The fields of `defaults`, with the values in `stored` that have the same type. */
function withDefaults<T extends object>(stored: Record<string, unknown>, defaults: T): T {
	const fields = Object.entries(defaults).map(([key, value]) => [
		key,
		typeof stored[key] === typeof value ? stored[key] : value
	]);
	return Object.fromEntries(fields);
}

/** Whether a project says how its sheets are shown. Otherwise the session does. */
export function hasProjectSettings(fcd: string): boolean {
	return /(^|[\r\n])[ \t]*PS(?:\s|$)/i.test(fcd);
}
