/** Four bytes. */
export type Rgba = [r: number, g: number, b: number, a: number];

export function rgbaCss([r, g, b, a]: Rgba): string {
	return a === 255
		? `rgb(${r},${g},${b})`
		: `rgba(${r},${g},${b},${Math.round((a / 255) * 1000) / 1000})`;
}
