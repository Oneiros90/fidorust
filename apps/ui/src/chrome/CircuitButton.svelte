<!-- Turns the circuit view of FidoRust Pro on and off. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import ToolIcon from './ToolIcon.svelte';

	const app = getAppSession();
	const label = $derived(app.pro.licensed ? app.t.circuitMode : app.t.circuitModeLocked);
</script>

<button
	type="button"
	class={{ locked: !app.pro.licensed }}
	title={label}
	aria-label={label}
	aria-pressed={app.pro.circuitOn}
	disabled={app.pro.loading}
	onclick={app.pro.toggleCircuit}
>
	<ToolIcon name="circuit" />
	{app.t.circuitMode}
	{#if !app.pro.licensed}
		<svg
			class="lock"
			viewBox="0 0 16 16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.6"
			stroke-linecap="round"
			aria-hidden="true"
		>
			<rect x="3.2" y="7.2" width="9.6" height="6.4" rx="1.2" />
			<path d="M5.2 7.2V5.4a2.8 2.8 0 0 1 5.6 0V7.2" />
		</svg>
	{/if}
</button>

<style>
	button {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		margin-left: auto;
		padding: 5px 12px 5px 8px;
		border-radius: 999px;
		border: 1px solid #5aa0e6;
		background: linear-gradient(180deg, #1c4f8f 0%, #123a6b 100%);
		color: #e8f3ff;
		font: 600 12px/1 var(--font);
		letter-spacing: 0.04em;
		text-transform: uppercase;
		box-shadow:
			0 1px 0 rgba(255, 255, 255, 0.12) inset,
			0 4px 12px rgba(12, 40, 80, 0.28);
	}
	button.locked {
		padding-right: 10px;
	}
	button:hover:not(:disabled) {
		background: linear-gradient(180deg, #2560a8 0%, #184a82 100%);
	}
	button[aria-pressed='true'] {
		border-color: #f03a3a;
		background: linear-gradient(180deg, #c42828 0%, #8e1c1c 100%);
		color: #e8f3ff;
		box-shadow:
			0 1px 0 rgba(255, 255, 255, 0.16) inset,
			0 0 0 1px rgba(240, 58, 58, 0.35);
	}
	button:disabled {
		opacity: 0.65;
		cursor: wait;
	}
	button > :global(svg) {
		width: 16px;
		height: 16px;
	}
	button > .lock {
		width: 12px;
		height: 12px;
		opacity: 0.85;
	}
</style>
