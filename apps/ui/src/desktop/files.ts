import type { Files, OpenedFile } from '../app/files.svelte';
import { fromBase64 } from '../lib/bytes';
import { tauri } from './tauri';

async function readFiles(command: string, args = {}): Promise<OpenedFile[]> {
	const { invoke } = await import('@tauri-apps/api/core');
	const files = await invoke<{ name: string; data: string }[]>(command, args);
	return files.map(({ name, data }) => ({ name, data: fromBase64(data) }));
}

/**
 * Open the files given to the desktop app: from the command line, by the system, or dropped on
 * the window. Returns whether it was started with any.
 */
export async function listenOpenedFiles(files: Files): Promise<boolean> {
	if (!(await tauri())) return false;
	const { listen } = await import('@tauri-apps/api/event');
	const { getCurrentWindow } = await import('@tauri-apps/api/window');

	await listen('open-files-ready', async () => {
		files.openAll(await readFiles('take_pending_opens'));
	});
	await getCurrentWindow().onDragDropEvent(async ({ payload }) => {
		if (payload.type !== 'drop') return;
		files.openAll(await readFiles('read_open_files', { paths: payload.paths }));
	});
	return files.openAll(await readFiles('take_pending_opens'), { replace: true });
}

export async function setWindowTitle(title: string) {
	if (!(await tauri())) return;
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	await getCurrentWindow().setTitle(title);
}
