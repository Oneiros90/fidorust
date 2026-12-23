<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import Modal from './Modal.svelte';

	let { index }: { index: number } = $props();

	const app = getAppSession();
	const others = $derived(app.layers.others(index));
	let moveTo = $derived(others[0].index);

	function remove(destination?: number) {
		app.layers.delete(index, destination);
		app.dialogs.close();
	}
</script>

<Modal title={app.t.deleteLayerTitle} maxWidth="420px">
	<p class="dialog-text">{app.t.deleteLayerBody}</p>
	<label>
		{app.t.moveLayerObjects}
		<select bind:value={moveTo}>
			{#each others as layer (layer.index)}
				<option value={layer.index}>{layer.name}</option>
			{/each}
		</select>
	</label>
	{#snippet actions()}
		<button type="button" class="danger" onclick={() => remove()}>{app.t.deleteLayerObjects}</button
		>
		<button type="button" class="primary" onclick={() => remove(moveTo)}>{app.t.moveLayer}</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>

<style>
	label {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0 0 16px;
		font-size: 13px;
	}
	select {
		flex: 1;
		min-width: 0;
	}
</style>
