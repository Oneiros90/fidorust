<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import CanvasHost from './CanvasHost.svelte';
	import SheetTabBar from './SheetTabBar.svelte';

	let { pane }: { pane: number } = $props();

	const app = getAppSession();
	const focused = $derived((app.status.active_pane ?? 0) === pane);
</script>

<!-- Capture: the pane has the focus before the canvas or a tab handles the click. -->
<div
	class={['pane', { split: app.status.split, focused }]}
	onpointerdowncapture={() => app.focusPane(pane)}
>
	<CanvasHost {pane} />
	{#if !app.status.editing_component}
		<SheetTabBar {pane} />
	{/if}
</div>

<style>
	.pane {
		flex: 1 1 0;
		min-width: 0;
		min-height: 0;
		display: flex;
		flex-direction: column;
	}
	.pane.split {
		border: 2px solid transparent;
	}
	.pane.split.focused {
		border-color: var(--accent);
	}
</style>
