import type { ClientPoint } from '../canvas/coords';

/** CSS pixels the pointer has to move for a press to become a drag. */
const THRESHOLD = 5;

export function isDrag(from: ClientPoint, to: ClientPoint): boolean {
	return Math.hypot(to.clientX - from.clientX, to.clientY - from.clientY) >= THRESHOLD;
}
