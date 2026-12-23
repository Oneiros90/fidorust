<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSubmenu from '../menus/MenuSubmenu.svelte';

	let { index }: { index: number } = $props();

	const app = getAppSession();
	const show = $derived(app.layers.list[index]?.show);
	const last = $derived(app.layers.list.length - 1);
</script>

<MenuItem label={app.t.renameLayer} onclick={() => app.ui.rename({ kind: 'layer', index })} />
<MenuItem
	label={app.t.moveLayerUp}
	disabled={index === 0}
	onclick={() => app.layers.move(index, index - 1)}
/>
<MenuItem
	label={app.t.moveLayerDown}
	disabled={index === last}
	onclick={() => app.layers.move(index, index + 1)}
/>
<MenuItem
	label={show ? app.t.hideLayer : app.t.showLayer}
	onclick={() => app.layers.setShow(index, !show)}
/>
<MenuSubmenu label={app.t.deleteLayer} side="left" disabled={last === 0}>
	<MenuItem label={app.t.deleteLayerObjects} onclick={() => app.layers.delete(index)} />
	{#each app.layers.others(index) as other (other.index)}
		<MenuItem
			label="{app.t.moveLayerObjects} {other.name}"
			onclick={() => app.layers.delete(index, other.index)}
		/>
	{/each}
</MenuSubmenu>
