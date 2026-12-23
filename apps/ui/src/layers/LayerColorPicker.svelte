<script lang="ts">
	import ColorPicker, { ChromeVariant, type RgbaColor } from 'svelte-awesome-color-picker';
	import { getAppSession } from '../app/appContext';
	import type { Rgba } from '../lib/color';
	import { clamp } from '../lib/num';
	import LayerColorInput from './LayerColorInput.svelte';

	let {
		color,
		label,
		onChange,
		onOpen
	}: {
		color: Rgba;
		label: string;
		onChange: (color: Rgba) => void;
		onOpen?: () => void;
	} = $props();

	const app = getAppSession();
	const components = { ...ChromeVariant, input: LayerColorInput };
	/** What the picker works on: it would lose precision through the four bytes of `color`. */
	let picked = $state.raw<RgbaColor>({ r: 0, g: 0, b: 0, a: 1 });
	let isOpen = $state(false);

	const texts = $derived({
		label: {
			h: app.t.colorHue,
			s: app.t.colorSat,
			v: app.t.colorVal,
			r: app.t.colorRed,
			g: app.t.colorGreen,
			b: app.t.colorBlue,
			a: app.t.layerOpacity,
			hex: app.t.colorHex,
			withoutColor: app.t.layer
		},
		color: { rgb: 'RGB', hsv: 'HSV', hex: 'HEX' },
		changeTo: app.t.colorChangeTo
	});

	$effect.pre(() => {
		if (isOpen) return;
		const [r, g, b, a] = color;
		picked = { r, g, b, a: a / 255 };
	});

	function setOpen(open: boolean) {
		isOpen = open;
		if (open) onOpen?.();
	}

	function onInput({ rgb }: { rgb: RgbaColor | null }) {
		if (!rgb) return;
		const { r, g, b, a } = rgb;
		const next = [r, g, b, clamp(a, 0, 1) * 255].map(Math.round) as Rgba;
		if (next.some((value, i) => value !== color[i])) onChange(next);
	}

	/** Escape closes the picker, and not the dialog that it is in. */
	function onkeydowncapture(e: KeyboardEvent) {
		if (isOpen && e.key === 'Escape') e.stopImmediatePropagation();
	}
</script>

<svelte:window {onkeydowncapture} />

<div class="picker">
	<ColorPicker
		bind:rgb={picked}
		bind:isOpen={() => isOpen, setOpen}
		{components}
		{label}
		{texts}
		sliderDirection="horizontal"
		textInputModes={['hex', 'rgb']}
		{onInput}
	/>
</div>

<style>
	.picker {
		flex-shrink: 0;
		display: flex;
		--input-size: 22px;
		--picker-height: 128px;
		--slider-width: 12px;
		--picker-indicator-size: 10px;
		--picker-z-index: var(--cp-z, var(--z-flyout));
		--focus-color: var(--accent);
		--cp-bg-color: var(--bg-menu);
		--cp-border-color: var(--border);
		--cp-text-color: var(--fg);
		--cp-input-color: var(--bg-panel);
		--cp-button-hover-color: color-mix(in srgb, var(--accent) 18%, transparent);
		--checker-dark: color-mix(in srgb, var(--fg) 14%, transparent);
		--checker: linear-gradient(
			45deg,
			var(--checker-dark) 25%,
			transparent 25%,
			transparent 75%,
			var(--checker-dark) 75%
		);
		--alpha-grid-bg: var(--checker) 0 0 / 8px 8px, var(--checker) 4px 4px / 8px 8px, var(--bg-menu);
	}
	.picker :global(.color-picker),
	.picker :global(.a) {
		--alpha-grid-bg: inherit;
		display: inline-flex;
	}
	.picker :global(.wrapper) {
		--picker-width: 228px;
		--text-input-margin: 6px 8px 8px;
		box-shadow: var(--shadow);
		font-family: var(--font);
		font-size: 12px;
		margin: 0;
		border-radius: var(--radius);
		overflow: hidden;
	}
	.picker :global(.h),
	.picker :global(.a) {
		--thumb-border: 1px solid var(--border);
		--thumb-background: var(--bg-menu);
	}
	.picker :global(.text-input input),
	.picker :global(.text-input button) {
		font-family: var(--mono);
		font-size: 11px;
		border-radius: 6px;
		border: 1px solid var(--border);
		background: var(--bg-panel);
		color: var(--fg);
	}
	.picker :global(.text-input input[type='number']) {
		appearance: textfield;
	}
	.picker :global(.text-input input[type='number']::-webkit-outer-spin-button),
	.picker :global(.text-input input[type='number']::-webkit-inner-spin-button) {
		appearance: none;
	}
	.picker :global(.text-input button:hover) {
		border-color: var(--accent);
		background: var(--cp-button-hover-color);
	}
</style>
