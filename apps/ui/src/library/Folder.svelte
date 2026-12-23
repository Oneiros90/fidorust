<!-- Folder of the libraries: a group of them, a library, or a category inside one. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import RenameInput from '../controls/RenameInput.svelte';
	import type { DropTarget } from './drag.svelte';

	let {
		id,
		title,
		hint,
		group = false,
		drop,
		onRename,
		oncontextmenu,
		actions,
		children
	}: {
		/** One of `folderId`. */
		id: string;
		title: string;
		hint?: string;
		group?: boolean;
		/** Where components dropped here go. */
		drop?: DropTarget;
		/** Only while the title is being changed. */
		onRename?: (title: string) => void;
		oncontextmenu?: (e: MouseEvent) => void;
		/** Buttons next to the title. */
		actions?: Snippet;
		children: Snippet;
	} = $props();

	const { library } = getAppSession();
	const isTarget = $derived.by(() => {
		const { target } = library.drag;
		return target !== null && target.stem === drop?.stem && target.section === drop.section;
	});
</script>

<details
	class={{ group, target: isTarget }}
	data-drop-stem={drop?.stem}
	data-drop-section={drop?.section}
	bind:open={() => library.openFolders.has(id), (open) => library.setOpen(id, open)}
>
	<summary title={hint} {oncontextmenu}>
		{#if onRename}
			<RenameInput name={title} {onRename} />
		{:else if group}
			<h2>{title}</h2>
		{:else}
			<span class="title">{title}</span>
		{/if}
		{#if actions}
			<span class="actions">{@render actions()}</span>
		{/if}
	</summary>
	<div class="content">{@render children()}</div>
</details>

<style>
	summary {
		display: flex;
		align-items: center;
		gap: 6px;
		min-height: 24px;
		padding: 4px 6px;
		border-radius: 4px;
		line-height: 1.35;
		cursor: pointer;
		list-style: none;
	}
	summary:hover {
		background: var(--bg-menu);
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary::before {
		content: '';
		border-style: solid;
		border-width: 4px 0 4px 6px;
		border-color: transparent transparent transparent var(--fg-muted);
		flex-shrink: 0;
		transition: transform 0.12s ease;
	}
	[open] > summary::before {
		transform: rotate(90deg);
	}
	.title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.actions {
		display: flex;
		align-items: center;
		flex-shrink: 0;
		margin-block: -4px;
		opacity: 0.55;
	}
	summary:hover > .actions,
	.actions:focus-within {
		opacity: 1;
	}
	.content {
		display: flex;
		flex-direction: column;
		gap: 1px;
		margin-inline-start: 7px;
		padding-inline-start: 14px;
		border-inline-start: 1px solid var(--border);
	}
	.target {
		border-radius: 4px;
		outline: 1px dashed var(--accent);
		background: color-mix(in srgb, var(--accent) 12%, transparent);
	}

	.group + :global(.group) {
		margin-top: 16px;
	}
	.group > summary {
		margin: 0 6px;
		padding: 0 0 6px;
		border-bottom: 1px solid var(--border);
		border-radius: 0;
	}
	.group > summary:hover {
		background: none;
	}
	.group > summary:hover::before {
		border-left-color: var(--fg);
	}
	.group[open] > summary {
		margin-bottom: 8px;
	}
	.group > summary > .actions {
		margin: 0;
		opacity: 1;
	}
	.group > .content {
		margin: 0;
		padding: 0;
		border: none;
	}
	h2 {
		flex: 1;
		min-width: 0;
		margin: 0;
		font-size: 13px;
		font-weight: 700;
		line-height: 1.3;
	}
</style>
