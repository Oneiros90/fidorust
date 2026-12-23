<!-- A pitch of the sheet, with its fields in a balloon. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { clampInt } from '../lib/num';
	import { formatLuAsMm } from '../lib/units';

	let {
		label,
		x,
		y,
		max,
		enabled,
		enabledLabel,
		onChange,
		onEnable
	}: {
		label: string;
		/** LU. */
		x: number;
		y: number;
		max: number;
		enabled: boolean;
		enabledLabel: string;
		onChange: (x: number, y: number) => void;
		onEnable: (on: boolean) => void;
	} = $props();

	const app = getAppSession();
	const text = $derived(`${label} ${x}×${y}${enabled ? '' : ` ${app.t.statusOff}`}`);
</script>

{#snippet pitch(axis: string, value: number, set: (value: number) => void)}
	<label>
		<span class="axis">{axis}</span>
		<input
			type="number"
			min="1"
			{max}
			step="1"
			{value}
			oninput={({ currentTarget: { valueAsNumber } }) => {
				if (!Number.isNaN(valueAsNumber)) set(clampInt(valueAsNumber, 1, max));
			}}
		/>
		<span class="mm">{formatLuAsMm(value)}</span>
	</label>
{/snippet}

<div class="setting">
	<button type="button" class={{ off: !enabled }} aria-haspopup="true">{text}</button>
	<div class="flyout">
		<div class="balloon" role="group" aria-label={label}>
			{@render pitch('X', x, (next) => onChange(next, y))}
			{@render pitch('Y', y, (next) => onChange(x, next))}
			<label class="enable">
				<input
					type="checkbox"
					checked={enabled}
					onchange={(e) => onEnable(e.currentTarget.checked)}
				/>
				{enabledLabel}
			</label>
		</div>
	</div>
</div>

<style>
	.setting {
		position: relative;
	}
	button {
		font: inherit;
		line-height: 1.4;
		padding: 0 7px;
		border-radius: 999px;
		background: transparent;
		color: inherit;
	}
	.off {
		opacity: 0.65;
	}
	.setting:hover > button,
	.setting:focus-within > button {
		border-color: var(--accent);
		color: var(--fg);
		opacity: 1;
	}
	.flyout {
		display: none;
		position: absolute;
		bottom: 100%;
		left: 50%;
		transform: translateX(-50%);
		padding-bottom: 6px;
	}
	.setting:hover > .flyout,
	.setting:focus-within > .flyout {
		display: block;
	}
	.balloon {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 3px;
		padding: 5px 6px;
		background: var(--bg-menu);
		border: 1px solid var(--border);
		border-radius: 6px;
		box-shadow: var(--shadow);
		color: var(--fg);
		font-family: var(--font);
		font-size: 11px;
		line-height: 1.2;
	}
	.balloon::after {
		content: '';
		position: absolute;
		left: 50%;
		bottom: -4px;
		width: 7px;
		height: 7px;
		background: var(--bg-menu);
		border-right: 1px solid var(--border);
		border-bottom: 1px solid var(--border);
		transform: translateX(-50%) rotate(45deg);
	}
	label {
		display: flex;
		align-items: center;
		gap: 5px;
	}
	.enable {
		padding-top: 1px;
		color: var(--fg-muted);
		cursor: pointer;
	}
	.axis,
	.mm,
	input[type='number'] {
		font-family: var(--mono);
		font-size: 11px;
	}
	.axis,
	.mm {
		color: var(--fg-muted);
		cursor: default;
	}
	.mm {
		min-width: 4.6em;
		font-size: 10px;
	}
	input[type='number'] {
		width: 56px;
		padding: 1px 2px 1px 4px;
		line-height: 1.3;
		border-radius: 4px;
	}
	/* Always shown: the balloon has no room to spare for them to come and go. */
	input[type='number']::-webkit-inner-spin-button,
	input[type='number']::-webkit-outer-spin-button {
		opacity: 1;
		height: 1.35em;
	}
	input[type='checkbox'] {
		margin: 0;
		accent-color: var(--accent);
	}
</style>
