<script lang="ts">
	import type { Snippet } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import { besidePreviousButton } from './placement';

	let { id, label, children }: { id: string; label: string; children: Snippet } = $props();

	const { ui } = getAppSession();
	const open = $derived(ui.menu === id);
</script>

<button
	type="button"
	aria-haspopup="menu"
	aria-expanded={open}
	onclick={() => (ui.menu = open ? null : id)}
>
	{label}
</button>
{#if open}
	<div class="menu-panel" role="menu" {@attach besidePreviousButton('below')}>
		{@render children()}
	</div>
{/if}

<style>
	button {
		border: none;
		background: transparent;
		padding: 6px 10px;
	}
	.menu-panel {
		z-index: var(--z-dropdown);
	}
</style>
