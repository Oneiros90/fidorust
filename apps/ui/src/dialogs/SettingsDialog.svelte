<!-- Settings in sections, with a list of these on the left. -->
<script lang="ts" generics="Id extends string">
	import type { Snippet } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import Modal from './Modal.svelte';

	let {
		title,
		sections,
		section = $bindable(),
		onApply,
		children
	}: {
		title: string;
		/** `heading` is written above the section in the list. */
		sections: { id: Id; label: string; heading?: string }[];
		section: Id;
		onApply: () => void;
		/** Fields of `section`. */
		children: Snippet;
	} = $props();

	const app = getAppSession();

	const confirm = () => app.dialogs.finish(onApply);
</script>

<Modal {title} maxHeight="520px" overflow="hidden" onSubmit={confirm}>
	<div class="settings">
		<nav aria-label={title}>
			{#each sections as { id, label, heading } (id)}
				{#if heading}
					<div class="heading">{heading}</div>
				{/if}
				<button
					type="button"
					class={{ current: section === id }}
					aria-current={section === id}
					onclick={() => (section = id)}
				>
					{label}
				</button>
			{/each}
		</nav>
		<div class="fields">
			<h3>{sections.find(({ id }) => id === section)?.label}</h3>
			{@render children()}
		</div>
	</div>
	{#snippet actions()}
		<button type="button" class="primary" onclick={confirm}>{app.t.ok}</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>

<style>
	.settings {
		display: grid;
		grid-template-columns: 168px 1fr;
		min-height: 280px;
		max-height: 360px;
		border: 1px solid var(--border);
		border-radius: 8px;
		overflow: hidden;
		margin-bottom: 16px;
	}
	nav {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 8px 6px;
		background: var(--bg-panel);
		border-right: 1px solid var(--border);
		overflow: auto;
	}
	.heading {
		margin: 8px 10px 2px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--fg-muted);
	}
	nav button {
		text-align: left;
		padding: 7px 10px;
		border: 0;
		border-radius: 4px;
		background: transparent;
	}
	nav button:hover {
		background: color-mix(in srgb, var(--fg) 8%, transparent);
	}
	nav button.current {
		background: color-mix(in srgb, var(--accent) 18%, transparent);
		color: var(--accent);
		font-weight: 600;
	}
	.fields {
		padding: 16px 20px;
		overflow: auto;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	h3 {
		margin: 0 0 4px;
		font-size: 14px;
		font-weight: 600;
	}
</style>
