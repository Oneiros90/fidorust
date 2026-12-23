<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { LibraryRef } from '../app/engineTypes';
	import { searchComponents } from './catalog';
	import ComponentItem from './ComponentItem.svelte';
	import LibraryTree from './LibraryTree.svelte';

	const app = getAppSession();
	const { library } = app;
	let query = $state('');
	let tree: HTMLElement;

	$effect(() => {
		if (library.reveals === 0) return;
		const item = untrack(() => library.focused);
		query = '';
		if (item) tick().then(() => scrollTo(item));
	});

	/** Only the panel scrolls, not what is around it. */
	function scrollTo({ stem, key }: LibraryRef) {
		const [inStem, withKey] = [stem, key].map((value) => CSS.escape(value));
		const item = tree.querySelector(`[data-lib-stem="${inStem}"][data-lib-key="${withKey}"]`);
		if (!item) return;
		const middle = (el: Element) => {
			const { top, height } = el.getBoundingClientRect();
			return top + height / 2;
		};
		tree.scrollTop += middle(item) - middle(tree);
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key !== 'Escape') return;
		e.preventDefault();
		query = '';
	}
</script>

<div class="search">
	<input
		type="search"
		bind:value={query}
		placeholder={app.t.searchComponents}
		aria-label={app.t.searchComponents}
		{onkeydown}
	/>
</div>
<div class="tree" id="library-tree" bind:this={tree}>
	{#if query.trim()}
		{#each searchComponents(library.list, query, library.titleOf) as hit (`${hit.stem}.${hit.key}`)}
			<ComponentItem {...hit} />
		{:else}
			<p>{app.t.noMatchingComponents}</p>
		{/each}
	{:else}
		<LibraryTree />
	{/if}
</div>

<style>
	.search {
		flex-shrink: 0;
		padding: 8px 8px 0;
	}
	input {
		width: 100%;
		padding: 5px 8px;
	}
	.tree {
		overflow: auto;
		padding: 8px 8px 12px;
		min-height: 0;
		flex: 1;
	}
	p {
		margin: 12px 6px;
		color: var(--fg-muted);
	}
</style>
