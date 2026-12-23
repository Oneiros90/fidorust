<script lang="ts">
	import { onMount } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import { GRID_MAX, SNAP_MAX } from '../app/sheets.svelte';
	import { APP_VERSION, findUpdate, openPage, type Release } from '../desktop/updates';
	import StatusSettingPill from './StatusSettingPill.svelte';

	const app = getAppSession();
	const { sheets } = app;
	const status = $derived(app.status);
	let update = $state.raw<Release | null>(null);

	onMount(async () => {
		update = await findUpdate();
	});
</script>

<footer>
	<span class="title">{status.title || app.t.statusReady}</span>
	<span>{app.t.layer} {status.layer}</span>
	<span>{status.x}, {status.y} LU</span>
	<span>{Math.round(status.zoom * 100)}%</span>
	<span>{status.n} obj</span>
	{#if status.selected}
		<span>sel {status.selected}</span>
	{:else if status.hover_op}
		<span>{status.hover_op}</span>
	{/if}
	{#if status.pending_component}
		<span>{app.t.component}: {status.pending_component}</span>
	{/if}
	<div class="pills">
		<StatusSettingPill
			label={app.t.statusSnap}
			x={status.snap}
			y={status.snap_y}
			max={SNAP_MAX}
			enabled={status.snap_enable}
			enabledLabel={app.t.enableSnap}
			onChange={(x, y) => sheets.setSnap(x, y)}
			onEnable={(on) => sheets.setSnapEnable(on)}
		/>
		<StatusSettingPill
			label={app.t.statusGrid}
			x={status.grid}
			y={status.grid_y}
			max={GRID_MAX}
			enabled={status.show_grid}
			enabledLabel={app.t.showGrid}
			onChange={(x, y) => sheets.setGrid(x, y)}
			onEnable={(on) => sheets.setShowGrid(on)}
		/>
	</div>
	<div class="version">
		v{APP_VERSION}
		{#if update}
			{@const { tag, url } = update}
			<button type="button" onclick={() => openPage(url)}>
				{app.t.updateTo.replace('{version}', tag)}
			</button>
		{/if}
	</div>
</footer>

<style>
	footer {
		position: relative;
		z-index: var(--z-flyout);
		display: flex;
		align-items: center;
		gap: 16px;
		flex-shrink: 0;
		padding: 4px 12px;
		font-size: 12px;
		font-family: var(--mono);
		background: var(--bg-menu);
		border-top: 1px solid var(--border);
		color: var(--fg-muted);
		white-space: nowrap;
	}
	footer > * {
		flex-shrink: 0;
	}
	footer > .title {
		flex-shrink: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.pills {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	/* On top of the rest when the window is narrow. */
	.version {
		position: sticky;
		right: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		margin-left: auto;
		background: var(--bg-menu);
	}
	button {
		font: inherit;
		line-height: 1.4;
		padding: 1px 8px;
		border: none;
		border-radius: 999px;
		background: var(--accent);
		color: var(--accent-fg);
	}
	button:hover {
		filter: brightness(1.08);
	}
</style>
