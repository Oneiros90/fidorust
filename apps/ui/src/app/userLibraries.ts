import { isRecord, readStored, readStoredJson, writeStored } from '../lib/storage';

const KEY = 'fidorust.userLibraries';
/** The first versions had a single library, in `.fcl` format. */
const OLD_KEY = 'fidorust.localLibrary';

/** JSON for `load_user_libraries`. */
export function loadUserLibraries(): string {
	const stored = readStoredJson(KEY);
	if (Array.isArray(stored)) return JSON.stringify(stored.filter(isLibrary));
	const old = readStored(OLD_KEY);
	if (!old) return '[]';
	const migrated = JSON.stringify([{ stem: 'local', title: 'Local library', fcl: old }]);
	saveUserLibraries(migrated);
	writeStored(OLD_KEY, null);
	return migrated;
}

/** `json` comes from `user_libraries_blob`. */
export function saveUserLibraries(json: string) {
	writeStored(KEY, json);
}

/** One that cannot be read would make the engine refuse them all. */
function isLibrary(value: unknown): boolean {
	return isRecord(value) && ['stem', 'title', 'fcl'].every((key) => typeof value[key] === 'string');
}
