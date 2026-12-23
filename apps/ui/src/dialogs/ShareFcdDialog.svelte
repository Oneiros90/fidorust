<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import CopyButton from './CopyButton.svelte';
	import Modal from './Modal.svelte';

	let { text }: { text: string } = $props();

	const app = getAppSession();
</script>

<Modal title={app.t.shareFcdTitle} maxWidth="640px" closable>
	<textarea readonly value={text} rows="16"></textarea>
	{#snippet actions()}
		<CopyButton {text} />
	{/snippet}
</Modal>

<style>
	textarea {
		display: block;
		width: 100%;
		margin-bottom: 8px;
		padding: 8px;
		resize: vertical;
		font-family: var(--mono);
		font-size: 12px;
		color: var(--fg);
		background: var(--bg-panel);
		border: 1px solid var(--border);
		border-radius: 6px;
	}
</style>
