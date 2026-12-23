import { isRecord, readStoredJson, writeStored } from '../lib/storage';

const KEY = 'fidorust.recent';
const MAX = 10;

export type RecentProject = {
	name: string;
	fcd: string;
	/** Milliseconds, as in `Date.now()`. */
	at: number;
};

export function loadRecentProjects(): RecentProject[] {
	const stored = readStoredJson(KEY);
	return Array.isArray(stored) ? stored.filter(isRecentProject).slice(0, MAX) : [];
}

/** Put a project at the top of the list, in place of the one with the same name. */
export function addRecentProject(list: RecentProject[], name: string, fcd: string) {
	const others = list.filter((project) => project.name !== name);
	const next = [{ name, fcd, at: Date.now() }, ...others].slice(0, MAX);
	writeStored(KEY, JSON.stringify(next));
	return next;
}

function isRecentProject(value: unknown): value is RecentProject {
	return isRecord(value) && typeof value.name === 'string' && typeof value.fcd === 'string';
}
