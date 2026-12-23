import { clampInt } from '../lib/num';
import { LU_PER_INCH } from '../lib/units';
import { svgBox, withRootAttributes } from './svgDocument';

export const PPI_CHOICES = [72, 96, 150, 200, 300, 600, 1200];
export const PPI_MIN = 36;
export const PPI_MAX = 2400;
const PPI_DEFAULT = 300;

/** `ppi` comes from a number field, which may be empty. */
export function pngSize(svg: string, ppi: number): { w: number; h: number } {
	const { w, h } = svgBox(svg);
	const density = clampInt(ppi || PPI_DEFAULT, PPI_MIN, PPI_MAX);
	const scale = density / LU_PER_INCH;
	return { w: Math.max(1, Math.round(w * scale)), h: Math.max(1, Math.round(h * scale)) };
}

export async function rasterizeSvg(
	svg: string,
	{ ppi, antiAlias }: { ppi: number; antiAlias: boolean }
): Promise<HTMLCanvasElement> {
	const { w, h } = pngSize(svg, ppi);
	const image = new Image(w, h);
	const sized = withRootAttributes(svg, {
		width: w,
		height: h,
		// The canvas copies the image pixel by pixel: only the SVG itself can turn this off.
		...(antiAlias ? {} : { 'shape-rendering': 'crispEdges', 'text-rendering': 'optimizeSpeed' })
	});
	// An SVG in a blob URL often does not load the fonts it embeds.
	const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(sized)}`;
	await new Promise((resolve, reject) => {
		image.onload = resolve;
		image.onerror = () => reject(new Error('Failed to rasterize SVG'));
		image.src = url;
	});

	const canvas = document.createElement('canvas');
	canvas.width = w;
	canvas.height = h;
	const ctx = canvas.getContext('2d');
	if (!ctx) throw new Error('No 2D context');
	ctx.imageSmoothingEnabled = antiAlias;
	ctx.imageSmoothingQuality = 'high';
	ctx.drawImage(image, 0, 0, w, h);
	return canvas;
}

export function canvasToPng(canvas: HTMLCanvasElement): Promise<Blob> {
	return new Promise((resolve, reject) => {
		canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('PNG encode failed'))));
	});
}
