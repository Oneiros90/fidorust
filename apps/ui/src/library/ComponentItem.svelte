<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { LibraryComponent } from '../app/engineTypes';
	import RenameInput from '../controls/RenameInput.svelte';
	import { attachSvg } from '../lib/svgElement';
	import { fullName, sameComponent } from './catalog';

	let {
		stem,
		key,
		name,
		origin,
		writable
	}: LibraryComponent & {
		stem: string;
		/** Where it comes from, among components of many libraries. */
		origin?: string;
		writable: boolean;
	} = $props();

	const { library, ui } = getAppSession();
	const item = $derived({ stem, key });
	const selected = $derived(library.isSelected(item));
	const renamed = $derived.by(() => {
		const { renaming } = ui;
		return renaming?.kind === 'component' && sameComponent(renaming, item) ? renaming.field : null;
	});

	/** The preview is drawn when it is about to be seen. */
	function preview(node: HTMLElement) {
		const drawn = library.previews.get(fullName(item));
		if (drawn !== undefined) {
			attachSvg(drawn)(node);
			return;
		}
		const observer = new IntersectionObserver(
			(entries) => {
				if (!entries.some((entry) => entry.isIntersecting)) return;
				observer.disconnect();
				library.previews.request(fullName(item));
			},
			{ rootMargin: '160px' }
		);
		observer.observe(node);
		return () => observer.disconnect();
	}

	function onpointerdown(e: PointerEvent) {
		if (e.button === 0) library.press(item, e);
	}

	/** Clicks of the pointer have already been handled: these are of a screen reader. */
	function onclick(e: MouseEvent) {
		if (e.detail === 0) library.pick(item);
	}

	function ondblclick(e: MouseEvent) {
		if (!writable || !(e.target instanceof Element)) return;
		if (e.target.closest('.key')) library.beginRename(item, 'key');
		else if (e.target.closest('.name')) library.beginRename(item, 'name');
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			library.pick(item);
		} else if (e.key === 'Delete' && writable) {
			e.preventDefault();
			if (library.selection.length === 0) library.askToDeleteComponent(item);
		}
	}
</script>

<div
	class={['item', { selected }]}
	role="button"
	tabindex="0"
	aria-pressed={selected}
	data-lib-stem={stem}
	data-lib-key={key}
	title={origin ? `${name} — ${origin}` : name}
	{onpointerdown}
	{onclick}
	{ondblclick}
	{onkeydown}
	oncontextmenu={writable ? (e) => library.openContextMenu(e, item) : undefined}
>
	<div class="preview" {@attach preview}></div>
	<div class="text">
		<span class="key">
			{#if renamed === 'key'}
				<RenameInput name={key} onRename={(newKey) => library.changeComponentKey(item, newKey)} />
			{:else}
				{key}
			{/if}
		</span>
		{#if renamed === 'name'}
			<RenameInput {name} onRename={(newName) => library.renameComponent(item, newName)} />
		{:else}
			<span class="name">{name}</span>
		{/if}
		{#if origin}
			<span class="origin">{origin}</span>
		{/if}
	</div>
</div>

<style>
	.item {
		display: grid;
		grid-template-columns: 40px minmax(0, 1fr);
		align-items: center;
		column-gap: 8px;
		border: 1px solid transparent;
		padding: 3px 6px;
		border-radius: 6px;
		line-height: 1.3;
		cursor: grab;
		user-select: none;
	}
	.item:hover {
		background: var(--bg-menu);
	}
	.item.selected {
		background: color-mix(in srgb, var(--accent) 22%, var(--bg-panel));
		border-color: var(--accent);
		box-shadow: inset 3px 0 0 var(--accent);
	}
	.item:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: -2px;
	}
	.item:active {
		cursor: grabbing;
	}
	.preview {
		width: 40px;
		height: 40px;
		border-radius: 4px;
		background: var(--canvas-bg);
		border: 1px solid var(--border);
		overflow: hidden;
		pointer-events: none;
	}
	.preview :global(svg) {
		display: block;
		width: 100%;
		height: 100%;
	}
	.text {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 1px;
	}
	.key {
		font-family: var(--mono);
	}
	.key,
	.origin {
		font-size: 11px;
		color: var(--fg-muted);
	}
	.name,
	.origin {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
