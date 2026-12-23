<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { Engine } from '../app/engine.svelte';
	import Modal from '../dialogs/Modal.svelte';
	import { drawingSvg, exportDrawing } from './actions';
	import ExportFormatPanel from './ExportFormatPanel.svelte';
	import ExportLayerPanel from './ExportLayerPanel.svelte';
	import ExportPreview from './ExportPreview.svelte';
	import { defaultExportOptions, type ExportFormat } from './options';

	let { engine, format }: { engine: Engine; format: ExportFormat } = $props();

	const app = getAppSession();
	const opts = $state(untrack(() => defaultExportOptions(format, engine.layers)));
	const svg = $derived(drawingSvg(engine, opts));
	const printing = $derived(opts.format === 'print');
	const title = $derived(printing ? app.t.printPreview : app.t.exportPreview);

	async function confirm() {
		try {
			await exportDrawing(app.files.name.replace(/\.fcd$/i, '') || 'drawing', svg, opts);
			app.dialogs.close();
		} catch (error) {
			app.dialogs.showError(error);
		}
	}
</script>

<Modal {title} closable maxWidth="1120px" maxHeight="none" overflow="visible">
	<div class="body">
		<ExportPreview {svg} {opts} label={title} />
		<div class="side">
			<ExportFormatPanel {svg} {opts} />
			<ExportLayerPanel {opts} />
		</div>
	</div>
	{#snippet actions()}
		<button type="button" class="primary" onclick={confirm}>
			{printing ? app.t.print : app.t.exportAction}
		</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>

<style>
	.body {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 280px;
		gap: 16px;
		height: min(76vh, 716px);
		min-height: 376px;
		margin-bottom: 12px;
	}
	.side {
		display: flex;
		flex-direction: column;
		gap: 8px;
		overflow: auto;
		min-height: 0;
		padding-right: 4px;
	}
	.side:has(:global(.is-open)) {
		overflow: visible;
		position: relative;
		z-index: calc(var(--z-modal) + 1);
	}
</style>
