<script lang="ts">
	import { getAppSession } from '../app/appContext';

	let { show, onChange }: { show: boolean; onChange: (show: boolean) => void } = $props();

	const app = getAppSession();
	const label = $derived(show ? app.t.hideLayer : app.t.showLayer);
</script>

<button
	type="button"
	class={['flat-btn', { off: !show }]}
	title={label}
	aria-label={label}
	onclick={() => onChange(!show)}
>
	<svg
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="2"
		stroke-linecap="round"
		aria-hidden="true"
	>
		{#if show}
			<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7-10-7-10-7z" />
			<circle cx="12" cy="12" r="3" />
		{:else}
			<path
				d="M3 3l18 18M10.6 10.6A3 3 0 0 0 12 15a3 3 0 0 0 2.4-1.2M9.9 5.1A11 11 0 0 1 12 5c6 0 10 7 10 7a18 18 0 0 1-3.2 3.8M6.1 6.1C3.7 8 2 12 2 12s4 7 10 7a10 10 0 0 0 4-.8"
			/>
		{/if}
	</svg>
</button>

<style>
	.off {
		opacity: 0.45;
	}
</style>
