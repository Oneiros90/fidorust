/** Reads back the SVG of the engine, to write it in the formats that browsers do not. */

import { DEFAULT_FONT } from '../app/engineTypes';
import type { Rgba } from '../lib/color';
import {
	transformBox,
	transformPoint,
	transformRadii,
	transformVector,
	type Box,
	type Matrix,
	type Point
} from './svgMatrix';

export type Paint = { fill: Rgba | null; stroke: Rgba | null; strokeWidth: number };

export type SvgText = {
	kind: 'text';
	at: Point;
	content: string;
	fontSize: number;
	fontFamily: string;
	fill: Rgba;
	bold: boolean;
	italic: boolean;
	mirrored: boolean;
	/** Degrees, clockwise. */
	angle: number;
	textLength: number;
};

export type SvgLine = {
	kind: 'line' | 'bezier';
	/** The ends of a segment, or the four points of a cubic curve. */
	points: Point[];
	stroke: Rgba;
	strokeWidth: number;
};

export type SvgPrim =
	| SvgLine
	| ({ kind: 'polygon'; points: Point[] } & Paint)
	| ({ kind: 'ellipse'; center: Point; radii: Point } & Paint)
	| ({ kind: 'rect'; box: Box; radii: Point } & Paint)
	| SvgText;

const HOLE: Paint = { fill: [255, 255, 255, 255], stroke: null, strokeWidth: 0 };

class Attributes {
	#values: Map<string, string>;

	constructor(source: string) {
		const pairs = source.matchAll(/([\w-]+)="([^"]*)"/g);
		this.#values = new Map(Array.from(pairs, ([, name, value]) => [name, value]));
	}

	text(name: string): string {
		return this.#values.get(name) ?? '';
	}

	/** 0 when it is not there. */
	number(name: string): number {
		return Number(this.text(name)) || 0;
	}

	numbers(...names: string[]): number[] {
		return names.map((name) => this.number(name));
	}

	color(name: string): Rgba | null {
		const [r, g, b, a = 1] =
			this.text(name)
				.match(/[\d.]+/g)
				?.map(Number) ?? [];
		return b === undefined ? null : [r, g, b, Math.round(a * 255)];
	}

	paint(): Paint {
		return {
			fill: this.color('fill'),
			stroke: this.color('stroke'),
			strokeWidth: this.number('stroke-width')
		};
	}
}

export function parseSvgPrims(svg: string): SvgPrim[] {
	const drawing = svg.replace(/<defs>[\s\S]*?<\/defs>/g, '');
	const shapes = Array.from(drawing.matchAll(/<(\w+)\s([^>]*?)\/>/g), ([, tag, attributes]) =>
		parseShape(tag, new Attributes(attributes))
	);
	const texts = Array.from(
		drawing.matchAll(/<text\s([^>]*)>([^<]*)<\/text>/g),
		([, tag, content]) => parseText(new Attributes(tag), content)
	);
	const prims = [...shapes, ...texts].filter((prim) => prim !== null);
	const matrix = svg.match(/<g data-export-xform="1" transform="matrix\(([^)]*)\)">/);
	if (!matrix) return prims;
	const m = matrix[1].split(' ').map(Number) as Matrix;
	return prims.map((prim) => transformPrim(prim, m));
}

function parseShape(tag: string, a: Attributes): SvgPrim | null {
	switch (tag) {
		case 'line': {
			const [x1, y1, x2, y2] = a.numbers('x1', 'y1', 'x2', 'y2');
			return parseLine('line', a, [
				[x1, y1],
				[x2, y2]
			]);
		}
		case 'path':
			return parseLine('bezier', a, parsePoints(a.text('d')));
		case 'polygon':
			return { kind: 'polygon', points: parsePoints(a.text('points')), ...a.paint() };
		case 'ellipse':
			return parseEllipse(a, a.number('rx'), a.number('ry'), a.paint());
		case 'circle': {
			const r = a.number('r');
			return parseEllipse(a, r, r, a.text('class') === 'pad-hole' ? HOLE : a.paint());
		}
		case 'rect': {
			// Not part of the drawing: every format has its own background.
			if (a.text('class') === 'export-bg') return null;
			const [x, y, w, h] = a.numbers('x', 'y', 'width', 'height');
			const radii: Point = [a.number('rx'), a.number('ry')];
			return { kind: 'rect', box: { x, y, w, h }, radii, ...a.paint() };
		}
		default:
			return null;
	}
}

function parseLine(kind: SvgLine['kind'], a: Attributes, points: Point[]): SvgLine | null {
	const stroke = a.color('stroke');
	return stroke && { kind, points, stroke, strokeWidth: a.number('stroke-width') };
}

function parseEllipse(a: Attributes, rx: number, ry: number, paint: Paint): SvgPrim {
	return { kind: 'ellipse', center: [a.number('cx'), a.number('cy')], radii: [rx, ry], ...paint };
}

function parsePoints(source: string): Point[] {
	const pairs = source.matchAll(/([-\d.]+),([-\d.]+)/g);
	return Array.from(pairs, ([, x, y]) => [Number(x), Number(y)]);
}

function parseText(a: Attributes, content: string): SvgText | null {
	const fill = a.color('fill');
	if (!fill) return null;
	const transform = a.text('transform');
	const [moved] = parsePoints(transform);
	return {
		kind: 'text',
		at: moved ?? [a.number('x'), a.number('y')],
		content: decodeXml(content),
		fontSize: a.number('font-size'),
		fontFamily: firstFontFamily(a.text('font-family')),
		fill,
		bold: a.text('font-weight') === 'bold',
		italic: a.text('font-style') === 'italic',
		mirrored: transform.includes('scale(-1'),
		angle: Number(transform.match(/rotate\(([-\d.]+)/)?.[1] ?? 0),
		textLength: a.number('textLength')
	};
}

const ENTITIES: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" };

function decodeXml(text: string): string {
	return text.replace(/&(amp|lt|gt|quot|apos);/g, (_, name: string) => ENTITIES[name]);
}

/** First of the list in a `font-family` attribute, like `&quot;Courier Prime&quot;,monospace`. */
export function firstFontFamily(attribute: string): string {
	const first = decodeXml(attribute).split(',')[0];
	return first.replaceAll('"', '').trim() || DEFAULT_FONT;
}

function transformPrim(prim: SvgPrim, m: Matrix): SvgPrim {
	switch (prim.kind) {
		case 'line':
		case 'bezier':
		case 'polygon':
			return { ...prim, points: prim.points.map((p) => transformPoint(m, p)) };
		case 'ellipse':
			return {
				...prim,
				center: transformPoint(m, prim.center),
				radii: transformRadii(m, ...prim.radii)
			};
		case 'rect':
			return {
				...prim,
				box: transformBox(m, prim.box),
				radii: transformRadii(m, ...prim.radii)
			};
		case 'text': {
			const angle = (prim.angle * Math.PI) / 180;
			const [dx, dy] = transformVector(m, Math.cos(angle), Math.sin(angle));
			const flips = m[0] * m[3] < m[1] * m[2];
			return {
				...prim,
				at: transformPoint(m, prim.at),
				angle: (Math.atan2(dy, dx) * 180) / Math.PI,
				mirrored: prim.mirrored !== flips
			};
		}
	}
}
