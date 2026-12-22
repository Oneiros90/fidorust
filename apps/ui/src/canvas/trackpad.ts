/** A pause this long ends a scroll: the next event may come from another device. */
const SCROLL_GAP_MS = 200;
/** `wheelDelta` of one full wheel notch. */
const NOTCH = 120;
/** Smallest `wheelDelta` of a notched wheel on macOS: a tenth of a line, rounded down. */
const MIN_NOTCH = 11;
/** Pinches arrive as Ctrl+wheel with deltas far below this; a real Ctrl+wheel notch is above. */
const MAX_PINCH_DELTA = 50;

export type WheelAction =
	| { kind: 'step'; delta: number }
	| { kind: 'pan'; dx: number; dy: number }
	| { kind: 'zoom'; factor: number };

type Device = 'mouse' | 'trackpad';
type LegacyWheelEvent = WheelEvent & { wheelDeltaX?: number; wheelDeltaY?: number };

function notchOf(e: LegacyWheelEvent): number {
	return Math.abs(e.wheelDeltaY || e.wheelDeltaX || 0);
}

/** The device, when this event alone settles it: only trackpads move diagonally or this little. */
function certainDevice(e: WheelEvent): Device | null {
	// Firefox reports lines for mice, but only to pages that read deltaMode before the deltas.
	if (e.deltaMode !== WheelEvent.DOM_DELTA_PIXEL) return 'mouse';
	if (e.deltaX !== 0 && e.deltaY !== 0) return 'trackpad';
	return notchOf(e) < MIN_NOTCH ? 'trackpad' : null;
}

/**
 * Otherwise go by the shape: wheels turn by full notches or, on macOS, by accelerated fractions
 * of a line (4.000244140625 px and up), while trackpads report whole pixels.
 */
function likelyDevice(e: WheelEvent): Device {
	const wholePixels = Number.isInteger((e.deltaY || e.deltaX) * 2);
	return notchOf(e) % NOTCH === 0 || !wholePixels ? 'mouse' : 'trackpad';
}

/**
 * Browsers do not say which device a wheel event comes from. Trackpad scrolls start small, but
 * midway a fast one can look like a wheel, so a scroll keeps its device until an event settles
 * it. A Magic Mouse scrolls like a trackpad and counts as one.
 */
export function makeWheelReader() {
	let device: Device = 'mouse';
	let last = -Infinity;
	return function readWheel(e: WheelEvent): WheelAction | null {
		const certain = certainDevice(e);
		const delta = e.deltaY || e.deltaX;
		if (delta === 0) return null;
		if (e.ctrlKey && certain !== 'mouse' && Math.abs(delta) < MAX_PINCH_DELTA) {
			// Inverse of the 100 * ln(scale) browsers use to turn a pinch into a wheel delta.
			return { kind: 'zoom', factor: Math.exp(-delta / 100) };
		}
		const now = performance.now();
		const continues = now - last < SCROLL_GAP_MS;
		last = now;
		device = certain ?? (continues ? device : likelyDevice(e));
		if (device === 'mouse' || e.ctrlKey) return { kind: 'step', delta };
		return { kind: 'pan', dx: -e.deltaX, dy: -e.deltaY };
	};
}

/**
 * Safari and WKWebView (the macOS app) report pinches as these. Recent versions add a Ctrl+wheel
 * for each one that is not prevented, so preventing them also avoids zooming twice.
 */
type GestureEvent = UIEvent & { scale: number; clientX: number; clientY: number };

export function listenPinch(
	node: HTMLElement,
	onPinch: (at: { clientX: number; clientY: number }, factor: number) => void
): () => void {
	// On touch screens the same events come from fingers that are already drawing.
	if (navigator.maxTouchPoints > 0) return () => {};
	let scale = 1;
	const start = (e: Event) => {
		e.preventDefault();
		scale = 1;
	};
	const change = (e: Event) => {
		e.preventDefault();
		const g = e as GestureEvent;
		if (!(g.scale > 0)) return;
		onPinch(g, g.scale / scale);
		scale = g.scale;
	};
	const end = (e: Event) => e.preventDefault();
	node.addEventListener('gesturestart', start);
	node.addEventListener('gesturechange', change);
	node.addEventListener('gestureend', end);
	return () => {
		node.removeEventListener('gesturestart', start);
		node.removeEventListener('gesturechange', change);
		node.removeEventListener('gestureend', end);
	};
}
