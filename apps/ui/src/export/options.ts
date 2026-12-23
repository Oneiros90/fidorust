import type { Layer } from '../app/engineTypes';
import type { Rgba } from '../lib/color';
import { MM_PER_LU } from '../lib/units';

export const FILE_FORMATS = ['svg', 'png', 'pdf', 'emf'] as const;

export type ExportFormat = (typeof FILE_FORMATS)[number] | 'print';

export type Page = 'drawing' | 'a4' | 'letter';

export type Rotation = 0 | 90 | 180 | 270;

export type ExportOptions = {
	format: ExportFormat;
	marginMm: number;
	bw: boolean;
	layers: { show: boolean; color: Rgba }[];
	bgEnabled: boolean;
	bgColor: Rgba;
	/** Applied before the rotation. */
	flipH: boolean;
	flipV: boolean;
	/** Clockwise. */
	rotate: Rotation;
	/** Of SVG and EMF files. */
	scale: number;
	ppi: number;
	antiAlias: boolean;
	pdfPage: Page;
	pdfLandscape: boolean;
	pdfScale: number;
	printPage: Page;
	printLandscape: boolean;
	printScale: 'fit' | '1:1';
	printMarginMm: number;
};

export function defaultExportOptions(format: ExportFormat, layers: Layer[]): ExportOptions {
	return {
		format,
		marginMm: 2,
		bw: false,
		layers: layers.map(({ show, color }) => ({ show, color: [...color] })),
		bgEnabled: format !== 'svg' && format !== 'emf',
		bgColor: [255, 255, 255, 255],
		flipH: false,
		flipV: false,
		rotate: 0,
		scale: 1,
		ppi: 1200,
		antiAlias: true,
		pdfPage: 'drawing',
		pdfLandscape: false,
		pdfScale: 1,
		printPage: 'a4',
		printLandscape: false,
		printScale: 'fit',
		printMarginMm: 10
	};
}

/** Options of `export_svg`. */
export function engineOptions({ marginMm, bw, layers }: ExportOptions): string {
	return JSON.stringify({ margin_lu: marginMm / MM_PER_LU, bw, layers });
}

export function exportBackground({ bgEnabled, bgColor }: ExportOptions): Rgba | null {
	return bgEnabled && bgColor[3] > 0 ? bgColor : null;
}
