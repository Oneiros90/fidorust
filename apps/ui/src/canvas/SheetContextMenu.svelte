<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSeparator from '../menus/MenuSeparator.svelte';

	let { pane, index }: { pane: number; index: number } = $props();

	const app = getAppSession();
</script>

<MenuItem label={app.t.renameSheet} onclick={() => app.ui.rename({ kind: 'sheet', pane, index })} />
<MenuItem label={app.t.duplicateSheet} onclick={() => app.sheets.duplicate(pane, index)} />
<MenuItem
	label={app.t.deleteSheet}
	disabled={app.status.sheets.length === 1}
	onclick={() => app.sheets.askToDelete(index)}
/>
<MenuSeparator />
<MenuItem label={app.t.sheetSettings} onclick={() => app.sheets.openSettings(pane, index)} />
