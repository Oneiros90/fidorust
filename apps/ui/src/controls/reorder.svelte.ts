import { isDrag } from '../lib/drag';

type Drag = {
	down: PointerEvent;
	from: number;
	/** Last one that the pointer has been on. */
	to: number;
	moved: boolean;
};

/**
 * Changes the order of the elements of a list by dragging them. Their `data-<kind>` attribute is
 * the index that they have in it.
 */
export class Reorder {
	#drag = $state.raw<Drag | null>(null);
	readonly dragging = $derived(this.#drag?.moved ?? false);

	constructor(
		private readonly kind: 'sheet' | 'layer',
		private readonly onMove: (from: number, to: number) => void,
		private readonly onClick?: (index: number) => void
	) {}

	isDragged(index: number): boolean {
		return this.dragging && this.#drag?.from === index;
	}

	isTarget(index: number): boolean {
		return this.dragging && this.#drag?.to === index && this.#drag.from !== index;
	}

	start(e: PointerEvent & { currentTarget: HTMLElement }, index: number) {
		if (e.button !== 0) return;
		e.currentTarget.setPointerCapture(e.pointerId);
		this.#drag = { down: e, from: index, to: index, moved: false };
	}

	onpointermove = (e: PointerEvent) => {
		const drag = this.#drag;
		if (!drag || (!drag.moved && !isDrag(drag.down, e))) return;
		const under = document
			.elementFromPoint(e.clientX, e.clientY)
			?.closest<HTMLElement>(`[data-${this.kind}]`);
		const to = under ? Number(under.dataset[this.kind]) : drag.to;
		this.#drag = { ...drag, to, moved: true };
	};

	onpointerup = () => {
		const drag = this.#drag;
		this.#drag = null;
		if (!drag) return;
		if (drag.to !== drag.from) this.onMove(drag.from, drag.to);
		else this.onClick?.(drag.from);
	};

	onpointercancel = () => {
		this.#drag = null;
	};
}
