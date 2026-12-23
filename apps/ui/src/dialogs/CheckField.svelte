<script lang="ts">
	let {
		label,
		hint,
		checked = $bindable()
	}: {
		label: string;
		hint?: string;
		checked: boolean;
	} = $props();
</script>

<label>
	<input type="checkbox" bind:checked />
	<span>
		{label}
		{#if hint}
			<small>{hint}</small>
		{/if}
	</span>
</label>

<style>
	label {
		display: flex;
		align-items: baseline;
		gap: 8px;
		font-size: 13px;
	}
	input {
		position: relative;
		top: 2px;
		margin: 0;
	}
	small {
		display: block;
		margin-top: 2px;
		color: var(--fg-muted);
		font-size: 12px;
	}
</style>
