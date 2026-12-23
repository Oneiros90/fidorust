/** The Pro module, decrypted, in the storage of the browser. */

import { APP_VERSION } from '../desktop/updates';
import { toPayload, type Payload } from './crypto';

const STORE = 'module';
const KEY = 'payload';

type Cached = { appVersion: string; files: Partial<Record<string, ArrayBuffer>> };

function finished<T>(request: IDBRequest<T>): Promise<T> {
	return new Promise((resolve, reject) => {
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => reject(request.error);
	});
}

async function withStore<T>(
	mode: IDBTransactionMode,
	run: (store: IDBObjectStore) => IDBRequest<T>
): Promise<T> {
	const opening = indexedDB.open('fidorust-pro', 1);
	opening.onupgradeneeded = () => opening.result.createObjectStore(STORE);
	const db = await finished(opening);
	try {
		return await finished(run(db.transaction(STORE, mode).objectStore(STORE)));
	} finally {
		db.close();
	}
}

/** `null` when there is none for this version of the app. */
export async function readCachedModule(): Promise<Payload | null> {
	try {
		const cached = await withStore<Cached | undefined>('readonly', (store) => store.get(KEY));
		if (cached?.appVersion !== APP_VERSION) return null;
		const files = Object.entries(cached.files);
		return toPayload(
			Object.fromEntries(files.map(([name, data]) => [name, new Uint8Array(data!)]))
		);
	} catch {
		// Private windows may have no storage.
		return null;
	}
}

export async function writeCachedModule(payload: Payload) {
	const files = Object.entries(payload).map(([name, data]) => [name, data.slice().buffer]);
	const cached: Cached = { appVersion: APP_VERSION, files: Object.fromEntries(files) };
	await withStore('readwrite', (store) => store.put(cached, KEY));
}

export async function clearCachedModule() {
	try {
		await withStore('readwrite', (store) => store.delete(KEY));
	} catch {
		// Then there is nothing to clear.
	}
}
