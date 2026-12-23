import type { AppSession } from '../app/appSession.svelte';
import { TEXT_FIELD } from '../lib/focus';

export const isCopyKey = (e: { ctrlKey: boolean; metaKey: boolean }) => e.ctrlKey || e.metaKey;

/**
 * Keys that change what the pointer does while they are held. Space pans, Ctrl or Cmd copies what
 * is being dragged. Alt snaps as if the pitch were 1, and shows what every label names.
 */
export class HeldKeys {
	space = $state(false);
	#overSheet = false;

	constructor(private readonly app: AppSession) {}

	/** In the capture phase: the engine knows about Alt before anything handles the event. */
	listen() {
		const listeners = new AbortController();
		const { signal } = listeners;
		const options = { capture: true, signal };
		window.addEventListener('pointerdown', this.#onPointer, options);
		window.addEventListener('pointermove', this.#onPointer, options);
		window.addEventListener('pointerup', this.#onPointer, options);
		window.addEventListener('keydown', this.#onKey, options);
		window.addEventListener('keyup', this.#onKey, options);
		// The key is released in another window, as with Alt+Tab.
		window.addEventListener('blur', () => this.#setAlt(false), { signal });
		return () => listeners.abort();
	}

	#onPointer = (e: PointerEvent) => {
		this.#overSheet = e.target instanceof Element && e.target.matches('canvas[data-pane]');
		this.#setAlt(e.altKey);
	};

	#onKey = (e: KeyboardEvent) => {
		if (e.key === 'Alt') {
			// On Windows and Linux it would move the focus to the menu of the browser.
			if (this.#overSheet) e.preventDefault();
			this.#setAlt(e.altKey);
		} else if (e.code === 'Space') {
			this.space = e.type === 'keydown' && !this.app.ui.textEdit;
		} else if (e.key === 'Control' || e.key === 'Meta') {
			this.app.engine?.mutate((wasm) => wasm.set_move_duplicate(isCopyKey(e)));
		}
	};

	#setAlt(on: boolean) {
		// On a Mac it types special characters: ignore it in a field that is not on the sheet.
		const inField = !this.#overSheet && document.activeElement?.closest(TEXT_FIELD);
		const { engine } = this.app;
		const redraw = engine?.query((wasm) => {
			const snap = wasm.set_snap_bypass(on);
			return wasm.set_show_label_lines(on && !inField) || snap;
		});
		if (redraw) engine?.update();
	}
}
