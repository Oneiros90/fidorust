/** A position on the page, as in mouse events. */
export type ClientPoint = { clientX: number; clientY: number };

/** Canvas pixels in a CSS pixel. More than two would only be slower. */
export function pixelRatio(): number {
	return Math.min(window.devicePixelRatio || 1, 2);
}

/** Position in canvas pixels. */
export function canvasPoint(canvas: HTMLCanvasElement, at: ClientPoint): { x: number; y: number } {
	const box = canvas.getBoundingClientRect();
	const ratio = pixelRatio();
	return { x: (at.clientX - box.left) * ratio, y: (at.clientY - box.top) * ratio };
}

/** The pane under a position, and where in it, in canvas pixels. */
export function paneAt(canvases: readonly (HTMLCanvasElement | null)[], at: ClientPoint) {
	const inside = (canvas: HTMLCanvasElement | null) => {
		if (!canvas) return false;
		const { left, right, top, bottom } = canvas.getBoundingClientRect();
		const { clientX: x, clientY: y } = at;
		return x >= left && x <= right && y >= top && y <= bottom;
	};
	const pane = canvases.findIndex(inside);
	return pane < 0 ? null : { pane, ...canvasPoint(canvases[pane]!, at) };
}
