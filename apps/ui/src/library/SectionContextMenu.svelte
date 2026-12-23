<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSeparator from '../menus/MenuSeparator.svelte';

	let { name }: { name: string } = $props();

	const app = getAppSession();
</script>

<MenuItem label={app.t.renameLibrary} onclick={() => app.ui.rename({ kind: 'section', name })} />
<MenuSeparator />
<MenuItem
	label={app.t.deleteLibrary}
	title={app.t.deleteSectionHint}
	onclick={() => app.library.deleteSection(name)}
/>
