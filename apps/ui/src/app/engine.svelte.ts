import { untrack } from 'svelte';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { INITIAL_STATUS, type Layer, type LibraryEntry } from './engineTypes';

export async function loadWasm(): Promise<WasmApp> {
	const { default: init, App } = await import('../wasm/fidorust_wasm.js');
	await init();
	return new App();
}

/** The wasm module, and what the interface shows of its state. */
export class Engine {
	status = $state.raw(INITIAL_STATUS);
	layers = $state.raw<Layer[]>([]);
	libraries = $state.raw<LibraryEntry[]>([]);
	/** Changes with every command that may change the project. */
	revision = $state(0);
	/** One for each pane shown. */
	readonly canvases: (HTMLCanvasElement | null)[] = [null, null];
	#layersJson = '';

	constructor(
		private readonly app: WasmApp,
		private readonly onRefresh: (librariesChanged: boolean) => void
	) {}

	/** Read what does not change, or run what changes nothing on the screen. */
	query<T>(read: (app: WasmApp) => T): T {
		return read(this.app);
	}

	/** Run a command that only changes what the canvases show. */
	draw<T>(command: (app: WasmApp) => T): T {
		const result = command(this.app);
		this.app.render();
		return result;
	}

	/** Run a command that may change the project, and show what it has done. */
	mutate<T>(command: (app: WasmApp) => T): T {
		const result = command(this.app);
		this.update();
		return result;
	}

	/** Show what the commands run by `query` have done. */
	update() {
		untrack(() => (this.revision += 1));
		this.refresh();
		this.app.render();
	}

	/** Pass on a movement of the pointer, which returns whether the scene must be redrawn. */
	followPointer(move: (app: WasmApp) => boolean) {
		const redraw = move(this.app);
		this.refresh();
		if (redraw) this.app.render();
	}

	refresh() {
		untrack(() => {
			const previous = this.status.libs_rev;
			this.status = JSON.parse(this.app.status_json());
			const layers = this.app.layers_json();
			if (layers !== this.#layersJson) {
				this.#layersJson = layers;
				this.layers = JSON.parse(layers).layers;
			}
			const librariesChanged = this.status.libs_rev !== previous;
			if (librariesChanged) this.libraries = JSON.parse(this.app.library_json());
			this.onRefresh(librariesChanged);
		});
	}

	attachCanvas(pane: number, canvas: HTMLCanvasElement) {
		this.canvases[pane] = canvas;
		this.app.attach_pane_canvas(pane, canvas);
		return () => {
			this.app.detach_pane_canvas(pane);
			this.canvases[pane] = null;
		};
	}
}
