<script lang="ts">
	import { getAppSession } from '../app/appContext';

	let {
		label,
		shortcut,
		disabled = false,
		checked,
		title,
		onclick
	}: {
		label: string;
		shortcut?: string;
		disabled?: boolean;
		/** Only for an option, which has a mark when it is the current one. */
		checked?: boolean;
		title?: string;
		onclick?: () => void;
	} = $props();

	const app = getAppSession();

	function run() {
		onclick?.();
		app.ui.closeMenus();
	}
</script>

<button
	type="button"
	class="menu-item"
	{disabled}
	{title}
	onclick={run}
	role={checked === undefined ? 'menuitem' : 'menuitemradio'}
	aria-checked={checked}
>
	<span class="label">{label}</span>
	{#if shortcut}
		<kbd>{shortcut}</kbd>
	{/if}
	{#if checked !== undefined}
		<span class="mark" aria-hidden="true">{checked ? '✓' : ''}</span>
	{/if}
</button>

<style>
	button:hover:not(:disabled) {
		background: var(--bg-panel);
	}
	kbd {
		color: var(--fg-muted);
		font-size: 11px;
		font-family: var(--mono);
	}
	.mark {
		width: 14px;
		flex-shrink: 0;
		text-align: right;
		color: var(--accent);
		font-size: 12px;
		line-height: 1;
	}
</style>
