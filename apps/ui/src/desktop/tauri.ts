/** The API of the desktop app, `null` in a browser. */
export async function tauri() {
	const core = await import('@tauri-apps/api/core');
	return core.isTauri() ? core : null;
}
