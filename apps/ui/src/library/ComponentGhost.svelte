<!-- Component being dragged, while the pointer is not on the sheet. -->
<script lang="ts">
	import { attachSvg } from '../lib/svgElement';
	import type { Ghost } from './drag.svelte';

	let { svg, x, y, ox, oy, w, h, scale, quarterTurns }: Ghost = $props();
</script>

<div
	style:left="{x - ox * scale}px"
	style:top="{y - oy * scale}px"
	style:width="{w * scale}px"
	style:height="{h * scale}px"
	style:transform="rotate({quarterTurns * 90}deg)"
	style:transform-origin="{ox * scale}px {oy * scale}px"
	{@attach attachSvg(svg)}
></div>

<style>
	div {
		position: fixed;
		pointer-events: none;
		z-index: var(--z-ghost);
		opacity: 0.92;
	}
	div :global(svg) {
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
	}
</style>
