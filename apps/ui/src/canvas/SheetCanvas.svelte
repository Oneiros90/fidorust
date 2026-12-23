<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { Engine } from '../app/engine.svelte';
	import { pixelRatio } from './coords';
	import { SheetPointer } from './sheetPointer.svelte';
	import TextEditor from './TextEditor.svelte';

	let { pane }: { pane: number } = $props();

	const app = getAppSession();
	const pointer = untrack(() => new SheetPointer(app, pane));

	function attach(canvas: HTMLCanvasElement) {
		const { engine } = app;
		if (!engine) return;
		const detach = engine.attachCanvas(pane, canvas);
		resize(engine, canvas);
		const observer = new ResizeObserver(() => resize(engine, canvas));
		observer.observe(canvas);
		return () => {
			observer.disconnect();
			detach();
		};
	}

	/** One pixel of the canvas for each pixel of the screen. */
	function resize(engine: Engine, canvas: HTMLCanvasElement) {
		const { width, height } = canvas.getBoundingClientRect();
		const ratio = pixelRatio();
		canvas.width = Math.max(1, Math.floor(width * ratio));
		canvas.height = Math.max(1, Math.floor(height * ratio));
		const fit = app.sheets.paneToFit === pane && width > 1 && height > 1;
		engine.draw((wasm) => {
			wasm.resize_pane(pane, canvas.width, canvas.height);
			if (fit) wasm.fit_pane(pane);
		});
		if (fit) {
			app.sheets.paneToFit = null;
			engine.refresh();
		}
	}
</script>

<svelte:window onmousedowncapture={pointer.onmousedown} />

<div>
	<canvas
		data-pane={pane}
		{@attach attach}
		{@attach pointer.attach}
		style:cursor={pointer.cursor}
		onpointerdown={pointer.onpointerdown}
		onpointermove={pointer.onpointermove}
		onpointerup={pointer.onpointerup}
		onpointercancel={pointer.onpointercancel}
		onpointerleave={pointer.onpointerleave}
		ondblclick={pointer.ondblclick}
		onauxclick={pointer.onauxclick}
		oncontextmenu={pointer.oncontextmenu}
		onwheel={pointer.onwheel}
	></canvas>
	{#if app.engine && app.ui.textEdit?.pane === pane}
		<TextEditor engine={app.engine} edit={app.ui.textEdit} />
	{/if}
</div>

<style>
	div {
		flex: 1;
		min-width: 0;
		min-height: 0;
		position: relative;
		background: var(--canvas-bg);
	}
	canvas {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		touch-action: none;
	}
</style>
