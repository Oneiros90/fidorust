import type { Box } from './svgMatrix';

const ROOT = /<svg\b([^>]*)>/;

/** What the drawing covers, in LU. */
export function svgBox(svg: string): Box {
	const viewBox = svg.match(/viewBox="([^"]*)"/)?.[1] ?? '';
	const [x, y, w, h] = viewBox.split(' ').map(Number);
	if (![x, y, w, h].every(Number.isFinite) || w <= 0 || h <= 0) throw new Error('Invalid SVG');
	return { x, y, w, h };
}

/** Set attributes of the root element, in place of those it has. */
export function withRootAttributes(svg: string, attributes: Record<string, string | number>) {
	const names = Object.keys(attributes).join('|');
	const added = Object.entries(attributes).map(([name, value]) => ` ${name}="${value}"`);
	return svg.replace(ROOT, (_, old: string) => {
		const kept = old.replace(new RegExp(`\\s(${names})="[^"]*"`, 'g'), '');
		return `<svg${kept}${added.join('')}>`;
	});
}

/** Rewrite what is inside the root element. */
export function withContent(svg: string, change: (content: string) => string): string {
	const start = svg.match(ROOT);
	const end = svg.lastIndexOf('</svg>');
	if (start?.index === undefined || end < 0) return svg;
	const from = start.index + start[0].length;
	return svg.slice(0, from) + change(svg.slice(from, end)) + svg.slice(end);
}
