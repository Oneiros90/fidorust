<!-- Shown while the sheet is that of a component of a library. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';

	const app = getAppSession();
	const { library } = app;
	const name = $derived(app.status.editing_component_name ?? app.status.editing_component);
</script>

<div>
	<button type="button" class="primary" onclick={library.saveComponentEdit}>
		{app.t.saveComponent}
	</button>
	<button type="button" onclick={library.cancelComponentEdit}>{app.t.cancelComponentEdit}</button>
	<span>{app.t.editingComponent}: {name}</span>
</div>

<style>
	div {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 10px;
		background: color-mix(in srgb, var(--accent) 16%, var(--bg-menu));
		border-bottom: 1px solid var(--border);
		font-size: 13px;
	}
	span {
		margin-left: 4px;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
