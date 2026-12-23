<script lang="ts">
	import { innerHeight, innerWidth } from 'svelte/reactivity/window';
	import type { ContextMenuState } from '../app/uiState.svelte';
	import SheetContextMenu from '../canvas/SheetContextMenu.svelte';
	import ToolContextMenu from '../chrome/ToolContextMenu.svelte';
	import LayerContextMenu from '../layers/LayerContextMenu.svelte';
	import ComponentContextMenu from '../library/ComponentContextMenu.svelte';
	import LibraryContextMenu from '../library/LibraryContextMenu.svelte';
	import SectionContextMenu from '../library/SectionContextMenu.svelte';
	import EditMenu from './EditMenu.svelte';
	import { keepInside } from './placement';
	import Scrim from './Scrim.svelte';

	let { menu }: { menu: ContextMenuState } = $props();

	let width = $state(0);
	let height = $state(0);
	const position = $derived.by(() => {
		const view = { width: innerWidth.current ?? 0, height: innerHeight.current ?? 0 };
		return keepInside({ left: menu.x, top: menu.y }, { width, height }, view);
	});
</script>

<Scrim z="var(--z-context)" />
<div
	class="menu-panel"
	role="menu"
	bind:offsetWidth={width}
	bind:offsetHeight={height}
	style:left="{position.left}px"
	style:top="{position.top}px"
>
	{#if menu.kind === 'edit'}
		<EditMenu />
	{:else if menu.kind === 'layer'}
		<LayerContextMenu index={menu.index} />
	{:else if menu.kind === 'sheet'}
		<SheetContextMenu pane={menu.pane} index={menu.index} />
	{:else if menu.kind === 'tool'}
		<ToolContextMenu tool={menu.tool} />
	{:else if menu.kind === 'library'}
		<LibraryContextMenu stem={menu.stem} />
	{:else if menu.kind === 'section'}
		<SectionContextMenu name={menu.name} />
	{:else}
		<ComponentContextMenu item={{ stem: menu.stem, key: menu.key }} />
	{/if}
</div>

<style>
	.menu-panel {
		z-index: calc(var(--z-context) + 1);
	}
</style>
