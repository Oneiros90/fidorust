import type { AppSession } from '../app/appSession.svelte';
import type { Engine } from '../app/engine.svelte';
import { isDrag } from '../lib/drag';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { canvasPoint, pixelRatio, type ClientPoint } from './coords';
import { isCopyKey } from './heldKeys.svelte';
import type { TextEdit } from './textEdit';
import { listenPinch, makeWheelReader } from './trackpad';

/** Milliseconds. Events closer than this are of the same press of the middle button. */
const SAME_PRESS = 40;

/** `PointerEvent.button` */
const MIDDLE = 1;
const RIGHT = 2;
/** `PointerEvent.buttons` */
const RIGHT_HELD = 2;
const MIDDLE_HELD = 4;

/** The right button opens a menu, and dragged it first selects what is in a box. */
type RightPress = { down: PointerEvent; last: ClientPoint; boxing: boolean };

/** The pointer on the canvas of a pane. While a text is being edited, a click only confirms it. */
export class SheetPointer {
	#panning = $state(false);
	#right: RightPress | null = null;
	/** The menu has already opened when the button was released. */
	#skipContextMenu = false;
	#lastCopy = -Infinity;
	#canvas: HTMLCanvasElement | undefined;
	readonly #readWheel = makeWheelReader();

	readonly cursor = $derived.by(() => {
		const { status, heldKeys } = this.app;
		if (this.#panning) return 'grabbing';
		if (heldKeys.space || status.tool === 'pan') return 'grab';
		if (status.duplicate_drag && this.#hasFocus) return 'copy';
		if (status.tool !== 'select') return 'crosshair';
		return status.pane_hover_hit[this.pane] ? 'pointer' : 'default';
	});

	constructor(
		private readonly app: AppSession,
		private readonly pane: number
	) {}

	attach = (canvas: HTMLCanvasElement) => {
		this.#canvas = canvas;
		return listenPinch(canvas, (at, factor) => this.#zoom(at, factor));
	};

	get #hasFocus() {
		return this.app.status.active_pane === this.pane;
	}

	#at(e: ClientPoint) {
		return canvasPoint(this.#canvas!, e);
	}

	onpointerdown = (e: PointerEvent) => {
		const { engine, ui, heldKeys, status } = this.app;
		if (e.button === RIGHT) e.preventDefault();
		if (!engine || ui.textEdit) return;
		this.#canvas?.setPointerCapture(e.pointerId);
		if (e.button === RIGHT) {
			this.#right = { down: e, last: e, boxing: false };
			this.#skipContextMenu = false;
			return;
		}
		const pan = heldKeys.space || e.button === MIDDLE;
		if (pan || status.tool === 'pan') this.#panning = true;
		const { x, y } = this.#at(e);
		engine.mutate((wasm) => {
			wasm.pointer_down_on(this.pane, x, y, e.shiftKey, pan);
			wasm.set_move_duplicate(isCopyKey(e));
			if (e.detail >= 2) wasm.pointer_up_on(this.pane, x, y);
		});
	};

	onpointermove = (e: PointerEvent) => {
		const { engine, ui } = this.app;
		if (!engine || ui.textEdit) return;
		if (e.button === MIDDLE && e.buttons & MIDDLE_HELD) this.#leaveCopy(engine);
		if (this.#right) this.#moveRight(engine, this.#right, e);
		const { x, y } = this.#at(e);
		engine.followPointer((wasm) => {
			wasm.set_move_duplicate(isCopyKey(e));
			return wasm.pointer_move_on(this.pane, x, y);
		});
	};

	onpointerup = (e: PointerEvent) => {
		const { engine, ui } = this.app;
		if (e.button === RIGHT) {
			this.#skipContextMenu = this.#endBox(e);
			return;
		}
		if (!engine || ui.textEdit || (e.button === MIDDLE && !this.#panning)) return;
		this.#panning = false;
		const { x, y } = this.#at(e);
		engine.mutate((wasm) => {
			wasm.set_move_duplicate(isCopyKey(e));
			wasm.pointer_up_on(this.pane, x, y);
		});
	};

	onpointercancel = () => {
		this.#panning = false;
		if (this.#right?.boxing) this.#release(this.#right.last);
		this.#right = null;
	};

	onpointerleave = (e: PointerEvent) => {
		const { engine, ui, status } = this.app;
		if (ui.textEdit || ui.contextMenu || status.duplicate_drag) return;
		if (this.#panning || e.buttons !== 0) return;
		engine?.mutate((wasm) => wasm.clear_hover());
	};

	ondblclick = (e: MouseEvent) => {
		const { engine, ui, edit } = this.app;
		if (!engine || ui.textEdit) return;
		const { x, y } = this.#at(e);
		const result: TextEdit | { action: 'properties' } | null = JSON.parse(
			engine.mutate((wasm) => wasm.dblclick_on(this.pane, x, y))
		);
		if (!result) return;
		if ('action' in result) edit.openProperties();
		else ui.textEdit = { ...result, pane: this.pane };
	};

	// Middle button

	/**
	 * While something is dragged, the middle button leaves a copy of it. Depending on the browser,
	 * a button pressed while another is held is a mouse event, a movement of the pointer, or both.
	 */
	onmousedown = (e: MouseEvent) => {
		const { engine, ui } = this.app;
		if (e.button !== MIDDLE || !engine || ui.textEdit) return;
		if (this.#leaveCopy(engine)) e.preventDefault();
	};

	#leaveCopy(engine: Engine): boolean {
		const now = performance.now();
		if (!this.#hasFocus || now - this.#lastCopy < SAME_PRESS) return false;
		const left = engine.mutate((wasm) => wasm.stamp_drag_copy());
		if (left) this.#lastCopy = now;
		return left;
	}

	onauxclick = (e: MouseEvent) => {
		if (e.button === MIDDLE) e.preventDefault();
	};

	// Right button

	#moveRight(engine: Engine, right: RightPress, e: PointerEvent) {
		right.last = e;
		if (right.boxing || !(e.buttons & RIGHT_HELD) || !isDrag(right.down, e)) return;
		if (this.app.status.tool !== 'select') return;
		right.boxing = true;
		const { x, y } = this.#at(right.down);
		engine.query((wasm) => wasm.begin_marquee_on(this.pane, x, y, right.down.shiftKey));
	}

	#release(at: ClientPoint) {
		const { x, y } = this.#at(at);
		this.app.engine?.mutate((wasm) => wasm.pointer_up_on(this.pane, x, y));
	}

	/** Open the menu for what is in the box. Returns whether there was one. */
	#endBox(e: MouseEvent): boolean {
		if (!this.#right?.boxing) return false;
		this.#right = null;
		this.#release(e);
		this.app.ui.openContextMenu(e, { kind: 'edit' });
		return true;
	}

	/** Comes when the button is pressed or when it is released, depending on the system. */
	oncontextmenu = (e: MouseEvent) => {
		const { engine, ui } = this.app;
		e.preventDefault();
		if (this.#skipContextMenu) {
			this.#skipContextMenu = false;
			return;
		}
		if (this.#endBox(e)) return;
		this.#right = null;
		if (!engine || ui.textEdit) return;
		const { x, y } = this.#at(e);
		const done = engine.mutate((wasm) => {
			if (wasm.pointer_right_on(this.pane, x, y)) return true;
			wasm.prepare_context_menu_on(this.pane, x, y);
			return false;
		});
		if (!done) ui.openContextMenu(e, { kind: 'edit' });
	};

	// View

	onwheel = (e: WheelEvent) => {
		e.preventDefault();
		const action = this.#readWheel(e);
		if (!action) return;
		const { x, y } = this.#at(e);
		if (action.kind === 'zoom') {
			this.#zoom(e, action.factor);
		} else if (action.kind === 'step') {
			this.#changeView((wasm) => wasm.wheel_on(this.pane, x, y, action.delta));
		} else {
			const ratio = pixelRatio();
			const [dx, dy] = [action.dx * ratio, action.dy * ratio];
			this.#changeView((wasm) => wasm.pan_on(this.pane, x, y, dx, dy));
		}
	};

	#zoom(at: ClientPoint, factor: number) {
		const { x, y } = this.#at(at);
		this.#changeView((wasm) => wasm.zoom_on(this.pane, x, y, factor));
	}

	#changeView(change: (wasm: WasmApp) => void) {
		this.app.engine?.draw(change);
		this.app.engine?.refresh();
	}
}
