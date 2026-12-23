import { toBase64 } from '../lib/bytes';
import { withContent } from './svgDocument';
import { firstFontFamily } from './svgPrims';

function fontFace(name: string, file: Uint8Array): string {
	const family = name.replace(/[\\"]/g, '\\$&');
	const url = `data:font/ttf;base64,${toBase64(file)}`;
	return `@font-face{font-family:"${family}";src:url(${url}) format("truetype");font-weight:400;font-style:normal}`;
}

/**
 * Put in the SVG the files of its fonts, so that other programs draw the same characters as the
 * canvas. `fontFile` gives an empty one for the fonts it does not have.
 */
export function embedFonts(svg: string, fontFile: (name: string) => Uint8Array): string {
	const families = Array.from(svg.matchAll(/font-family="([^"]*)"/g), (m) => firstFontFamily(m[1]));
	const faces = [...new Set(families)].flatMap((name) => {
		const file = fontFile(name);
		return file.length > 0 ? [fontFace(name, file)] : [];
	});
	if (faces.length === 0) return svg;
	const style = `<defs><style type="text/css"><![CDATA[${faces.join('')}]]></style></defs>`;
	return withContent(svg, (drawing) => style + drawing);
}
