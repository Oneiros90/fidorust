<script lang="ts" module>
	const ICONS = {
		add: 'M8 3v10M3 8h10',
		import: 'M8 14V6M5 9l3-3 3 3M3 3h10',
		export: 'M8 2v8M5 8l3 3 3-3M3 13h10',
		delete: 'M3 5h10M6 5V3.5h4V5M5.5 5v8h5V5'
	};
</script>

<script lang="ts">
	let {
		icon,
		label,
		onclick
	}: {
		icon: keyof typeof ICONS;
		label: string;
		onclick: () => void;
	} = $props();
</script>

<button
	type="button"
	class={['flat-btn', { danger: icon === 'delete' }]}
	title={label}
	aria-label={label}
	onclick={(e) => {
		// It would open or close the folder.
		e.preventDefault();
		onclick();
	}}
>
	<svg
		viewBox="0 0 16 16"
		fill="none"
		stroke="currentColor"
		stroke-width="1.5"
		stroke-linecap="round"
		stroke-linejoin="round"
		aria-hidden="true"
	>
		<path d={ICONS[icon]} />
	</svg>
</button>

<style>
	button {
		width: 22px;
		height: 22px;
	}
</style>
