<script lang="ts">
	import { untrack } from 'svelte';
	import { focusAndSelect } from '../lib/focus';

	/**
	 * Name of a component, pad or pin. `x`/`y` are CSS pixels in the canvas box.
	 * With `onCommit` the name can be edited: Enter or leaving the field confirms, Esc cancels.
	 */
	let {
		name,
		x,
		y,
		boundsWidth,
		boundsHeight,
		gapX = 14,
		gapY = 18,
		front = false,
		label,
		onCommit,
		onCancel
	}: {
		name: string;
		x: number;
		y: number;
		boundsWidth: number;
		boundsHeight: number;
		/** Distance from `x`/`y`. The default leaves room for the mouse cursor. */
		gapX?: number;
		gapY?: number;
		/** Drawn above the other names. */
		front?: boolean;
		label?: string;
		onCommit?: (name: string) => void;
		onCancel?: () => void;
	} = $props();

	const EDGE = 6;

	let width = $state(0);
	let height = $state(0);
	let value = $state(untrack(() => name));
	let closed = false;

	function close(confirm: boolean) {
		if (closed) return;
		closed = true;
		if (confirm) onCommit?.(value);
		else onCancel?.();
	}

	function onKey(e: KeyboardEvent) {
		e.stopPropagation();
		if (e.isComposing || (e.key !== 'Enter' && e.key !== 'Escape')) return;
		e.preventDefault();
		close(e.key === 'Enter');
	}

	const left = $derived(Math.max(EDGE, Math.min(x + gapX, boundsWidth - width - EDGE)));
	/* Below the cursor, or above it when there is no room. */
	const top = $derived(
		y + gapY + height + EDGE <= boundsHeight ? y + gapY : Math.max(EDGE, y - gapY - height)
	);
</script>

<div
	class={['name-tooltip', { front, editing: onCommit }]}
	role={onCommit ? undefined : 'tooltip'}
	bind:offsetWidth={width}
	bind:offsetHeight={height}
	style:left={`${left}px`}
	style:top={`${top}px`}
>
	{#if onCommit}
		<!-- The hidden copy of the text gives the field its width. -->
		<span class="sizer" aria-hidden="true">{value}</span>
		<input
			{@attach focusAndSelect}
			bind:value
			type="text"
			size="1"
			aria-label={label}
			autocomplete="off"
			spellcheck="false"
			onkeydown={onKey}
			onblur={() => close(true)}
		/>
	{:else}
		{name}
	{/if}
</div>

<style>
	/* Inverted colours and a halo: it must never read as part of the drawing. */
	.name-tooltip {
		position: absolute;
		z-index: 1;
		width: max-content;
		max-width: min(320px, calc(100% - 12px));
		padding: 4px 10px;
		border-radius: 6px;
		background: var(--fg);
		color: var(--bg);
		box-shadow:
			0 0 0 2px var(--canvas-bg),
			0 6px 18px rgba(0, 0, 0, 0.35);
		font-size: 13px;
		font-weight: 600;
		line-height: 1.35;
		overflow-wrap: anywhere;
		pointer-events: none;
		user-select: none;
	}
	.name-tooltip.front {
		z-index: 2;
	}
	.editing {
		display: grid;
		min-width: 72px;
		box-shadow:
			0 0 0 2px var(--accent),
			0 6px 18px rgba(0, 0, 0, 0.35);
		pointer-events: auto;
	}
	.sizer,
	.editing input {
		grid-area: 1 / 1;
		min-width: 0;
	}
	.sizer {
		visibility: hidden;
		overflow: hidden;
		white-space: pre;
		/* Room for the caret after the last letter. */
		padding-right: 2px;
	}
	.editing input {
		width: 100%;
		padding: 0;
		border: none;
		outline: none;
		background: none;
		color: inherit;
		font: inherit;
		user-select: text;
	}
	.editing input::selection {
		background: var(--accent);
		color: var(--accent-fg);
	}
</style>
