import type { ClientPoint } from '../canvas/coords';
import { listenPinch, makeWheelReader } from '../canvas/trackpad';
import { clamp } from '../lib/num';
import type { ExportFormat } from './options';

const ZOOM_MIN = 0.05;
const ZOOM_MAX = 32;
/** Small drawings are not enlarged more than this to fill the view. */
const FIT_ZOOM_MAX = 8;
const FIT_PADDING = 24;
const WHEEL_FACTOR = 1.12;

type Shown = { format: ExportFormat; w: number; h: number };

/** Pan and zoom of the export preview. */
export class PreviewCamera {
	zoom = $state(1);
	x = $state(0);
	y = $state(0);
	#view: HTMLElement | undefined;
	/** The preview that the camera was last set for. */
	#shown: Shown | null = null;
	/** Last position of the pointer that drags the preview. */
	#dragged: ClientPoint | null = null;
	readonly #readWheel = makeWheelReader();

	attach = (view: HTMLElement) => {
		this.#view = view;
		return listenPinch(view, (at, factor) => this.#zoomAt(at, factor));
	};

	#measure(format: ExportFormat): Shown | null {
		const art = this.#view?.querySelector<HTMLElement>('.art');
		return art?.offsetWidth ? { format, w: art.offsetWidth, h: art.offsetHeight } : null;
	}

	fit(format: ExportFormat) {
		const shown = this.#measure(format);
		if (!this.#view || !shown) return;
		const { clientWidth, clientHeight } = this.#view;
		this.zoom = Math.min(
			Math.max(1, clientWidth - FIT_PADDING) / shown.w,
			Math.max(1, clientHeight - FIT_PADDING) / shown.h,
			FIT_ZOOM_MAX
		);
		this.x = (clientWidth - shown.w * this.zoom) / 2;
		this.y = (clientHeight - shown.h * this.zoom) / 2;
		this.#shown = shown;
	}

	/** The preview has changed. The view stays where it is, unless format or orientation differ. */
	follow(format: ExportFormat) {
		const next = this.#measure(format);
		if (!next) return;
		const last = this.#shown;
		if (last?.format !== format || last.w > last.h !== next.w > next.h) {
			this.fit(format);
			return;
		}
		this.zoom = clamp((this.zoom * last.w) / next.w, ZOOM_MIN, ZOOM_MAX);
		this.#shown = next;
	}

	/** The point under the pointer stays still. */
	#zoomAt({ clientX, clientY }: ClientPoint, factor: number) {
		if (!this.#view) return;
		const { left, top } = this.#view.getBoundingClientRect();
		const zoom = clamp(this.zoom * factor, ZOOM_MIN, ZOOM_MAX);
		const ratio = zoom / this.zoom;
		this.x = clientX - left - (clientX - left - this.x) * ratio;
		this.y = clientY - top - (clientY - top - this.y) * ratio;
		this.zoom = zoom;
	}

	#pan(dx: number, dy: number) {
		this.x += dx;
		this.y += dy;
	}

	onwheel = (e: WheelEvent) => {
		e.preventDefault();
		const action = this.#readWheel(e);
		if (action?.kind === 'pan') this.#pan(action.dx, action.dy);
		else if (action?.kind === 'zoom') this.#zoomAt(e, action.factor);
		else if (action) this.#zoomAt(e, action.delta < 0 ? WHEEL_FACTOR : 1 / WHEEL_FACTOR);
	};

	onpointerdown = (e: PointerEvent & { currentTarget: HTMLElement }) => {
		if (e.button !== 0) return;
		e.currentTarget.setPointerCapture(e.pointerId);
		this.#dragged = e;
	};

	onpointermove = (e: PointerEvent) => {
		if (!this.#dragged) return;
		this.#pan(e.clientX - this.#dragged.clientX, e.clientY - this.#dragged.clientY);
		this.#dragged = e;
	};

	onpointerup = () => {
		this.#dragged = null;
	};
}
