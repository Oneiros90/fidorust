<!-- Escape closes the dialog. Enter confirms it, unless it presses one of its buttons. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import { pressesButton } from '../app/shortcuts';

	let {
		title,
		closable = false,
		onSubmit,
		maxWidth = '720px',
		maxHeight = '80vh',
		overflow = 'auto',
		children,
		actions
	}: {
		title?: string;
		/** With a button to close it next to the title. */
		closable?: boolean;
		onSubmit?: () => void;
		maxWidth?: string;
		maxHeight?: string;
		overflow?: string;
		children: Snippet;
		/** Buttons at the bottom. */
		actions?: Snippet;
	} = $props();

	const app = getAppSession();
	const titleId = $props.id();
	let card: HTMLElement;

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			app.dialogs.close();
		} else if (e.key === 'Enter' && onSubmit) {
			if (card.contains(e.target as Node) && pressesButton(e)) return;
			e.preventDefault();
			onSubmit();
		}
	}
</script>

<svelte:window {onkeydown} />

<div class="modal" role="dialog" aria-modal="true" aria-labelledby={title && titleId}>
	<div
		class="card"
		bind:this={card}
		style:max-width={maxWidth}
		style:width="min({maxWidth}, 92vw)"
		style:max-height={maxHeight}
		style:overflow
	>
		{#if title}
			<div class="head" class:closable>
				<h2 id={titleId}>{title}</h2>
				{#if closable}
					<button type="button" onclick={app.dialogs.close} aria-label={app.t.close}>
						<span aria-hidden="true">×</span>
					</button>
				{/if}
			</div>
		{/if}
		{@render children()}
		{#if actions}
			<div class="dialog-actions">{@render actions()}</div>
		{/if}
	</div>
</div>

<style>
	.modal {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.35);
		display: grid;
		place-items: center;
		z-index: var(--z-modal);
	}
	.card {
		background: var(--bg-menu);
		padding: 20px;
		border-radius: 12px;
		box-shadow: var(--shadow);
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		margin-bottom: 12px;
	}
	h2 {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
	}
	.closable h2 {
		font-size: 1.5em;
		font-weight: bold;
	}
	.head button {
		width: 28px;
		height: 28px;
		padding: 0;
		display: grid;
		place-items: center;
		font-size: 18px;
		line-height: 1;
		flex-shrink: 0;
	}
</style>
