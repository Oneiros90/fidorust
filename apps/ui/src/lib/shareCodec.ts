import { fromBase64, toBase64 } from './bytes';

const FORMAT = 'deflate-raw';

/** Compressed, so that a drawing fits in a link. */
export async function encodeProject(fcd: string): Promise<string> {
	const stream = new Blob([fcd]).stream().pipeThrough(new CompressionStream(FORMAT));
	return toBase64(new Uint8Array(await new Response(stream).arrayBuffer()));
}

export function decodeProject(encoded: string): Promise<string> {
	const stream = new Blob([fromBase64(encoded)]).stream();
	return new Response(stream.pipeThrough(new DecompressionStream(FORMAT))).text();
}

export function shareUrl(encoded: string): string {
	const { origin, pathname } = window.location;
	return `${origin}${pathname}?project=${encodeURIComponent(encoded)}`;
}

export function looksLikeFcd(text: string): boolean {
	return ['FIDOCAD', 'LI ', 'MC '].some((mark) => text.includes(mark));
}
