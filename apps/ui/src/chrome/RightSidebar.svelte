<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import LayersPanel from '../layers/LayersPanel.svelte';
	import LibraryPanel from '../library/LibraryPanel.svelte';

	const app = getAppSession();
	const { ui } = app;
	const tabs = $derived([
		{ id: 'layers' as const, label: app.t.layersTab },
		{ id: 'library' as const, label: app.t.libraries }
	]);
	const panelLabel = $derived(tabs.find(({ id }) => id === ui.rightTab)?.label);
	const toggleLabel = $derived(ui.rightCollapsed ? app.t.showLibrary : app.t.hideLibrary);
</script>

<aside class={{ collapsed: ui.rightCollapsed }} aria-label={panelLabel}>
	<div class="head">
		<button
			type="button"
			class="toggle"
			title={toggleLabel}
			aria-label={toggleLabel}
			aria-expanded={!ui.rightCollapsed}
			aria-controls="right-panel"
			onclick={() => (ui.rightCollapsed = !ui.rightCollapsed)}
		>
			<svg
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d={ui.rightCollapsed ? 'M15 6 9 12 15 18' : 'M9 6 15 12 9 18'} />
			</svg>
		</button>
		<div class="tabs" role="tablist" aria-label={panelLabel}>
			{#each tabs as { id, label } (id)}
				<button
					type="button"
					role="tab"
					aria-selected={ui.rightTab === id}
					aria-controls="right-panel"
					onclick={() => (ui.rightTab = id)}
				>
					{label}
				</button>
			{/each}
		</div>
	</div>
	<div class="panel" id="right-panel" role="tabpanel">
		{#if ui.rightTab === 'layers'}
			<LayersPanel />
		{:else}
			<LibraryPanel />
		{/if}
	</div>
</aside>

<style>
	aside {
		position: relative;
		width: 300px;
		border-left: 1px solid var(--border);
		background: var(--bg-panel);
		display: flex;
		flex-direction: column;
		min-height: 0;
		font-size: 12px;
		line-height: 1.35;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px 10px 6px 8px;
		border-bottom: 1px solid var(--border);
		flex-shrink: 0;
	}
	.toggle {
		width: 26px;
		height: 26px;
		padding: 0;
		flex-shrink: 0;
		display: grid;
		place-items: center;
	}
	.toggle svg {
		width: 14px;
		height: 14px;
		display: block;
	}
	.tabs {
		display: flex;
		gap: 3px;
		min-width: 0;
		flex: 1;
		padding: 2px;
		background: color-mix(in srgb, var(--fg) 8%, transparent);
		border: 1px solid var(--border);
		border-radius: 8px;
	}
	.tabs button {
		flex: 1;
		padding: 4px 6px;
		font-size: 12px;
		font-weight: 600;
		color: var(--fg-muted);
		background: transparent;
		border-color: transparent;
	}
	.tabs button:hover {
		color: var(--fg);
		background: color-mix(in srgb, var(--bg-menu) 85%, transparent);
	}
	.tabs button[aria-selected='true'] {
		color: var(--fg);
		background: var(--bg-menu);
		border-color: var(--border);
	}
	.panel {
		display: flex;
		flex-direction: column;
		min-height: 0;
		flex: 1;
	}

	/* Only the button that opens it again is left, over the sheet. */
	.collapsed {
		width: 0;
		border: none;
		pointer-events: none;
	}
	.collapsed .head {
		position: absolute;
		top: 8px;
		right: 100%;
		margin-right: 8px;
		padding: 0;
		border: none;
		pointer-events: auto;
		z-index: calc(var(--z-menubar) + 1);
	}
	.collapsed .toggle {
		box-shadow: var(--shadow);
	}
	.collapsed .tabs,
	.collapsed .panel {
		display: none;
	}
</style>
