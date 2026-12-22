<script lang="ts">
	let { name }: { name: string } = $props();
</script>

<svg
	viewBox="0 0 24 24"
	fill="none"
	stroke="currentColor"
	stroke-width="1.75"
	stroke-linecap="round"
	stroke-linejoin="round"
	aria-hidden="true"
>
	{#if name === 'select'}
		<path fill="currentColor" stroke="none" d="M6 3.8v16.2l4.4-3.8 3.2 6.1 2.7-1.3-3.3-6.2H19z" />
	{:else if name === 'line'}
		<line x1="5" y1="18" x2="19" y2="6" />
		<circle cx="5" cy="18" r="1.55" fill="currentColor" stroke="none" />
		<circle cx="19" cy="6" r="1.55" fill="currentColor" stroke="none" />
	{:else if name === 'rect'}
		<rect x="5" y="6" width="14" height="12" rx="1.2" />
	{:else if name === 'ellipse'}
		<ellipse cx="12" cy="12" rx="8" ry="5.6" />
	{:else if name === 'poly'}
		<polyline points="4.5,17 9,6.5 14.2,13.8 19.5,7" />
	{:else if name === 'bezier'}
		<path d="M4.5 17c3.6 0 3.6-10.5 7.5-10.5S16 17 19.5 7" />
	{:else if name === 'text'}
		<path d="M7.4 18 12 6.4 16.6 18" />
		<path d="M9.1 13.4h5.8" />
	{:else if name === 'pin'}
		<circle cx="12" cy="12" r="2.2" fill="currentColor" stroke="none" />
	{:else if name === 'connection'}
		<line x1="4" y1="12" x2="20" y2="12" />
		<circle cx="12" cy="12" r="2.2" fill="currentColor" stroke="none" />
	{:else if name === 'pcb-track'}
		<path d="M5 17.5V12h7V6.5h7" stroke-width="2.35" />
	{:else if name === 'pcb-pad'}
		<circle cx="12" cy="12" r="7" />
		<circle cx="12" cy="12" r="2.7" />
	{:else if name === 'pcb-board'}
		<path d="M8 4.2H4.2V8" />
		<path d="M16 4.2h3.8V8" />
		<path d="M8 19.8H4.2V16" />
		<path d="M16 19.8h3.8V16" />
		<rect x="7.2" y="7.2" width="9.6" height="9.6" />
	{:else if name === 'pad-link'}
		<rect x="3.2" y="14.2" width="6.2" height="6.2" rx="1" />
		<circle cx="17.2" cy="6.4" r="2.5" />
		<line x1="8.6" y1="15.2" x2="15.2" y2="8.2" stroke-dasharray="2.1 1.7" />
	{:else if name === 'component'}
		<rect x="7.4" y="5.4" width="9.2" height="13.2" rx="1" />
		<path d="M4.2 9h3.2M4.2 12h3.2M4.2 15h3.2M16.6 9h3.2M16.6 12h3.2M16.6 15h3.2" />
	{:else if name === 'pan'}
		<polyline points="9 7.2 12 4 15 7.2" />
		<polyline points="9 16.8 12 20 15 16.8" />
		<polyline points="7.2 9 4 12 7.2 15" />
		<polyline points="16.8 9 20 12 16.8 15" />
		<line x1="12" y1="4" x2="12" y2="20" />
		<line x1="4" y1="12" x2="20" y2="12" />
	{:else if name === 'ruler'}
		<g transform="rotate(-18 12 12)">
			<line x1="3.5" y1="13" x2="20.5" y2="13" />
			<line x1="3.5" y1="8.5" x2="3.5" y2="16.5" />
			<line x1="20.5" y1="8.5" x2="20.5" y2="16.5" />
			<line x1="7.8" y1="13" x2="7.8" y2="10.2" />
			<line x1="12" y1="13" x2="12" y2="9.4" />
			<line x1="16.2" y1="13" x2="16.2" y2="10.2" />
		</g>
	{:else if name === 'zoom'}
		<circle cx="10.5" cy="10.5" r="5.6" />
		<line x1="14.6" y1="14.6" x2="19.4" y2="19.4" />
	{:else if name === 'circuit'}
		<rect x="7.5" y="6" width="9" height="12" rx="1.2" />
		<path d="M4 9.5h3.5M4 12h3.5M4 14.5h3.5M16.5 9.5H20M16.5 12H20M16.5 14.5H20" />
		<circle cx="5.2" cy="9.5" r="0.9" fill="currentColor" stroke="none" />
		<circle cx="5.2" cy="12" r="0.9" fill="currentColor" stroke="none" />
		<circle cx="5.2" cy="14.5" r="0.9" fill="currentColor" stroke="none" />
	{:else}
		<rect x="6" y="6" width="12" height="12" rx="1.2" />
	{/if}
</svg>

<style>
	svg {
		width: 20px;
		height: 20px;
		display: block;
	}
</style>
