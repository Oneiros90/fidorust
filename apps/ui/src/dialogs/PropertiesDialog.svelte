<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import { rgbaCss } from '../lib/color';
	import {
		parsePropValue,
		PROP_LABELS,
		toPatch,
		type PropFormField,
		type PropId,
		type PropKind,
		type PropValues
	} from '../lib/propForm';
	import Modal from './Modal.svelte';

	let { fields }: { fields: PropFormField[] } = $props();

	const FULL_WIDTH: PropId[] = ['text', 'useComponentLayers', 'padReach'];

	const app = getAppSession();
	const values = $state<PropValues>(
		untrack(() => Object.fromEntries(fields.map(({ id, value }) => [id, value])))
	);
	const name = $derived(fields.find(({ id }) => id === 'name'));
	const layerColor = $derived(app.layers.list[Number(values.layer ?? NaN)]?.color);

	function apply() {
		app.edit.applyProperties(toPatch(fields, values));
		app.dialogs.close();
	}

	/** Value and label of what can be chosen, `null` when it is written. */
	function choices(kind: PropKind): [string, string][] | null {
		const { t, layers } = app;
		switch (kind.kind) {
			case 'bool':
				return [
					['true', t.yes],
					['false', t.no]
				];
			case 'choice':
				return kind.options.map((option) => [option, option]);
			case 'layer':
				return layers.list.map((_, i) => [String(i), layers.nameOf(i)]);
			case 'padStyle':
				return [
					['Round', t.padRound],
					['Square', t.padSquare],
					['SquareRounded', t.padSquareRounded]
				];
			case 'padReach':
				return [
					['Both', t.padReachBoth],
					['Solder', t.padReachSolder],
					['Component', t.padReachComponent]
				];
			default:
				return null;
		}
	}
</script>

{#snippet control({ id, kind, value: initial, readOnly }: PropFormField)}
	{@const options = choices(kind)}
	{@const disabled = readOnly || (id === 'layer' && values.useComponentLayers === true)}
	{@const value = String(values[id] ?? '')}
	{#if options}
		<select
			{disabled}
			{value}
			onchange={(e) => (values[id] = parsePropValue(kind, e.currentTarget.value))}
		>
			<option value="">{app.t.indeterminate}</option>
			{#each options as [option, label] (option)}
				<option value={option}>{label}</option>
			{/each}
		</select>
	{:else}
		{@const number = kind.kind === 'int' ? kind : null}
		<input
			type={number ? 'number' : 'text'}
			min={number?.min}
			max={number?.max}
			placeholder={number || initial === null ? app.t.indeterminate : undefined}
			{disabled}
			{value}
			oninput={(e) => (values[id] = parsePropValue(kind, e.currentTarget.value))}
		/>
	{/if}
{/snippet}

<Modal title={app.t.propTitle} maxWidth="480px" onSubmit={apply}>
	<div class="form">
		{#if name}
			<div class="field full">
				{app.t.propName}
				{#if name.value}
					<strong>{name.value}</strong>
				{:else}
					<span class="muted">{name.value === null ? app.t.indeterminate : app.t.propNoName}</span>
				{/if}
			</div>
		{/if}
		{#each fields as field (field.id)}
			{#if field.id === 'useComponentLayers'}
				<label class="full check" title={app.t.propUseComponentLayersTooltip}>
					{app.t.propUseComponentLayers}
					<input
						type="checkbox"
						disabled={field.readOnly}
						checked={values.useComponentLayers === true}
						indeterminate={values.useComponentLayers === null}
						onchange={(e) => (values.useComponentLayers = e.currentTarget.checked)}
					/>
				</label>
			{:else if field.id !== 'name'}
				<label class={['field', { full: FULL_WIDTH.includes(field.id) }]}>
					{app.t[PROP_LABELS[field.id]]}
					{@render control(field)}
					{#if field.id === 'layer' && layerColor}
						<span class="swatch" style:background={rgbaCss(layerColor)} aria-hidden="true"></span>
					{/if}
				</label>
			{/if}
		{/each}
	</div>
	{#snippet actions()}
		<button type="button" class="primary" onclick={apply}>{app.t.ok}</button>
		<button type="button" onclick={app.dialogs.close}>{app.t.cancel}</button>
	{/snippet}
</Modal>

<style>
	.form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px 16px;
		align-items: end;
		margin-bottom: 16px;
		font-size: 13px;
	}
	.field {
		display: flex;
		flex-direction: column;
		gap: 3px;
		position: relative;
	}
	.full {
		grid-column: 1 / -1;
	}
	.check {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.check input {
		margin: 0;
	}
	strong {
		overflow-wrap: anywhere;
	}
	.muted {
		color: var(--fg-muted);
	}
	.swatch {
		position: absolute;
		right: 4px;
		bottom: 6px;
		width: 14px;
		height: 14px;
		border: 1px solid var(--border);
		border-radius: 2px;
		pointer-events: none;
	}
	select:disabled + .swatch {
		opacity: 0.4;
	}
</style>
