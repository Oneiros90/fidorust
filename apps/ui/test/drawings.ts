/** Drawings like those of `export_svg`, for the tests of the exports. */

export function svg(content: string, viewBox = '10 20 200 100'): string {
	const [, , width, height] = viewBox.split(' ');
	const size = `width="${width}" height="${height}" viewBox="${viewBox}"`;
	return `<svg xmlns="http://www.w3.org/2000/svg" ${size}>${content}</svg>`;
}

export const LINE =
	'<line x1="10" y1="20" x2="110" y2="70" stroke="rgb(0,0,0)" stroke-width="0.50"/>';
export const CURVE =
	'<path d="M10,20 C20,30 40,30 50,20" fill="none" stroke="rgb(1,2,3)" stroke-width="0.50"/>';
export const TRIANGLE = '<polygon points="10,20 60,20 10,70" fill="none" stroke="rgb(0,0,192)"/>';
export const DISC = '<ellipse cx="60" cy="70" rx="20" ry="10" fill="rgba(0,192,0,0.5)"/>';
export const TEXT =
	'<text transform="translate(30,40) rotate(-90) scale(-1,1)" font-size="8" textLength="12"' +
	' font-family="&quot;Courier Prime&quot;,monospace" font-weight="bold"' +
	' fill="rgb(0,0,0)">R&amp;D</text>';
