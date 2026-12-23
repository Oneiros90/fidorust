<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import CopyButton from './CopyButton.svelte';
	import Modal from './Modal.svelte';

	let { url }: { url: string | null } = $props();

	const app = getAppSession();
</script>

<Modal title={app.t.shareLinkTitle} maxWidth="560px" closable>
	<div class="row">
		<input type="text" readonly value={url ?? ''} />
		<CopyButton text={url} />
	</div>
</Modal>

<style>
	.row {
		display: flex;
		gap: 8px;
	}
	input {
		flex: 1;
		min-width: 0;
		padding: 6px 8px;
		font-family: var(--mono);
		font-size: 12px;
	}
</style>
