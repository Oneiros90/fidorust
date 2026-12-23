<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import Modal from '../dialogs/Modal.svelte';
	import { PURCHASE_URL } from './license';

	let { onActivated }: { onActivated: () => void } = $props();

	const app = getAppSession();
	const errorId = $props.id();
	let key = $state('');
	let invalid = $state(false);

	function activate() {
		if (!key.trim()) return;
		invalid = !app.pro.activate(key);
		if (invalid) return;
		app.dialogs.finish(onActivated);
	}
</script>

<Modal title={app.t.licenseTitle} closable onSubmit={activate}>
	<p class="lead">{app.t.licenseBody}</p>
	<label>
		{app.t.licenseKey}
		<input
			type="text"
			bind:value={key}
			oninput={() => (invalid = false)}
			placeholder={app.t.licenseKeyPlaceholder}
			autocomplete="off"
			aria-invalid={invalid}
			aria-describedby={invalid ? errorId : undefined}
		/>
	</label>
	{#if invalid}
		<p id={errorId} class="error" role="alert">{app.t.licenseInvalid}</p>
	{/if}
	<p class="hint">{app.t.licenseHint}</p>
	{#snippet actions()}
		<a href={PURCHASE_URL} target="_blank" rel="noopener noreferrer">{app.t.licenseBuy}</a>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
		<button type="button" class="primary" disabled={!key.trim()} onclick={activate}>
			{app.t.licenseActivate}
		</button>
	{/snippet}
</Modal>

<style>
	.lead {
		margin: 0 0 12px;
		line-height: 1.45;
	}
	label {
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: 13px;
	}
	input {
		padding: 8px 10px;
	}
	.error {
		margin: 8px 0 0;
		font-size: 12px;
		color: var(--danger);
	}
	.hint {
		margin: 10px 0 16px;
		font-size: 12px;
		color: var(--fg-muted);
	}
	a {
		margin-right: auto;
		align-self: center;
		color: var(--accent);
		font-size: 13px;
	}
</style>
