import type { Page } from './options';

/** Points. */
export type PageSize = { w: number; h: number };

const PAPER = {
	a4: { w: 595.28, h: 841.89 },
	letter: { w: 612, h: 792 }
};

/** `null` for a page as large as the drawing. */
export function paperSize(page: Page, landscape: boolean): PageSize | null {
	if (page === 'drawing') return null;
	const { w, h } = PAPER[page];
	return landscape ? { w: h, h: w } : { w, h };
}
