import type { AppSession } from '../app/appSession.svelte';
import type { ComponentCursor, LibraryRef } from '../app/engineTypes';
import { paneAt, pixelRatio, type ClientPoint } from '../canvas/coords';
import { isDrag } from '../lib/drag';
import { fullName } from './catalog';

/** Drawing that follows the pointer over the interface. */
export type Ghost = ComponentCursor & {
	x: number;
	y: number;
	/** CSS pixels in a logical unit. */
	scale: number;
	quarterTurns: number;
};

export type DropTarget = { stem: string; section: string };

/** Drags components from the panel. A folder takes them all, the sheet takes a single one. */
export class LibraryDrag {
	ghost = $state.raw<Ghost | null>(null);
	/** Folder under the pointer, when it can take what is dragged. */
	target = $state.raw<DropTarget | null>(null);
	#quarterTurns = 0;

	constructor(private readonly app: AppSession) {}

	/**
	 * The pointer went down on `items`, already picked or selected: the drag starts when it moves.
	 * `onClick` runs when it does not.
	 */
	start(items: LibraryRef[], down: PointerEvent, onClick?: () => void) {
		const name = items.length === 1 ? fullName(items[0]) : null;
		const listeners = new AbortController();
		const { signal } = listeners;
		let dragging = false;
		this.#quarterTurns = 0;

		const end = () => {
			listeners.abort();
			document.body.classList.remove('lib-dragging');
			this.ghost = null;
			this.target = null;
			this.app.engine?.draw((wasm) => wasm.clear_hover());
		};

		const move = (e: PointerEvent) => {
			if (e.pointerId !== down.pointerId) return;
			if (!dragging) {
				if (!isDrag(down, e)) return;
				dragging = true;
				document.body.classList.add('lib-dragging');
			}
			this.target = this.#targetAt(items, e);
			if (name) this.#follow(name, e);
		};

		const up = (e: PointerEvent) => {
			if (e.pointerId !== down.pointerId || e.button !== 0) return;
			end();
			if (dragging) this.#drop(items, name, e);
			else onClick?.();
		};

		const rotate = (e: MouseEvent) => {
			if (!dragging) return;
			e.preventDefault();
			e.stopPropagation();
			if (name) this.#rotate();
		};

		// Before the shortcuts of the app: a selection of many components outlives the drag.
		const cancel = (e: KeyboardEvent) => {
			if (e.key !== 'Escape') return;
			e.preventDefault();
			e.stopPropagation();
			end();
			if (name) this.app.releaseComponent();
		};

		window.addEventListener('pointermove', move, { signal });
		window.addEventListener('pointerup', up, { signal });
		window.addEventListener('pointercancel', up, { signal });
		window.addEventListener('contextmenu', rotate, { capture: true, signal });
		window.addEventListener('keydown', cancel, { capture: true, signal });
	}

	#targetAt(items: LibraryRef[], at: ClientPoint): DropTarget | null {
		const folder = document
			.elementFromPoint(at.clientX, at.clientY)
			?.closest<HTMLElement>('[data-drop-stem]');
		const { dropStem: stem = '', dropSection: section = '' } = folder?.dataset ?? {};
		return folder && this.app.library.canMove(items, stem, section) ? { stem, section } : null;
	}

	/** The sheet draws the component when the pointer is on it, the ghost does elsewhere. */
	#follow(name: string, at: ClientPoint) {
		const { engine, library, status } = this.app;
		if (!engine) return;
		const hit = paneAt(engine.canvases, at);
		if (hit) {
			engine.draw((wasm) => wasm.pointer_move_on(hit.pane, hit.x, hit.y));
			this.ghost = null;
			return;
		}
		engine.draw((wasm) => wasm.clear_hover());
		const cursor = library.cursorOf(name);
		this.ghost = cursor && {
			...cursor,
			x: at.clientX,
			y: at.clientY,
			scale: status.zoom / pixelRatio(),
			quarterTurns: this.#quarterTurns
		};
	}

	#rotate() {
		// The right button rotates what is about to be placed, wherever the pointer is.
		const { engine, status } = this.app;
		engine?.draw((wasm) => wasm.pointer_right_on(status.active_pane, 0, 0));
		this.#quarterTurns = (this.#quarterTurns + 1) % 4;
		if (this.ghost) this.ghost = { ...this.ghost, quarterTurns: this.#quarterTurns };
	}

	#drop(items: LibraryRef[], name: string | null, at: ClientPoint) {
		const { engine, library, edit } = this.app;
		if (!engine) return;
		const folder = this.#targetAt(items, at);
		if (folder) {
			library.moveComponents(items, folder.stem, folder.section);
			return;
		}
		if (!name) return;
		const hit = paneAt(engine.canvases, at);
		if (hit) {
			const placed = engine.mutate((wasm) => {
				wasm.focus_pane(hit.pane);
				return wasm.drop_component(name, hit.x, hit.y);
			});
			library.focused = null;
			if (!placed) library.warnAboutNesting();
		} else {
			// Dropped nowhere: it does not stay in hand.
			edit.setTool('select');
		}
	}
}
