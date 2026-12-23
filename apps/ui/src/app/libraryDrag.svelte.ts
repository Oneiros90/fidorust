import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { canvasLocal, cssPerLu } from '../lib/canvasCoords';
import { DRAG_THRESHOLD_PX } from '../lib/constants';
import { componentFullName, parseComponentCursor } from '../lib/libraryDrag';
import type { ComponentCursor, LibraryRef } from './engineTypes';
import type { Engine } from './engine.svelte';
import type { AppSession } from './appSession.svelte';

function canvasHit(
	engine: Engine,
	clientX: number,
	clientY: number
): { pane: number; x: number; y: number } | null {
	const n = engine.status.split ? 2 : 1;
	for (let pane = 0; pane < n; pane++) {
		const canvas = engine.canvases[pane];
		if (!canvas) continue;
		const loc = canvasLocal(canvas, clientX, clientY);
		if (loc.inside) return { pane, x: loc.x, y: loc.y };
	}
	return null;
}

/** Library folder under the pointer, if it would take `items`. */
function folderHit(s: AppSession, items: LibraryRef[], clientX: number, clientY: number) {
	const el = document.elementFromPoint(clientX, clientY)?.closest<HTMLElement>('[data-drop-stem]');
	if (!el) return null;
	const target = { stem: el.dataset.dropStem ?? '', section: el.dataset.dropSection ?? '' };
	return s.canMoveComponents(items, target.stem, target.section) ? target : null;
}

export class LibraryDragSession {
	constructor(private s: AppSession) {}

	/**
	 * Drag library components, already picked or selected, once the pointer moves. A folder takes
	 * them all; the sheet takes a single one. `onClick` runs when the pointer never moved.
	 */
	arm = (items: LibraryRef[], e: PointerEvent, onClick?: () => void) => {
		const s = this.s;
		const name = items.length === 1 ? componentFullName(items[0].stem, items[0].key) : null;
		const pointerId = e.pointerId;
		const x0 = e.clientX;
		const y0 = e.clientY;
		let active = false;
		let rot = 0;
		const ac = new AbortController();
		const { signal } = ac;

		const clearHover = () =>
			s.engine?.query((app) => {
				app.clear_hover();
				app.render();
			});

		const finish = () => {
			ac.abort();
			document.body.classList.remove('lib-dragging');
			s.libGhost = null;
			s.ui.libraryDropTarget = null;
			clearHover();
		};

		const move = (ev: PointerEvent) => {
			if (ev.pointerId !== pointerId || !s.engine) return;
			if (!active) {
				if (Math.hypot(ev.clientX - x0, ev.clientY - y0) < DRAG_THRESHOLD_PX) return;
				active = true;
				document.body.classList.add('lib-dragging');
			}
			s.ui.libraryDropTarget = folderHit(s, items, ev.clientX, ev.clientY);
			if (!name) return;
			const hit = canvasHit(s.engine, ev.clientX, ev.clientY);
			if (hit) {
				s.engine.query((app) => {
					app.pointer_move_on(hit.pane, hit.x, hit.y);
					app.render();
				});
				s.libGhost = null;
				return;
			}
			clearHover();
			const cur = getCursor(s, name);
			if (!cur) {
				s.libGhost = null;
				return;
			}
			s.libGhost = {
				...cur,
				x: ev.clientX,
				y: ev.clientY,
				scale: cssPerLu(s.status.zoom),
				rot
			};
		};

		const stop = (ev: PointerEvent) => {
			if (ev.pointerId !== pointerId || ev.button !== 0) return;
			finish();
			if (!active) {
				onClick?.();
				return;
			}
			if (!s.engine) return;
			const folder = folderHit(s, items, ev.clientX, ev.clientY);
			if (folder) {
				s.moveComponents(items, folder.stem, folder.section);
				return;
			}
			if (!name) return;
			const hit = canvasHit(s.engine, ev.clientX, ev.clientY);
			if (hit) {
				s.engine.mutate((app) => {
					app.focus_pane(hit.pane);
					app.place_component_at(name, hit.x, hit.y);
				});
				s.libraryFocus = null;
			} else {
				// Dropped nowhere: the component does not stay in hand.
				s.tool('select');
			}
		};

		const onCtx = (ev: MouseEvent) => {
			if (!active) return;
			ev.preventDefault();
			ev.stopPropagation();
			if (!s.engine || !name) return;
			s.engine.query((app) => {
				app.pointer_right_on(s.status.active_pane ?? 0, 0, 0);
				app.render();
			});
			rot = (rot + 1) % 4;
			if (s.libGhost) s.libGhost = { ...s.libGhost, rot };
		};

		// Before the app shortcuts: Escape ends the drag and keeps a multiple selection.
		const onEsc = (ke: KeyboardEvent) => {
			if (ke.key !== 'Escape') return;
			ke.preventDefault();
			ke.stopPropagation();
			finish();
			if (name) s.releaseComponent();
		};

		window.addEventListener('pointermove', move, { signal });
		window.addEventListener('pointerup', stop, { signal });
		window.addEventListener('pointercancel', stop, { signal });
		window.addEventListener('keydown', onEsc, { capture: true, signal });
		window.addEventListener('contextmenu', onCtx, { capture: true, signal });
	};
}

export function getCursor(s: AppSession, name: string): ComponentCursor | null {
	if (!s.engine) return null;
	const key = `${s.theme}:${name}`;
	let c = s.cursorCache.get(key);
	if (!c) {
		const parsed = parseComponentCursor(
			s.engine.query((app: WasmApp) => app.component_cursor_json(name))
		);
		if (!parsed) return null;
		s.cursorCache.set(key, parsed);
		c = parsed;
	}
	return c;
}
