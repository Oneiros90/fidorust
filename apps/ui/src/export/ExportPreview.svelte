<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { parseSvgElement } from '../lib/svgElement';
	import { exportBackground, type ExportOptions } from './options';
	import { svgToPdf } from './pdf';
	import { PreviewCamera } from './previewCamera.svelte';
	import { rasterizeSvg } from './raster';
	import { drawingLabel, paperLabel, pdfPageLabel, pixelsLabel, scaledLabel } from './sizes';

	let { svg, opts, label }: { svg: string; opts: ExportOptions; label: string } = $props();

	const app = getAppSession();
	const camera = new PreviewCamera();
	/** Of the PNG or PDF file. */
	let url = $state('');

	const scaled = $derived(scaledLabel(svg, opts));
	const pixels = $derived(pixelsLabel(svg, opts));
	const pdfPage = $derived(pdfPageLabel(svg, opts));
	const paper = $derived(
		opts.format === 'print' ? paperLabel(opts.printPage, opts.printLandscape) : null
	);

	const follow = () => camera.follow(opts.format);

	$effect(() => {
		if (opts.format !== 'png') return;
		let current = true;
		rasterizeSvg(svg, opts).then(
			(canvas) => current && (url = canvas.toDataURL('image/png')),
			() => current && (url = '')
		);
		return () => {
			current = false;
		};
	});

	$effect(() => {
		if (opts.format !== 'pdf') return;
		url = URL.createObjectURL(svgToPdf(svg, opts, exportBackground(opts)));
		return () => URL.revokeObjectURL(url);
	});

	function attachDrawing(node: HTMLElement) {
		const drawing = parseSvgElement(svg);
		if (!drawing) return;
		drawing.removeAttribute('width');
		drawing.removeAttribute('height');
		node.replaceChildren(drawing);
		queueMicrotask(follow);
	}
</script>

<div class="preview">
	<div
		class={['viewer', { paper: opts.format === 'pdf' || opts.format === 'print' }]}
		role="region"
		aria-label={label}
		{@attach camera.attach}
		onwheel={camera.onwheel}
		onpointerdown={camera.onpointerdown}
		onpointermove={camera.onpointermove}
		onpointerup={camera.onpointerup}
		onpointercancel={camera.onpointerup}
	>
		<div class="stage" style:transform="translate({camera.x}px, {camera.y}px) scale({camera.zoom})">
			{#key opts.format}
				{#if opts.format === 'png'}
					<img
						class={['art', { crisp: !opts.antiAlias }]}
						src={url}
						alt=""
						draggable="false"
						onload={follow}
					/>
				{:else if opts.format === 'pdf'}
					<iframe class="art" title="PDF" src={url} {@attach () => queueMicrotask(follow)}></iframe>
				{:else}
					<div class="art" {@attach attachDrawing}></div>
				{/if}
			{/key}
		</div>
	</div>
	<div class="bar">
		<button type="button" onclick={() => camera.fit(opts.format)}>{app.t.exportFitView}</button>
		<span>{app.t.exportSize}: {drawingLabel(svg)}</span>
		{#if pixels}
			<span>{pixels}</span>
		{/if}
		{#if scaled}
			<span>{app.t.exportScale}: {scaled}</span>
		{/if}
		{#if pdfPage}
			<span>{app.t.exportPdfPage}: {pdfPage}</span>
		{/if}
		{#if paper}
			<span>{app.t.exportPrintPage}: {paper}</span>
		{/if}
	</div>
</div>

<style>
	.preview {
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
		gap: 8px;
	}
	.viewer {
		--base: #d8d2cb;
		--tile: #eeeae4;
		flex: 1;
		min-height: 0;
		overflow: hidden;
		border: 1px solid var(--border);
		border-radius: 8px;
		cursor: grab;
		/* Checkerboard, for what is transparent. */
		background: conic-gradient(var(--tile) 25%, var(--base) 0 50%, var(--tile) 0 75%, var(--base) 0)
			0 0 / 16px 16px;
	}
	.viewer.paper {
		background: #e8e4de;
	}
	.viewer:active {
		cursor: grabbing;
	}
	.stage {
		transform-origin: 0 0;
		width: max-content;
		height: max-content;
	}
	.art {
		display: block;
		max-width: none;
		user-select: none;
	}
	.crisp {
		image-rendering: pixelated;
	}
	.art :global(svg) {
		display: block;
		width: 480px;
		height: auto;
		overflow: visible;
	}
	iframe {
		width: 480px;
		height: 640px;
		border: 0;
		background: #fff;
	}
	.bar {
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 12px;
		color: var(--fg-muted);
		flex-wrap: wrap;
	}
</style>
