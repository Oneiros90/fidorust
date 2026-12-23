<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { Confirm } from '../app/dialogs.svelte';
	import Modal from './Modal.svelte';

	let { title, body, action, danger = false, onConfirm }: Confirm = $props();

	const app = getAppSession();

	const confirm = () => app.dialogs.finish(onConfirm);
</script>

<Modal {title} maxWidth="420px" onSubmit={confirm}>
	<p class="dialog-text">{body}</p>
	{#snippet actions()}
		<button type="button" class={danger ? 'danger' : 'primary'} onclick={confirm}>{action}</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>
