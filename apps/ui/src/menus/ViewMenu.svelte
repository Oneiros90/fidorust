<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from './MenuItem.svelte';

	const app = getAppSession();
</script>

<MenuItem label={app.t.fit} onclick={app.edit.fit} />
<MenuItem
	label={app.t.dualSheet}
	checked={app.status.split}
	disabled={app.status.editing_component !== null}
	onclick={app.sheets.toggleSplit}
/>
