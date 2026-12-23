/** Selector of the elements that take what is typed. */
export const TEXT_FIELD = 'input, textarea, select, [contenteditable]';

/** Take the focus away from the element that has it: a field confirms its text. */
export function releaseFocus() {
	if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
}

export function focusAndSelect(node: HTMLInputElement) {
	node.focus();
	node.select();
}

/** For a field that replaces what has been clicked: the click would take the focus back. */
export function focusAndSelectSoon(node: HTMLInputElement) {
	queueMicrotask(() => focusAndSelect(node));
}
