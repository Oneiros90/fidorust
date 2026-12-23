<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import RenameInput from '../controls/RenameInput.svelte';
	import { Reorder } from '../controls/reorder.svelte';

	let { pane }: { pane: number } = $props();

	const app = getAppSession();
	const reorder = new Reorder(
		'sheet',
		(from, to) => app.sheets.move(from, to),
		(index) => app.sheets.show(pane, index)
	);
	const renamed = $derived.by(() => {
		const { renaming } = app.ui;
		return renaming?.kind === 'sheet' && renaming.pane === pane ? renaming.index : null;
	});

	function openContextMenu(e: MouseEvent, index: number) {
		if (!reorder.dragging) app.ui.openContextMenu(e, { kind: 'sheet', pane, index });
	}
</script>

<nav aria-label={app.t.sheets}>
	{#each app.status.sheets as name, i (`${name}:${i}`)}
		<button
			type="button"
			class={[
				'tab',
				{
					current: app.status.pane_sheets[pane] === i,
					target: reorder.isTarget(i),
					dragged: reorder.isDragged(i)
				}
			]}
			data-sheet={i}
			onpointerdown={(e) => reorder.start(e, i)}
			onpointermove={reorder.onpointermove}
			onpointerup={reorder.onpointerup}
			onpointercancel={reorder.onpointercancel}
			ondblclick={() => app.ui.rename({ kind: 'sheet', pane, index: i })}
			oncontextmenu={(e) => openContextMenu(e, i)}
		>
			{#if renamed === i}
				<RenameInput {name} onRename={(newName) => app.sheets.rename(i, newName)} />
			{:else}
				<span>{name}</span>
			{/if}
		</button>
	{/each}
	<button
		type="button"
		class="add"
		title={app.t.addSheet}
		aria-label={app.t.addSheet}
		onclick={() => app.sheets.add(pane)}
	>
		+
	</button>
</nav>

<style>
	nav {
		display: flex;
		align-items: stretch;
		min-width: 0;
		overflow-x: auto;
		overflow-y: hidden;
		border-top: 1px solid var(--border);
		background: var(--bg);
		flex: 0 0 auto;
		height: 26px;
	}
	button {
		flex: 0 0 auto;
		border: 0;
		border-radius: 0;
		background: transparent;
		color: var(--fg-muted);
		line-height: 1;
	}
	.tab {
		display: flex;
		align-items: center;
		max-width: 160px;
		padding: 0 10px;
		font-size: 12px;
		user-select: none;
		border-bottom: 2px solid transparent;
	}
	.tab:hover {
		color: var(--fg);
	}
	.current {
		color: var(--fg);
		border-bottom-color: var(--accent);
		font-weight: 600;
	}
	.target {
		box-shadow: inset 2px 0 0 var(--accent);
	}
	.dragged {
		opacity: 0.45;
	}
	span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.tab :global(input) {
		width: 110px;
	}
	.add {
		font-size: 16px;
		padding: 0 8px;
	}
	.add:hover {
		color: var(--accent);
	}
</style>
