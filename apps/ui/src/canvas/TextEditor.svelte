<!--
	Caret and selection of the text being edited in place. The characters are those of the canvas,
	so that they look the same as when the text is not being edited: the field on top is transparent
	and only has to keep the same cells.
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { Engine } from '../app/engine.svelte';
	import { focusAndSelect } from '../lib/focus';
	import { pixelRatio } from './coords';
	import { monoAdvance, textBox, type TextEdit } from './textEdit';

	let { engine, edit }: { engine: Engine; edit: TextEdit & { pane: number } } = $props();

	const app = getAppSession();
	let value = $state(untrack(() => edit.text));
	let advance = $state(0);
	let closed = false;

	const box = $derived.by(() => {
		const { pane_zoom, pane_pan_x, pane_pan_y } = engine.status;
		const { pane } = edit;
		const view = { zoom: pane_zoom[pane], panX: pane_pan_x[pane], panY: pane_pan_y[pane] };
		return textBox(edit, view, pixelRatio());
	});

	function attach(node: HTMLInputElement) {
		advance = monoAdvance(getComputedStyle(node).fontFamily);
		focusAndSelect(node);
	}

	function close(command: 'commit' | 'cancel') {
		// The field also loses the focus when it is removed.
		if (closed) return;
		closed = true;
		app.ui.textEdit = null;
		engine.mutate((wasm) => {
			if (command === 'commit') wasm.commit_text_edit(value);
			else wasm.cancel_text_edit();
		});
	}

	function onkeydown(e: KeyboardEvent) {
		e.stopPropagation();
		if (e.key !== 'Enter' && e.key !== 'Escape') return;
		e.preventDefault();
		if (e.key === 'Escape') close('cancel');
		// The Enter that opened the editor may still be held down.
		else if (!e.repeat) close('commit');
	}
</script>

<input
	{@attach attach}
	bind:value
	aria-label={app.t.editText}
	spellcheck="false"
	autocomplete="off"
	style:left="{box.x}px"
	style:top="{box.y}px"
	style:width="{([...value].length + 1) * box.cellWidth}px"
	style:height="{box.cellHeight}px"
	style:font-size="{box.cellHeight}px"
	style:letter-spacing="{box.cellWidth - box.cellHeight * advance}px"
	style:transform={box.transform}
	oninput={() => engine.draw((wasm) => wasm.set_typed_text(value))}
	{onkeydown}
	onblur={() => close('commit')}
/>

<style>
	input {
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
		color: transparent;
		font-family: var(--mono);
		font-variant-ligatures: none;
		text-rendering: geometricPrecision;
		line-height: 1;
		transform-origin: 0 0;
		caret-color: var(--accent);
	}
	input::selection {
		background: color-mix(in srgb, var(--accent) 35%, transparent);
		color: transparent;
	}
</style>
