<script lang="ts">
	import type { Snippet } from 'svelte';
	import ProBadge from '../pro/ProBadge.svelte';
	import { besidePreviousButton, type MenuSide } from './placement';

	let {
		label,
		side = 'right',
		disabled = false,
		pro = false,
		children
	}: {
		label: string;
		side?: Exclude<MenuSide, 'below'>;
		disabled?: boolean;
		/** With the badge of FidoRust Pro. */
		pro?: boolean;
		children: Snippet;
	} = $props();
</script>

<div class={['submenu', { enabled: !disabled }]}>
	<button type="button" class="menu-item" role="menuitem" aria-haspopup="menu" {disabled}>
		<span class="label">{label}</span>
		{#if pro}
			<ProBadge />
		{/if}
		<span class="arrow" aria-hidden="true">›</span>
	</button>
	{#if !disabled}
		<div class="menu-panel" role="menu" {@attach besidePreviousButton(side)}>
			{@render children()}
		</div>
	{/if}
</div>

<style>
	.enabled:hover > button,
	.enabled:focus-within > button {
		background: var(--bg-panel);
	}
	.arrow {
		color: var(--fg-muted);
		line-height: 1;
	}
	.menu-panel {
		display: none;
		min-width: min(220px, 100vw - 16px);
		z-index: var(--z-flyout);
	}
	.submenu:hover > .menu-panel,
	.submenu:focus-within > .menu-panel {
		display: flex;
	}
</style>
