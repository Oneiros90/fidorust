import type { AppSession } from './appSession.svelte';

const TEXT_FIELD = 'input, textarea, select, [contenteditable]';

/**
 * Holding Alt makes the snap pitch 1x1 for everything that snaps, and shows what every label
 * names. Listens on the window in the capture phase, so the engine knows about Alt before any
 * canvas or library handler runs.
 */
export function listenAltKey(app: AppSession) {
	let overSheet = false;

	const set = (on: boolean) => {
		const engine = app.engine;
		if (!engine) return;
		// Option types special characters on a Mac: ignore it in a field away from the sheet.
		const lines = on && (overSheet || !document.activeElement?.closest(TEXT_FIELD));
		const snap = engine.query((wasm) => wasm.set_snap_bypass(on));
		if (engine.query((wasm) => wasm.set_show_label_lines(lines)) || snap) engine.mutate(() => {});
	};
	const onPointer = (e: PointerEvent) => {
		overSheet = e.target instanceof Element && e.target.matches('canvas[data-pane]');
		set(e.altKey);
	};
	const onKey = (e: KeyboardEvent) => {
		if (e.key !== 'Alt') return;
		// On Windows and Linux a lone Alt moves the focus to the browser menu.
		if (overSheet) e.preventDefault();
		set(e.altKey);
	};
	// Alt+Tab: the key is released in another window.
	const onBlur = () => set(false);

	const ac = new AbortController();
	const opts = { capture: true, signal: ac.signal };
	window.addEventListener('pointerdown', onPointer, opts);
	window.addEventListener('pointermove', onPointer, opts);
	window.addEventListener('pointerup', onPointer, opts);
	window.addEventListener('keydown', onKey, opts);
	window.addEventListener('keyup', onKey, opts);
	window.addEventListener('blur', onBlur, { signal: ac.signal });
	return () => ac.abort();
}
