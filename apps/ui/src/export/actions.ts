import type { Engine } from '../app/engine.svelte';
import { rgbaCss } from '../lib/color';
import { download } from '../lib/download';
import { MM_PER_LU } from '../lib/units';
import { svgToEmf } from './emf';
import { embedFonts } from './fonts';
import { applyLayout } from './layout';
import { engineOptions, exportBackground, type ExportOptions } from './options';
import { svgToPdf } from './pdf';
import { canvasToPng, rasterizeSvg } from './raster';
import { svgBox, withRootAttributes } from './svgDocument';

/** The sheet in focus, in the format that all the others are made from. */
export function drawingSvg(engine: Engine, opts: ExportOptions): string {
	const svg = engine.query((wasm) =>
		embedFonts(wasm.export_svg(engineOptions(opts)), (name) => wasm.font_file_bytes(name))
	);
	return applyLayout(svg, opts);
}

/** Download the drawing as `name`, without extension, or print it. */
export async function exportDrawing(name: string, svg: string, opts: ExportOptions) {
	const background = exportBackground(opts);
	switch (opts.format) {
		case 'svg': {
			const { w, h } = svgBox(svg);
			const size = { width: w * opts.scale, height: h * opts.scale };
			download(`${name}.svg`, withRootAttributes(svg, size), 'image/svg+xml');
			break;
		}
		case 'png':
			download(`${name}.png`, await canvasToPng(await rasterizeSvg(svg, opts)), 'image/png');
			break;
		case 'pdf':
			download(`${name}.pdf`, svgToPdf(svg, opts, background), 'application/pdf');
			break;
		case 'emf':
			download(`${name}.emf`, svgToEmf(svg, opts.scale, background), 'image/x-emf');
			break;
		case 'print':
			print(svg, opts);
	}
}

function print(svg: string, opts: ExportOptions) {
	const box = svgBox(svg);
	const [width, height] = [box.w, box.h].map((side) => `${side * MM_PER_LU}mm`);
	const orientation = opts.printLandscape ? 'landscape' : 'portrait';
	const page = {
		drawing: `${width} ${height}`,
		a4: `A4 ${orientation}`,
		letter: `letter ${orientation}`
	}[opts.printPage];
	const fit = opts.printScale === 'fit';
	const background = exportBackground(opts);

	const view = window.open('');
	if (!view) return;
	view.document.open();
	view.document.write(`<!DOCTYPE html><html><head><title>Print</title><style>
@page{size:${page};margin:${opts.printMarginMm}mm;}
html,body{margin:0;background:${background ? rgbaCss(background) : 'transparent'};}
svg{display:block;${fit ? 'width:100%;height:auto;max-height:100%;' : ''}}
</style></head><body>${fit ? svg : withRootAttributes(svg, { width, height })}</body></html>`);
	view.document.close();
	view.focus();
	view.print();
}
