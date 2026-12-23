/** Lets the pointer cross the other items on its way to a submenu, without closing it. */

import type { Box } from './placement';

/** How long the pointer can stay out of the item without getting closer to the submenu, in ms. */
const PATIENCE = 300;

type Pointer = { x: number; y: number };

function contains({ left, top, right, bottom }: Box, { x, y }: Pointer): boolean {
	return x >= left && x < right && y >= top && y < bottom;
}

/** The side of a menu that faces the pointer, or null when the pointer is above or below it. */
function facingSide({ x }: Pointer, menu: Box): number | null {
	if (x < menu.left) return menu.left;
	return x > menu.right ? menu.right : null;
}

/** From the pointer to the side of the menu that faces it, for `clip-path`. */
export function safeTriangle(pointer: Pointer, menu: Box): string | null {
	const side = facingSide(pointer, menu);
	if (side === null) return null;
	const { x, y } = pointer;
	return `polygon(${x}px ${y}px, ${side}px ${menu.top}px, ${side}px ${menu.bottom}px)`;
}

/**
 * Attachment for the element around an item and its submenu, which stays open while the pointer
 * is over that element. A transparent triangle inside it covers the items on the way.
 */
export function keepOpenOnTheWay(around: HTMLElement) {
	const [item, menu] = around.children;
	const cover = document.createElement('div');
	let timer = 0;
	let nearest = Infinity;

	const uncover = () => {
		clearTimeout(timer);
		cover.remove();
	};

	const follow = (e: PointerEvent) => {
		// Fingers do not hover.
		if (e.pointerType !== 'mouse') return;
		const box = menu.getBoundingClientRect();
		if (contains(item.getBoundingClientRect(), e)) {
			uncover();
			const triangle = safeTriangle(e, box);
			if (!triangle) return;
			nearest = Infinity;
			cover.style.clipPath = triangle;
			around.append(cover);
		} else if (e.target === cover) {
			const distance = Math.abs(e.x - (facingSide(e, box) ?? e.x));
			if (distance >= nearest) return;
			nearest = distance;
			clearTimeout(timer);
			timer = window.setTimeout(uncover, PATIENCE);
		} else {
			uncover();
		}
	};

	/** A click is for the item under the triangle. */
	const passClick = (e: MouseEvent) => {
		uncover();
		const below = document.elementFromPoint(e.x, e.y);
		if (below instanceof HTMLElement) below.click();
	};

	cover.style.cssText = 'position: fixed; inset: 0; z-index: 1';
	cover.addEventListener('click', passClick);
	around.addEventListener('pointermove', follow);
	around.addEventListener('pointerleave', uncover);
	return () => {
		uncover();
		around.removeEventListener('pointermove', follow);
		around.removeEventListener('pointerleave', uncover);
	};
}
