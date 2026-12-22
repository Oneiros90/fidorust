import type { TextEdit } from '../app/engineTypes';
import { styleHasMirrored } from './textStyle';

export type { TextEdit };

export function parseEdit(raw: string): TextEdit | null {
	if (!raw || raw === 'null') return null;
	try {
		const o = JSON.parse(raw) as {
			text?: string;
			wx: number;
			wy: number;
			sx: number;
			sy: number;
			angle: number;
			style: number;
			screen_x: number;
			screen_y: number;
			zoom: number;
		};
		if (typeof o?.text !== 'string') return null;
		return {
			text: o.text,
			wx: o.wx,
			wy: o.wy,
			sx: o.sx,
			sy: o.sy,
			angle: o.angle,
			style: o.style,
			screenX: o.screen_x,
			screenY: o.screen_y,
			zoom: o.zoom
		};
	} catch {
		return null;
	}
}

export function dblClickOpensProperties(raw: string): boolean {
	if (!raw || raw === 'null') return false;
	try {
		return (JSON.parse(raw) as { action?: string }).action === 'properties';
	} catch {
		return false;
	}
}

/** Box of the text in CSS pixels, with the cell sizes and the angle the canvas draws it with. */
export function textOverlayLayout(edit: TextEdit, scale: number) {
	return {
		x: edit.screenX / scale,
		y: edit.screenY / scale,
		cellHeight: (Math.max(2, edit.sy) * edit.zoom) / scale,
		cellWidth: (Math.max(1.5, edit.sx) * edit.zoom) / scale,
		angle: edit.angle,
		mirrored: styleHasMirrored(edit.style),
		text: edit.text
	};
}

/** Width of a character of a monospace `family`, for a font size of 1. */
export function monoAdvance(family: string): number {
	const ctx = document.createElement('canvas').getContext('2d');
	if (!ctx) return 0.6;
	ctx.font = `100px ${family}`;
	return ctx.measureText('0').width / 100 || 0.6;
}
