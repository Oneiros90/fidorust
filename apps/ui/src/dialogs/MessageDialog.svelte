<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import Modal from './Modal.svelte';

	let { title, body }: { title?: string; body: string } = $props();

	const app = getAppSession();
</script>

<Modal {title} maxWidth="420px" onSubmit={app.dialogs.close}>
	<p class="dialog-text">{body}</p>
	{#snippet actions()}
		<button type="button" class="primary" onclick={app.dialogs.close}>{app.t.ok}</button>
	{/snippet}
</Modal>
