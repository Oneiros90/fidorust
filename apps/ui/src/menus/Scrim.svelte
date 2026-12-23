<!-- Covers the window under an open menu, and closes it. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';

	let { z }: { z: string } = $props();

	const app = getAppSession();
</script>

<button type="button" style:z-index={z} aria-label={app.t.close} onclick={app.ui.closeMenus}
></button>

<style>
	button {
		position: fixed;
		inset: 0;
		background: transparent;
		border: none;
	}
</style>
