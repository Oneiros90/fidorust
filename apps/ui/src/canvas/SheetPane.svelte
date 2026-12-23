<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import SheetCanvas from './SheetCanvas.svelte';
	import SheetTabBar from './SheetTabBar.svelte';

	/** `share` is that of the width of the window. */
	let { pane, share = 1 }: { pane: number; share?: number } = $props();

	const app = getAppSession();
	const { split, active_pane, editing_component } = $derived(app.status);
</script>

<!-- Capture: the pane has the focus before the canvas or a tab handles the click. -->
<div
	class={{ split, focused: active_pane === pane }}
	style:flex-grow={share}
	onpointerdowncapture={() => app.sheets.focusPane(pane)}
>
	<SheetCanvas {pane} />
	{#if !editing_component}
		<SheetTabBar {pane} />
	{/if}
</div>

<style>
	div {
		flex: 1 1 0;
		min-width: 0;
		min-height: 0;
		display: flex;
		flex-direction: column;
	}
	.split {
		border: 2px solid transparent;
	}
	.split.focused {
		border-color: var(--accent);
	}
</style>
