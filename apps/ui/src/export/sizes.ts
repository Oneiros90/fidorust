/** Sizes shown while exporting. */

import { formatCm, luToCm, ptToCm } from '../lib/units';
import type { ExportOptions, Page } from './options';
import { paperSize, type PageSize } from './paper';
import { pdfLayout } from './pdf';
import { pngSize } from './raster';
import { svgBox } from './svgDocument';

const pageLabel = ({ w, h }: PageSize) => formatCm(ptToCm(w), ptToCm(h));

/** `null` for a page as large as the drawing. */
export function paperLabel(page: Page, landscape = false): string | null {
	const size = paperSize(page, landscape);
	return size && pageLabel(size);
}

export function drawingLabel(svg: string, scale = 1): string {
	const { w, h } = svgBox(svg);
	return formatCm(luToCm(w) * scale, luToCm(h) * scale);
}

/** `null` when it is not an SVG or EMF file, or its size does not change. */
export function scaledLabel(svg: string, { format, scale }: ExportOptions): string | null {
	const scalable = format === 'svg' || format === 'emf';
	return scalable && scale !== 1 ? drawingLabel(svg, scale) : null;
}

export function pdfPageLabel(svg: string, opts: ExportOptions): string | null {
	return opts.format === 'pdf' ? pageLabel(pdfLayout(svg, opts).page) : null;
}

export function pixelsLabel(svg: string, { format, ppi }: ExportOptions): string | null {
	if (format !== 'png') return null;
	const { w, h } = pngSize(svg, ppi);
	return `${w} × ${h} px`;
}
