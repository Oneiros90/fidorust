import type { Rgba } from '../lib/color';
import { PT_PER_LU } from '../lib/units';
import type { ExportOptions } from './options';
import { paperSize, type PageSize } from './paper';
import { svgBox } from './svgDocument';
import type { Box, Point } from './svgMatrix';
import { parseSvgPrims, type Paint, type SvgPrim, type SvgText } from './svgPrims';

/** Largest side of a page as large as the drawing, in points. */
const MAX_SIDE = 720;
/** Around a drawing fitted in a sheet of paper, in points. */
const PAPER_MARGIN = 18;
/** Thinner strokes disappear in some viewers. */
const MIN_STROKE = 0.2;
/** Control points of the cubic curves that make a circle of radius 1. */
const KAPPA = 0.5522847498307936;

type PdfOptions = Pick<ExportOptions, 'pdfPage' | 'pdfLandscape' | 'pdfScale'>;

type PdfLayout = {
	page: PageSize;
	/** Points per LU. */
	scale: number;
	/** Top left corner of the drawing. */
	origin: Point;
};

export function pdfLayout(svg: string, opts: PdfOptions): PdfLayout {
	const { w, h } = svgBox(svg);
	const userScale = opts.pdfScale > 0 ? opts.pdfScale : 1;
	const page = paperSize(opts.pdfPage, opts.pdfLandscape);
	if (!page) {
		const scale = PT_PER_LU * userScale;
		const size = { w: Math.max(1, w * scale), h: Math.max(1, h * scale) };
		const fit = Math.min(1, MAX_SIDE / Math.max(size.w, size.h));
		return { page: { w: size.w * fit, h: size.h * fit }, scale: scale * fit, origin: [0, 0] };
	}
	const innerW = page.w - 2 * PAPER_MARGIN;
	const innerH = page.h - 2 * PAPER_MARGIN;
	const scale = Math.min(innerW / w, innerH / h) * userScale;
	return {
		page,
		scale,
		origin: [PAPER_MARGIN + (innerW - w * scale) / 2, PAPER_MARGIN + (innerH - h * scale) / 2]
	};
}

const num = (n: number) => n.toFixed(3);
const rgb = ([r, g, b]: Rgba) => [r, g, b].map((c) => num(c / 255)).join(' ');

/** Drawing instructions of a page. */
class Content {
	readonly #lines = ['1 J', '1 j'];
	/** Opacities used: each one is an entry in the resources of the page. */
	readonly alphas = new Set<number>();
	readonly #scale: number;
	/** Point of the page, whose vertical axis goes up. */
	readonly #place: (p: Point) => Point;

	constructor(svg: string, { page, scale, origin: [ox, oy] }: PdfLayout) {
		const box = svgBox(svg);
		this.#scale = scale;
		this.#place = ([x, y]) => [ox + (x - box.x) * scale, page.h - (oy + (y - box.y) * scale)];
	}

	toString() {
		return this.#lines.join('\n') + '\n';
	}

	background(color: Rgba, page: PageSize) {
		this.#paint({ fill: color, stroke: null, strokeWidth: 0 }, [
			`0 0 ${num(page.w)} ${num(page.h)} re`
		]);
	}

	draw(prim: SvgPrim) {
		switch (prim.kind) {
			case 'line':
			case 'bezier':
				return this.#paint({ ...prim, fill: null }, this.#line(prim.points, prim.kind));
			case 'polygon':
				return this.#paint(prim, [...this.#line(prim.points, 'line'), 'h']);
			case 'ellipse':
				return this.#paint(prim, this.#ellipse(prim.center, prim.radii));
			case 'rect':
				return this.#paint(prim, this.#rect(prim.box, prim.radii));
			case 'text':
				return this.#text(prim);
		}
	}

	#paint({ fill, stroke, strokeWidth }: Paint, path: string[]) {
		const color = fill ?? stroke;
		if (!color) return;
		this.#alpha(color);
		if (fill) this.#lines.push(`${rgb(fill)} rg`);
		if (stroke) {
			const width = Math.max(strokeWidth * this.#scale, MIN_STROKE);
			this.#lines.push(`${rgb(stroke)} RG`, `${num(width)} w`);
		}
		this.#lines.push(...path, fill && stroke ? 'B' : fill ? 'f' : 'S');
	}

	#alpha([, , , a]: Rgba) {
		this.alphas.add(a);
		this.#lines.push(`/A${a} gs`);
	}

	#op(name: string, ...points: Point[]): string {
		return [...points.flatMap(this.#place).map(num), name].join(' ');
	}

	#line([from, ...to]: Point[], kind: 'line' | 'bezier'): string[] {
		const rest = kind === 'line' ? to.map((p) => this.#op('l', p)) : [this.#op('c', ...to)];
		return [this.#op('m', from), ...rest];
	}

	#ellipse([cx, cy]: Point, [rx, ry]: Point): string[] {
		const at = (x: number, y: number): Point => [cx + x * rx, cy + y * ry];
		return [
			this.#op('m', at(1, 0)),
			this.#op('c', at(1, -KAPPA), at(KAPPA, -1), at(0, -1)),
			this.#op('c', at(-KAPPA, -1), at(-1, -KAPPA), at(-1, 0)),
			this.#op('c', at(-1, KAPPA), at(-KAPPA, 1), at(0, 1)),
			this.#op('c', at(KAPPA, 1), at(1, KAPPA), at(1, 0)),
			'h'
		];
	}

	#rect({ x, y, w, h }: Box, radii: Point): string[] {
		const rx = Math.min(radii[0], w / 2);
		const ry = Math.min(radii[1], h / 2);
		const [left, top, right, bottom] = [x, y, x + w, y + h];
		if (rx === 0 && ry === 0) {
			const corner = this.#place([left, bottom]);
			return [[...corner, w * this.#scale, h * this.#scale].map(num).join(' ') + ' re'];
		}
		/** The side that ends at `from`, then the corner up to where the next side starts. */
		const side = (from: Point, corner: Point, to: Point) => {
			const control = ([px, py]: Point): Point => [
				px + (corner[0] - px) * KAPPA,
				py + (corner[1] - py) * KAPPA
			];
			return [this.#op('l', from), this.#op('c', control(from), control(to), to)];
		};
		return [
			this.#op('m', [left + rx, top]),
			...side([right - rx, top], [right, top], [right, top + ry]),
			...side([right, bottom - ry], [right, bottom], [right - rx, bottom]),
			...side([left + rx, bottom], [left, bottom], [left, bottom - ry]),
			...side([left, top + ry], [left, top], [left + rx, top]),
			'h'
		];
	}

	#text(text: SvgText) {
		const size = Math.max(text.fontSize * this.#scale, 0.5);
		const angle = (-text.angle * Math.PI) / 180;
		const [cos, sin] = [Math.cos(angle), Math.sin(angle)];
		const ascent = text.fontSize * 0.8;
		const baseline = this.#place([text.at[0] - ascent * sin, text.at[1] + ascent * cos]);
		const along = text.mirrored ? -size : size;
		const matrix = [along * cos, -along * sin, size * sin, size * cos, ...baseline];
		// Characters of Courier are 0.6 times as wide as the font size.
		const natural = text.content.length * size * 0.6;
		const stretch = ((text.textLength * this.#scale) / natural) * 100;
		this.#alpha(text.fill);
		this.#lines.push(
			`${rgb(text.fill)} rg`,
			'BT',
			'/F1 1 Tf',
			`${num(Math.max(stretch, 1))} Tz`,
			`${matrix.map(num).join(' ')} Tm`,
			`${pdfString(text.content)} Tj`,
			'ET'
		);
	}
}

/** The standard fonts only have the characters of Latin-1. */
function pdfString(text: string): string {
	const chars = Array.from(text, (char) => {
		const code = char.codePointAt(0)!;
		if ('\\()'.includes(char)) return `\\${char}`;
		if (code >= 32 && code <= 126) return char;
		return code < 256 ? `\\${code.toString(8).padStart(3, '0')}` : '?';
	});
	return `(${chars.join('')})`;
}

/** All of it is ASCII, so that the lengths and the offsets in the file count characters. */
function pdfFile({ page }: PdfLayout, content: Content): string {
	const alphas = Array.from(content.alphas, (a) => {
		const opacity = num(a / 255);
		return `/A${a} << /Type /ExtGState /ca ${opacity} /CA ${opacity} >>`;
	});
	const font = '<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>';
	const resources = `<< /Font << /F1 ${font} >> /ExtGState << ${alphas.join(' ')} >> >>`;
	const mediaBox = `[0 0 ${num(page.w)} ${num(page.h)}]`;
	const stream = content.toString();
	const objects = [
		'<< /Type /Catalog /Pages 2 0 R >>',
		'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
		`<< /Type /Page /Parent 2 0 R /MediaBox ${mediaBox} /Contents 4 0 R /Resources ${resources} >>`,
		`<< /Length ${stream.length} >>\nstream\n${stream}\nendstream`
	];

	let file = '%PDF-1.4\n';
	const offsets = objects.map((object, i) => {
		const offset = file.length;
		file += `${i + 1} 0 obj\n${object}\nendobj\n`;
		return offset;
	});
	const size = objects.length + 1;
	const entries = offsets.map((offset) => `${String(offset).padStart(10, '0')} 00000 n \n`);
	return (
		`${file}xref\n0 ${size}\n0000000000 65535 f \n${entries.join('')}` +
		`trailer\n<< /Size ${size} /Root 1 0 R >>\nstartxref\n${file.length}\n%%EOF\n`
	);
}

export function svgToPdf(svg: string, opts: PdfOptions, background: Rgba | null): Blob {
	const layout = pdfLayout(svg, opts);
	const content = new Content(svg, layout);
	if (background) content.background(background, layout.page);
	for (const prim of parseSvgPrims(svg)) content.draw(prim);
	return new Blob([pdfFile(layout, content)], { type: 'application/pdf' });
}
