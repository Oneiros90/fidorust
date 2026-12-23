/** `null` when `svg` is not an SVG document. */
export function parseSvgElement(svg: string): SVGElement | null {
	const root = new DOMParser().parseFromString(svg, 'image/svg+xml').documentElement;
	return root instanceof SVGElement ? document.importNode(root, true) : null;
}

/** Attachment that fills an element with an SVG document. */
export function attachSvg(svg: string) {
	return (node: HTMLElement) => {
		const el = parseSvgElement(svg);
		if (el) node.replaceChildren(el);
	};
}
