<script lang="ts">
	import { formatLuAsMm } from '../lib/units';

	let {
		label,
		value = $bindable(),
		min,
		max,
		step = 1,
		mm = false,
		inline = false
	}: {
		label: string;
		value: number;
		min: number;
		max: number;
		step?: number;
		/** The value is in LU, and is also shown in millimetres. */
		mm?: boolean;
		/** With the label at the left of the field, instead of above it. */
		inline?: boolean;
	} = $props();
</script>

<label class={{ inline }}>
	{label}
	<span>
		<input class={{ short: mm }} type="number" {min} {max} {step} bind:value />
		{#if mm}
			<small>{formatLuAsMm(value)}</small>
		{/if}
	</span>
</label>

<style>
	label {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 13px;
		max-width: 280px;
	}
	.inline {
		flex-direction: row;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		max-width: none;
	}
	span {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	input {
		width: 100%;
	}
	.short {
		width: 88px;
	}
	small {
		min-width: 4.5rem;
		font-family: var(--mono);
		font-size: 12px;
		color: var(--fg-muted);
		cursor: default;
		user-select: none;
	}
</style>
