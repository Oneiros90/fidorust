/** Enhanced metafiles: a list of GDI calls, which Office programs can take apart. */

import type { Rgba } from '../lib/color';
import { MM_PER_LU } from '../lib/units';
import { svgBox } from './svgDocument';
import { boundingBox, type Box, type Point } from './svgMatrix';
import { parseSvgPrims, type Paint, type SvgLine, type SvgPrim, type SvgText } from './svgPrims';

const Record = {
	HEADER: 1,
	POLYBEZIER: 2,
	POLYGON: 3,
	POLYLINE: 4,
	EOF: 14,
	SETBKMODE: 18,
	SETPOLYFILLMODE: 19,
	SETTEXTALIGN: 22,
	SETTEXTCOLOR: 24,
	SAVEDC: 33,
	RESTOREDC: 34,
	MODIFYWORLDTRANSFORM: 36,
	SELECTOBJECT: 37,
	CREATEPEN: 38,
	CREATEBRUSHINDIRECT: 39,
	DELETEOBJECT: 40,
	ELLIPSE: 42,
	RECTANGLE: 43,
	ROUNDRECT: 44,
	EXTCREATEFONTINDIRECTW: 82,
	EXTTEXTOUTW: 84
} as const;

const SIGNATURE = 0x464d4520;
const VERSION = 0x10000;
const HEADER_BYTES = 88;
const TRANSPARENT = 1;
const WINDING = 2;
const DEFAULT_CHARSET = 1;
/** How texts are drawn: only the advanced mode can mirror them. */
const COMPATIBLE = 1;
const ADVANCED = 2;
/** The transform comes before the one that places the picture on the page. */
const LEFT_MULTIPLY = 2;
const LAST_SAVED = -1;

/** Slots of the objects in use. There is never more than one of each. */
const BRUSH = 1;
const PEN = 2;
const FONT = 3;
const HANDLES = 4;

/** Objects that are always there. */
const NULL_BRUSH = 0x80000005;
const NULL_PEN = 0x80000008;
const SYSTEM_FONT = 0x8000000d;

/** Characters of a font name, with the final zero. */
const FACE_CHARS = 32;
/** From the start of the record of a text to its characters. */
const TEXT_OFFSET = 76;
/** Thinner lines look the same without round ends. */
const MIN_ROUND_WIDTH = 1.5;

const colorRef = ([r, g, b]: Rgba) => r | (g << 8) | (b << 16);

/** Pack 16-bit values in pairs. */
function pack16(values: number[]): number[] {
	const packed: number[] = [];
	for (let i = 0; i < values.length; i += 2) packed.push(values[i] | ((values[i + 1] ?? 0) << 16));
	return packed;
}

/** The bits of 32-bit floating point numbers. */
function floatBits(values: number[]): Uint32Array {
	return new Uint32Array(Float32Array.from(values).buffer);
}

/** Every record is made of 32-bit values: its type, its length in bytes, and its fields. */
class Metafile {
	readonly #values: number[] = [];
	#records = 0;
	readonly #box: Box;
	readonly #scale: number;

	constructor(box: Box, scale: number) {
		this.#box = box;
		this.#scale = scale;
		this.#record(Record.SETBKMODE, [TRANSPARENT]);
		this.#record(Record.SETPOLYFILLMODE, [WINDING]);
	}

	draw(prim: SvgPrim) {
		switch (prim.kind) {
			case 'line':
				this.#paint({ ...prim, fill: null }, () => this.#points(Record.POLYLINE, prim.points));
				if (prim.strokeWidth >= MIN_ROUND_WIDTH) this.#roundEnds(prim);
				break;
			case 'bezier':
				this.#paint({ ...prim, fill: null }, () => this.#points(Record.POLYBEZIER, prim.points));
				break;
			case 'polygon':
				this.#paint(prim, () => this.#points(Record.POLYGON, prim.points));
				break;
			case 'ellipse':
				this.#paint(prim, () => this.#ellipse(prim.center, prim.radii));
				break;
			case 'rect':
				this.#paint(prim, () => this.#rect(prim.box, prim.radii));
				break;
			case 'text':
				this.#text(prim);
				break;
		}
	}

	finish(): Uint8Array<ArrayBuffer> {
		this.#record(Record.EOF, [0, 0, 20]);
		const { w, h } = this.#box;
		const [width, height] = [w, h].map((side) => Math.max(1, this.#size(side)));
		const mm = [w, h].map((side) => Math.max(1, Math.round(side * MM_PER_LU * this.#scale)));
		const frame = [w, h].map((side) => Math.round(side * (MM_PER_LU * 100) * this.#scale));
		const header = [
			...[Record.HEADER, HEADER_BYTES],
			...[0, 0, width - 1, height - 1],
			...[0, 0, ...frame],
			...[SIGNATURE, VERSION],
			HEADER_BYTES + this.#values.length * 4,
			this.#records + 1,
			HANDLES,
			// No description, no palette.
			...[0, 0, 0],
			...[width, height, ...mm]
		];
		return new Uint8Array(Uint32Array.from([...header, ...this.#values]).buffer);
	}

	#record(type: number, fields: number[]) {
		this.#values.push(type, (fields.length + 2) * 4);
		for (const field of fields) this.#values.push(field);
		this.#records += 1;
	}

	#size(length: number): number {
		return Math.round(length * this.#scale);
	}

	#place([x, y]: Point): Point {
		return [this.#size(x - this.#box.x), this.#size(y - this.#box.y)];
	}

	#select(object: number) {
		this.#record(Record.SELECTOBJECT, [object]);
	}

	#paint({ fill, stroke, strokeWidth }: Paint, shape: () => void) {
		if (fill) this.#record(Record.CREATEBRUSHINDIRECT, [BRUSH, 0, colorRef(fill), 0]);
		if (stroke) {
			const width = Math.max(1, this.#size(strokeWidth));
			this.#record(Record.CREATEPEN, [PEN, 0, width, 0, colorRef(stroke)]);
		}
		this.#select(fill ? BRUSH : NULL_BRUSH);
		this.#select(stroke ? PEN : NULL_PEN);
		shape();
		// An object in use cannot be deleted.
		this.#select(NULL_BRUSH);
		this.#select(NULL_PEN);
		if (fill) this.#record(Record.DELETEOBJECT, [BRUSH]);
		if (stroke) this.#record(Record.DELETEOBJECT, [PEN]);
	}

	#points(type: number, source: Point[]) {
		const points = source.map((p) => this.#place(p));
		const { x, y, w, h } = boundingBox(points);
		this.#record(type, [x, y, x + w, y + h, points.length, ...points.flat()]);
	}

	#ellipse([cx, cy]: Point, [rx, ry]: Point) {
		const corners: Point[] = [
			[cx - rx, cy - ry],
			[cx + rx, cy + ry]
		];
		this.#record(
			Record.ELLIPSE,
			corners.flatMap((p) => this.#place(p))
		);
	}

	#rect({ x, y, w, h }: Box, radii: Point) {
		const corners = [...this.#place([x, y]), ...this.#place([x + w, y + h])];
		if (radii[0] === 0 && radii[1] === 0) {
			this.#record(Record.RECTANGLE, corners);
		} else {
			const rounding = radii.map((r) => this.#size(r * 2));
			this.#record(Record.ROUNDRECT, [...corners, ...rounding]);
		}
	}

	/** The simplest pens, the only ones that every program draws, have flat ends. */
	#roundEnds({ points, stroke, strokeWidth }: SvgLine) {
		const r = strokeWidth / 2;
		this.#paint({ fill: stroke, stroke: null, strokeWidth: 0 }, () => {
			for (const end of points) this.#ellipse(end, [r, r]);
		});
	}

	/** Draw with the axis of a mirrored text turned and flipped, and its position as the origin. */
	#mirrored({ at, angle }: SvgText, draw: () => void) {
		const radians = (angle * Math.PI) / 180;
		const [cos, sin] = [Math.cos(radians), Math.sin(radians)];
		const matrix = floatBits([-cos, -sin, -sin, cos, ...this.#place(at)]);
		this.#record(Record.SAVEDC, []);
		this.#record(Record.MODIFYWORLDTRANSFORM, [...matrix, LEFT_MULTIPLY]);
		draw();
		this.#record(Record.RESTOREDC, [LAST_SAVED]);
	}

	#text(text: SvgText) {
		const height = Math.max(1, this.#size(text.fontSize));
		const width = Math.max(1, this.#size(text.textLength));
		const turn = text.mirrored ? 0 : Math.round(-text.angle * 10);
		const face = Array.from({ length: FACE_CHARS }, (_, i) =>
			i < FACE_CHARS - 1 ? text.fontFamily.charCodeAt(i) || 0 : 0
		);
		this.#record(Record.EXTCREATEFONTINDIRECTW, [
			FONT,
			...[-height, 0, turn, turn, text.bold ? 700 : 400],
			Number(text.italic) | (DEFAULT_CHARSET << 24),
			0,
			...pack16(face)
		]);
		this.#select(FONT);
		this.#record(Record.SETTEXTALIGN, [0]);
		this.#record(Record.SETTEXTCOLOR, [colorRef(text.fill)]);
		const chars = Array.from({ length: text.content.length }, (_, i) => text.content.charCodeAt(i));
		const write = ([x, y]: Point, mode: number) =>
			this.#record(Record.EXTTEXTOUTW, [
				...[x, y, x + width, y + height],
				...[mode, 0, 0],
				...[x, y, chars.length, TEXT_OFFSET],
				// No clipping, and the spacing of the font.
				...[0, 0, 0, 0, 0, 0],
				...pack16(chars)
			]);
		if (text.mirrored) this.#mirrored(text, () => write([0, 0], ADVANCED));
		else write(this.#place(text.at), COMPATIBLE);
		this.#select(SYSTEM_FONT);
		this.#record(Record.DELETEOBJECT, [FONT]);
	}
}

export function svgToEmf(svg: string, scale: number, background: Rgba | null) {
	const box = svgBox(svg);
	const file = new Metafile(box, Math.max(0.01, scale));
	if (background) {
		file.draw({
			kind: 'rect',
			box,
			radii: [0, 0],
			fill: background,
			stroke: null,
			strokeWidth: 0
		});
	}
	for (const prim of parseSvgPrims(svg)) file.draw(prim);
	return file.finish();
}
