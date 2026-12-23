<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { UnresolvedComponent } from '../app/dialogs.svelte';
	import Modal from './Modal.svelte';

	let { items }: { items: UnresolvedComponent[] } = $props();

	const app = getAppSession();
</script>

<Modal
	title={app.t.unresolvedComponentsTitle}
	maxWidth="520px"
	overflow="hidden"
	onSubmit={app.dialogs.close}
>
	<p class="dialog-text">{app.t.unresolvedComponentsBody}</p>
	<ul>
		{#each items as { name, count } (name)}
			<li>
				<span class="name">{name}</span>
				{#if count > 1}
					<span class="count">{app.t.unresolvedComponentTimes.replace('{n}', String(count))}</span>
				{/if}
			</li>
		{/each}
	</ul>
	{#snippet actions()}
		<button type="button" class="primary" onclick={app.dialogs.close}>{app.t.ok}</button>
	{/snippet}
</Modal>

<style>
	ul {
		margin: 0 0 16px;
		padding: 0;
		list-style: none;
		max-height: min(40vh, 320px);
		overflow: auto;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		font-family: var(--mono);
		font-size: 12px;
	}
	li {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
		padding: 6px 10px;
		border-bottom: 1px solid var(--border);
	}
	li:last-child {
		border-bottom: none;
	}
	.name {
		overflow-wrap: anywhere;
	}
	.count {
		flex-shrink: 0;
		color: var(--fg-muted);
	}
</style>
