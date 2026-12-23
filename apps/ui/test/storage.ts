/** A `localStorage` for the tests, empty. */
export function fakeStorage(): Map<string, string> {
	const values = new Map<string, string>();
	const localStorage = {
		getItem: (key: string) => values.get(key) ?? null,
		setItem: (key: string, value: string) => void values.set(key, value),
		removeItem: (key: string) => void values.delete(key)
	};
	Object.defineProperty(globalThis, 'localStorage', { value: localStorage, configurable: true });
	return values;
}

/** One that refuses everything, as in some private windows. */
export function brokenStorage() {
	const get = () => {
		throw new Error('refused');
	};
	Object.defineProperty(globalThis, 'localStorage', { get, configurable: true });
}
