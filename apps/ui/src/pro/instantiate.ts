import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import type { Payload } from './crypto';
import type { ProPack } from './host';

type Glue = {
	default: (options: { module_or_path: BufferSource }) => Promise<unknown>;
	App: new () => WasmApp;
};

async function importScript<T>(source: BlobPart): Promise<T> {
	const url = URL.createObjectURL(new Blob([source], { type: 'text/javascript' }));
	try {
		return await import(/* @vite-ignore */ url);
	} finally {
		URL.revokeObjectURL(url);
	}
}

/** The engine in the Pro module. */
export async function instantiateEngine(payload: Payload): Promise<WasmApp> {
	const glue = await importScript<Glue>(payload['fidorust_wasm.js']);
	await glue.default({ module_or_path: payload['fidorust_wasm_bg.wasm'] });
	return new glue.App();
}

/** The interface in the Pro module. */
export async function instantiatePack(payload: Payload): Promise<ProPack> {
	const overlay = await importScript<{ register: () => Promise<ProPack> }>(payload['overlay.js']);
	return overlay.register();
}
