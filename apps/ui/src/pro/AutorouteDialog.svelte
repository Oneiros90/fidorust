<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { Engine } from '../app/engine.svelte';
	import CheckField from '../dialogs/CheckField.svelte';
	import Modal from '../dialogs/Modal.svelte';
	import NumberField from '../dialogs/NumberField.svelte';
	import { clampInt } from '../lib/num';
	import { applyRoutes, obstacle, previewRoutes, warnings } from './autoroute';

	let { engine }: { engine: Engine } = $props();

	const app = getAppSession();
	let preview = $state.raw(untrack(() => previewRoutes(engine)));
	const last = app.pro.routeOptions;
	const options = $state({
		...last,
		width: last.width ?? clampInt(untrack(() => preview.widthDefault) ?? 4, 1, 100),
		clearance: last.clearance ?? clampInt(untrack(() => preview.clearanceDefault) ?? 2, 0, 40)
	});
	const problem = $derived(obstacle(preview, app.t));
	const summary = $derived(
		app.t.autorouteSummary
			.replace('{components}', String(preview.components ?? 0))
			.replace('{pads}', String(preview.pads ?? 0))
			.replace('{nets}', String(preview.nets ?? 0))
	);

	const checked = () => ({
		...options,
		width: clampInt(options.width, 1, 100),
		clearance: clampInt(options.clearance, 0, 40)
	});

	// The next time the dialog starts from here, also when it is cancelled.
	$effect(() => {
		app.pro.routeOptions = checked();
	});

	function run() {
		const { dialogs, t } = app;
		const result = applyRoutes(engine, preview.sheet, checked());
		const { routed = 0, vias = 0, failed = 0 } = result;
		if (!result.can) {
			dialogs.showError(obstacle(result, t));
		} else if (failed > 0) {
			const partial = t.autoroutePartial
				.replace('{routed}', String(routed))
				.replace('{vias}', String(vias))
				.replace('{failed}', String(failed));
			dialogs.showError(partial);
		} else {
			dialogs.close();
		}
	}
</script>

<Modal title={app.t.autorouteTitle} maxWidth="420px" onSubmit={preview.can ? run : undefined}>
	<div class="fields">
		<label>
			{app.t.autorouteSource}
			<select
				value={preview.sheet}
				onchange={(e) => (preview = previewRoutes(engine, Number(e.currentTarget.value)))}
			>
				{#each app.status.sheets as name, i (i)}
					<option value={i}>{name}</option>
				{/each}
			</select>
		</label>
		<p>{summary}</p>
		<p class="hint">{app.t.autorouteNetsHint}</p>
		{#if problem}
			<p class="warning">{problem}</p>
		{/if}
		{#each warnings(preview, app.t) as warning (warning)}
			<p class="warning">{warning}</p>
		{/each}
		<NumberField
			label={app.t.autorouteWidth}
			min={1}
			max={100}
			mm
			inline
			bind:value={options.width}
		/>
		<NumberField
			label={app.t.autorouteClearance}
			min={0}
			max={40}
			mm
			inline
			bind:value={options.clearance}
		/>
		<CheckField
			label={app.t.autorouteVias}
			hint={app.t.autorouteViasHint}
			bind:checked={options.vias}
		/>
		<CheckField
			label={app.t.autorouteDiagonal}
			hint={app.t.autorouteDiagonalHint}
			bind:checked={options.diagonal}
		/>
		<CheckField
			label={app.t.autorouteReplace}
			hint={app.t.autorouteReplaceHint}
			bind:checked={options.replace}
		/>
	</div>
	{#snippet actions()}
		<button type="button" class="primary" disabled={!preview.can} onclick={run}>
			{app.t.autorouteRun}
		</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>

<style>
	.fields {
		display: flex;
		flex-direction: column;
		gap: 10px;
		margin-bottom: 16px;
		font-size: 13px;
	}
	label {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	select {
		flex: 1;
		min-width: 0;
	}
	p {
		margin: 0;
	}
	.hint {
		font-size: 12px;
	}
	.hint,
	.warning {
		color: var(--fg-muted);
	}
</style>
