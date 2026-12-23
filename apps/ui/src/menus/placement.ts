/** Keeps menus inside the window. */

/** Smallest distance from the edges, as in the size of `.menu-panel`. */
const MARGIN = 8;

export type MenuSide = 'left' | 'right' | 'below';

type Size = { width: number; height: number };
type Position = { left: number; top: number };
export type Box = Position & { right: number; bottom: number };

/** The position closest to `wanted`. A menu larger than the window starts at its first edge. */
export function keepInside({ left, top }: Position, menu: Size, view: Size): Position {
	return {
		left: Math.max(MARGIN, Math.min(left, view.width - menu.width - MARGIN)),
		top: Math.max(MARGIN, Math.min(top, view.height - menu.height - MARGIN))
	};
}

/** On the given side of a button, or on the opposite one when only there it fits. */
export function besideButton(button: Box, menu: Size, view: Size, side: MenuSide): Position {
	const above = button.top - MARGIN;
	const below = view.height - MARGIN - button.bottom;
	const before = button.left - MARGIN;
	const after = view.width - MARGIN - button.right;
	let { left, top } = button;
	if (side === 'below') {
		top = menu.height <= below || below >= above ? button.bottom : button.top - menu.height;
	} else {
		const [wanted, opposite] = side === 'right' ? [after, before] : [before, after];
		const onSide = menu.width <= wanted || (menu.width > opposite && wanted >= opposite);
		const toTheRight = onSide === (side === 'right');
		left = toTheRight ? button.right : button.left - menu.width;
	}
	return keepInside({ left, top }, menu, view);
}

/** Attachment that keeps a menu beside the button that comes before it. */
export function besidePreviousButton(side: MenuSide) {
	return (menu: HTMLElement) => {
		const button = menu.previousElementSibling!;
		const place = () => {
			const view = { width: window.innerWidth, height: window.innerHeight };
			const { left, top } = besideButton(
				button.getBoundingClientRect(),
				menu.getBoundingClientRect(),
				view,
				side
			);
			menu.style.left = `${left}px`;
			menu.style.top = `${top}px`;
		};
		// The size also changes when the menu opens, and it is not drawn until this has run.
		const observer = new ResizeObserver(place);
		observer.observe(menu);
		window.addEventListener('resize', place);
		return () => {
			observer.disconnect();
			window.removeEventListener('resize', place);
		};
	};
}
