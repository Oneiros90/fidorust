export function clamp(n: number, min: number, max: number): number {
	return Math.min(max, Math.max(min, n));
}

/** `min` when `n` is not a number, as when its field is empty. */
export function clampInt(n: number, min: number, max: number): number {
	const rounded = Math.round(n);
	return Number.isFinite(rounded) ? clamp(rounded, min, max) : min;
}
