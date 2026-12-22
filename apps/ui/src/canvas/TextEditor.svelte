<!--
	Caret and selection of the text being edited in place. The characters are those of the canvas,
	so that they look the same as when the text is not being edited; the field on top is transparent
	and only has to keep the same cells.
-->
<script lang="ts">
	import { focusAndSelect } from '../lib/focus';
	import { monoAdvance } from '../lib/textEdit';
	import { untrack } from 'svelte';

	let {
		text,
		x,
		y,
		cellHeight,
		cellWidth,
		angle,
		mirrored,
		onType,
		onCommit,
		onCancel
	}: {
		text: string;
		x: number;
		y: number;
		cellHeight: number;
		cellWidth: number;
		/** Degrees, counterclockwise. */
		angle: number;
		mirrored: boolean;
		/** Returns whether the canvas draws the text. */
		onType: (value: string) => boolean;
		onCommit: (value: string) => void;
		onCancel: () => void;
	} = $props();

	let value = $state(untrack(() => text));
	let drawn = $state(true);
	let advance = $state(0.6);
	let closed = false;

	function attach(node: HTMLInputElement) {
		untrack(() => {
			advance = monoAdvance(getComputedStyle(node).fontFamily);
			drawn = onType(value);
		});
		focusAndSelect(node);
	}

	function commit() {
		if (closed) return;
		closed = true;
		onCommit(value);
	}

	function cancel() {
		if (closed) return;
		closed = true;
		onCancel();
	}

	const letterSpacing = $derived(cellWidth - cellHeight * advance);
	const width = $derived(([...value].length + 1) * cellWidth);
	const transform = $derived(`rotate(${-angle}deg) scaleX(${mirrored ? -1 : 1})`);
</script>

<input
	{@attach attach}
	bind:value
	class={['scene-text', drawn && 'drawn']}
	aria-label="Edit text"
	spellcheck="false"
	autocomplete="off"
	style:left="{x}px"
	style:top="{y}px"
	style:width="{width}px"
	style:height="{cellHeight}px"
	style:font-size="{cellHeight}px"
	style:letter-spacing="{letterSpacing}px"
	style:transform
	oninput={() => (drawn = onType(value))}
	onkeydown={(e) => {
		e.stopPropagation();
		if (e.key === 'Enter') {
			e.preventDefault();
			// The Enter that opened the editor may still be held down.
			if (!e.repeat) commit();
		} else if (e.key === 'Escape') {
			e.preventDefault();
			cancel();
		}
	}}
	onblur={commit}
/>

<style>
	.scene-text {
		position: absolute;
		z-index: var(--z-flyout);
		box-sizing: border-box;
		margin: 0;
		padding: 0;
		border: 0;
		border-radius: 0;
		outline: 1px dashed var(--accent);
		outline-offset: 2px;
		background: transparent;
		color: var(--fg);
		font-family: var(--mono);
		font-variant-ligatures: none;
		text-rendering: geometricPrecision;
		line-height: 1;
		transform-origin: 0 0;
		caret-color: var(--accent);
	}
	.drawn {
		color: transparent;
	}
	.scene-text::selection {
		background: color-mix(in srgb, var(--accent) 35%, transparent);
	}
	.drawn::selection {
		color: transparent;
	}
</style>
