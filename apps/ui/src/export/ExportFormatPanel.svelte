<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { isFlippedH, isFlippedV, rotateClockwise, toggleFlipH, toggleFlipV } from './layout';
	import { FILE_FORMATS, type ExportOptions } from './options';
	import { PPI_CHOICES, PPI_MAX, PPI_MIN } from './raster';
	import { drawingLabel, paperLabel, pdfPageLabel, scaledLabel } from './sizes';

	/** `opts` is state of the dialog. */
	let { svg, opts }: { svg: string; opts: ExportOptions } = $props();

	const app = getAppSession();
	const drawing = $derived(drawingLabel(svg));
</script>

{#snippet orientationButton(label: string, on: boolean, onclick: () => void, paths: string[])}
	<button type="button" class={{ on }} title={label} aria-label={label} aria-pressed={on} {onclick}>
		<svg
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="1.75"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			{#each paths as d (d)}
				<path {d} />
			{/each}
		</svg>
	</button>
{/snippet}

{#snippet pages()}
	<option value="drawing">{app.t.exportPageDrawing} ({drawing})</option>
	<option value="a4">{app.t.exportPageA4} ({paperLabel('a4')})</option>
	<option value="letter">{app.t.exportPageLetter} ({paperLabel('letter')})</option>
{/snippet}

{#if opts.format !== 'print'}
	<label>
		{app.t.exportFormat}
		<select bind:value={opts.format}>
			{#each FILE_FORMATS as format (format)}
				<option value={format}>{format.toUpperCase()}</option>
			{/each}
		</select>
	</label>
{/if}
<label>
	{app.t.exportMargin}
	<input type="number" min="0" max="50" step="0.5" bind:value={opts.marginMm} />
</label>
<label class="check">
	<input type="checkbox" bind:checked={opts.bw} />
	{app.t.exportBw}
</label>
<div class="orientation">
	{@render orientationButton(app.t.exportFlipH, isFlippedH(opts), () => toggleFlipH(opts), [
		'M12 3.2v17.6',
		'M9.2 7.2 4.2 12l5 4.8M4.2 12H10',
		'M14.8 7.2 19.8 12l-5 4.8M19.8 12H14'
	])}
	{@render orientationButton(app.t.exportFlipV, isFlippedV(opts), () => toggleFlipV(opts), [
		'M3.2 12h17.6',
		'M7.2 9.2 12 4.2l4.8 5M12 4.2V10',
		'M7.2 14.8 12 19.8l4.8-5M12 19.8V14'
	])}
	{@render orientationButton(app.t.exportRotate, opts.rotate !== 0, () => rotateClockwise(opts), [
		'M18.2 7.1A8 8 0 1 0 19.6 14.5',
		'M19.6 3.4V8.2H14.8'
	])}
</div>
{#if opts.format === 'png'}
	<label>
		{app.t.exportPpi}
		<input
			type="number"
			min={PPI_MIN}
			max={PPI_MAX}
			step="1"
			list="ppi-choices"
			bind:value={opts.ppi}
		/>
		<datalist id="ppi-choices">
			{#each PPI_CHOICES as ppi (ppi)}
				<option value={ppi}></option>
			{/each}
		</datalist>
	</label>
	<label class="check">
		<input type="checkbox" bind:checked={opts.antiAlias} />
		{app.t.exportAntiAlias}
	</label>
{:else if opts.format === 'svg' || opts.format === 'emf'}
	<label>
		{app.t.exportScale}
		<input type="number" min="0.1" max="20" step="0.1" bind:value={opts.scale} />
		<small>{scaledLabel(svg, opts) ?? drawing}</small>
	</label>
{:else if opts.format === 'pdf'}
	<label>
		{app.t.exportPdfPage}
		<select bind:value={opts.pdfPage}>{@render pages()}</select>
	</label>
	<label>
		{app.t.exportPdfScale}
		<input type="number" min="0.1" max="10" step="0.1" bind:value={opts.pdfScale} />
		<small>{pdfPageLabel(svg, opts)}</small>
	</label>
	<label class="check">
		<input type="checkbox" bind:checked={opts.pdfLandscape} />
		{app.t.exportLandscape}
	</label>
{:else}
	<label>
		{app.t.exportPrintPage}
		<select bind:value={opts.printPage}>{@render pages()}</select>
	</label>
	<label>
		{app.t.exportPrintScale}
		<select bind:value={opts.printScale}>
			<option value="fit">{app.t.exportPrintFit}</option>
			<option value="1:1">{app.t.exportPrintActual} ({drawing})</option>
		</select>
	</label>
	<label>
		{app.t.exportPrintMargin}
		<input type="number" min="0" max="40" step="1" bind:value={opts.printMarginMm} />
	</label>
	<label class="check">
		<input type="checkbox" bind:checked={opts.printLandscape} />
		{app.t.exportLandscape}
	</label>
{/if}

<style>
	label {
		display: flex;
		flex-direction: column;
		gap: 3px;
		font-size: 13px;
	}
	.check {
		flex-direction: row;
		align-items: center;
		gap: 6px;
	}
	small {
		font-size: 11px;
		color: var(--fg-muted);
	}
	input[type='number'],
	select {
		width: 100%;
	}
	.orientation {
		display: flex;
		gap: 6px;
	}
	button {
		width: 36px;
		height: 36px;
		padding: 0;
		flex-shrink: 0;
		display: grid;
		place-items: center;
	}
	button.on {
		color: var(--accent);
		border-color: var(--accent);
		background: color-mix(in srgb, var(--accent) 16%, transparent);
	}
	svg {
		width: 30px;
		height: 30px;
	}
</style>
