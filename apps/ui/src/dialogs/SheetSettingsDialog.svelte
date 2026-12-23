<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { GRID_MAX, SNAP_MAX } from '../app/sheets.svelte';
	import { clampInt } from '../lib/num';
	import CheckField from './CheckField.svelte';
	import NumberField from './NumberField.svelte';
	import SettingsDialog from './SettingsDialog.svelte';

	const app = getAppSession();
	const { grid, grid_y, snap, snap_y, show_grid, snap_enable } = app.status;
	const settings = $state({ grid, grid_y, snap, snap_y, show_grid, snap_enable });
	let section = $state<'grid' | 'snap'>('grid');

	function apply() {
		app.sheets.applySettings({
			...settings,
			grid: clampInt(settings.grid, 1, GRID_MAX),
			grid_y: clampInt(settings.grid_y, 1, GRID_MAX),
			snap: clampInt(settings.snap, 1, SNAP_MAX),
			snap_y: clampInt(settings.snap_y, 1, SNAP_MAX)
		});
	}
</script>

<SettingsDialog
	title={app.t.sheetSettingsTitle}
	sections={[
		{ id: 'grid', label: app.t.sectionGrid },
		{ id: 'snap', label: app.t.sectionSnap }
	]}
	bind:section
	onApply={apply}
>
	{#if section === 'grid'}
		<NumberField label={app.t.gridX} min={1} max={GRID_MAX} mm bind:value={settings.grid} />
		<NumberField label={app.t.gridY} min={1} max={GRID_MAX} mm bind:value={settings.grid_y} />
		<CheckField label={app.t.showGrid} bind:checked={settings.show_grid} />
	{:else}
		<NumberField label={app.t.snapX} min={1} max={SNAP_MAX} mm bind:value={settings.snap} />
		<NumberField label={app.t.snapY} min={1} max={SNAP_MAX} mm bind:value={settings.snap_y} />
		<CheckField label={app.t.enableSnap} bind:checked={settings.snap_enable} />
	{/if}
</SettingsDialog>
