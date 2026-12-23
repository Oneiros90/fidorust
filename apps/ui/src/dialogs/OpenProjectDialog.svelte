<!-- A project is about to take the place of one that is not saved. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import Modal from './Modal.svelte';

	let { onOpen, onInclude }: { onOpen: () => void; onInclude: () => void } = $props();

	const app = getAppSession();
</script>

<Modal title={app.t.unsavedTitle} maxWidth="420px">
	<p class="dialog-text">{app.t.openFcdBody}</p>
	<div class="choices">
		<button type="button" class="danger" onclick={() => app.dialogs.finish(onOpen)}>
			{app.t.openFcdDiscard}
		</button>
		<button
			type="button"
			class="primary"
			disabled={app.status.editing_component !== null}
			onclick={() => app.dialogs.finish(onInclude)}
		>
			{app.t.openFcdInclude}
		</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	</div>
</Modal>

<style>
	.choices {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
</style>
