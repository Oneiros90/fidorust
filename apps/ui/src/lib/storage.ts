/** `localStorage`, for a browser where it may be full, or off as in private windows. */

export function readStored(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}

/** `null` when there is nothing, or it cannot be read. */
export function readStoredJson(key: string): unknown {
	try {
		return JSON.parse(readStored(key) ?? 'null');
	} catch {
		return null;
	}
}

/** `null` removes the entry. */
export function writeStored(key: string, value: string | null) {
	try {
		if (value === null) localStorage.removeItem(key);
		else localStorage.setItem(key, value);
	} catch {
		// The app works without: it only forgets.
	}
}

export function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null;
}
