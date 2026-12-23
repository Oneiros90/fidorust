import { STYLE_MIRRORED } from '../lib/textStyle';

/** A text or label being edited in place, as the engine gives it. Lengths are in LU. */
export type TextEdit = {
	text: string;
	/** Where the text starts on the sheet. */
	wx: number;
	wy: number;
	/** Size of the characters. */
	sx: number;
	sy: number;
	/** Degrees, counterclockwise. */
	angle: number;
	/** `STYLE_` bits. */
	style: number;
};

/** What a pane shows, in canvas pixels. */
type View = { zoom: number; panX: number; panY: number };

/** Where the canvas draws the text, and the cells of its characters, in CSS pixels. */
export function textBox(edit: TextEdit, { zoom, panX, panY }: View, pixelRatio: number) {
	const scale = zoom / pixelRatio;
	return {
		x: (edit.wx * zoom + panX) / pixelRatio,
		y: (edit.wy * zoom + panY) / pixelRatio,
		cellWidth: Math.max(1.5, edit.sx) * scale,
		cellHeight: Math.max(2, edit.sy) * scale,
		// The transform on the right comes first.
		transform: `scaleX(${edit.style & STYLE_MIRRORED ? -1 : 1}) rotate(${-edit.angle}deg)`
	};
}

/** Width of a character of a monospace `family`, for a font size of 1. */
export function monoAdvance(family: string): number {
	const context = document.createElement('canvas').getContext('2d')!;
	context.font = `100px ${family}`;
	return context.measureText('0').width / 100;
}
