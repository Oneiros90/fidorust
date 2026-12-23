<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import RenameInput from '../controls/RenameInput.svelte';
	import { Reorder } from '../controls/reorder.svelte';
	import LayerColorPicker from './LayerColorPicker.svelte';
	import VisibilityToggle from './VisibilityToggle.svelte';

	const app = getAppSession();
	const { layers, ui } = app;
	const reorder = new Reorder('layer', (from, to) => layers.move(from, to));
	const renamed = $derived(ui.renaming?.kind === 'layer' ? ui.renaming.index : null);

	function openContextMenu(e: MouseEvent, index: number) {
		if (reorder.dragging) return;
		layers.select(index);
		ui.openContextMenu(e, { kind: 'layer', index });
	}
</script>

<ul>
	{#each layers.list as { color, show }, i (i)}
		{@const name = layers.nameOf(i)}
		<li
			class={{
				current: app.status.layer === i,
				target: reorder.isTarget(i),
				dragged: reorder.isDragged(i)
			}}
			data-layer={i}
			oncontextmenu={(e) => openContextMenu(e, i)}
		>
			<button
				type="button"
				class="flat-btn handle"
				title={app.t.reorderLayer}
				aria-label={app.t.reorderLayer}
				onpointerdown={(e) => reorder.start(e, i)}
				onpointermove={reorder.onpointermove}
				onpointerup={reorder.onpointerup}
				onpointercancel={reorder.onpointercancel}
			>
				<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
					{#each [4, 8, 12] as cy (cy)}
						<circle cx="6" {cy} r="1.2" />
						<circle cx="10" {cy} r="1.2" />
					{/each}
				</svg>
			</button>
			<LayerColorPicker
				{color}
				label={app.t.layer}
				onChange={(next) => layers.setColor(i, next)}
				onOpen={() => layers.select(i)}
			/>
			{#if renamed === i}
				<span class="name">
					<RenameInput {name} onRename={(newName) => layers.rename(i, newName)} />
				</span>
			{:else}
				<button
					type="button"
					class="name"
					onclick={() => layers.select(i)}
					ondblclick={() => ui.rename({ kind: 'layer', index: i })}
				>
					{name}
				</button>
			{/if}
			<VisibilityToggle {show} onChange={(next) => layers.setShow(i, next)} />
			<button
				type="button"
				class="flat-btn danger"
				title={app.t.deleteLayer}
				aria-label={app.t.deleteLayer}
				disabled={layers.list.length === 1}
				onclick={() => layers.askToDelete(i)}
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
					<path d="M4 7h16M9 7V5h6v2m-7 0l.7 12h6.6l.7-12" />
				</svg>
			</button>
		</li>
	{/each}
</ul>
<button type="button" class="add" onclick={layers.add}>{app.t.addLayer}</button>

<style>
	ul {
		list-style: none;
		margin: 0;
		padding: 6px;
		overflow: auto;
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	li {
		display: flex;
		align-items: center;
		gap: 2px;
		padding: 3px 4px;
		border-radius: 6px;
	}
	.current {
		background: color-mix(in srgb, var(--accent) 18%, transparent);
	}
	.target {
		outline: 1px dashed var(--accent);
	}
	.dragged {
		opacity: 0.55;
	}
	.handle {
		cursor: grab;
	}
	.handle:active {
		cursor: grabbing;
	}
	/* The colour picker comes out of the list. */
	ul:has(:global(.is-open)) {
		overflow: visible;
		position: relative;
		z-index: var(--z-flyout);
	}
	li:has(:global(.is-open)) {
		position: relative;
		z-index: 2;
	}
	.name {
		flex: 1;
		min-width: 0;
		font-size: 12px;
	}
	button.name {
		padding: 2px 4px;
		border-color: transparent;
		border-radius: 4px;
		background: transparent;
		text-align: left;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.current .name {
		font-weight: 650;
	}
	.add {
		margin: 0 8px 10px;
		flex-shrink: 0;
	}
</style>
