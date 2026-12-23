<!-- Colours and layers of the exported drawing: those of the project do not change. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import LayerColorPicker from '../layers/LayerColorPicker.svelte';
	import VisibilityToggle from '../layers/VisibilityToggle.svelte';
	import type { Rgba } from '../lib/color';
	import type { ExportOptions } from './options';

	/** `opts` is state of the dialog. */
	let { opts }: { opts: ExportOptions } = $props();

	const app = getAppSession();
</script>

{#snippet row(
	name: string,
	label: string,
	color: Rgba,
	setColor: (color: Rgba) => void,
	show: boolean,
	setShow: (show: boolean) => void
)}
	<li>
		<LayerColorPicker {color} {label} onChange={setColor} />
		<span>{name}</span>
		<VisibilityToggle {show} onChange={setShow} />
	</li>
{/snippet}

<section>
	<h3>{app.t.exportLayers}</h3>
	<ul>
		{@render row(
			app.t.exportBackground,
			app.t.exportBackground,
			opts.bgColor,
			(color) => (opts.bgColor = color),
			opts.bgEnabled,
			(show) => (opts.bgEnabled = show)
		)}
		{#each opts.layers as layer, i (i)}
			{@render row(
				app.layers.nameOf(i),
				app.t.exportLayerColor,
				layer.color,
				(color) => (layer.color = color),
				layer.show,
				(show) => (layer.show = show)
			)}
		{/each}
	</ul>
</section>

<style>
	section {
		--cp-z: calc(var(--z-modal) + 1);
		margin-top: 6px;
		border-top: 1px solid var(--border);
		padding-top: 8px;
	}
	section:has(:global(.is-open)) {
		position: relative;
		z-index: var(--cp-z);
	}
	h3 {
		font-size: 13px;
		font-weight: 650;
		margin: 0 0 6px;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	li {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	span {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
	}
</style>
