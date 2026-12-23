<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSeparator from '../menus/MenuSeparator.svelte';
	import { PROJECT_LIBRARY } from './catalog';

	let { stem }: { stem: string } = $props();

	const app = getAppSession();
</script>

{#if stem === PROJECT_LIBRARY}
	<MenuItem label={app.t.createSection} onclick={() => app.library.createSection()} />
{:else}
	<MenuItem label={app.t.renameLibrary} onclick={() => app.ui.rename({ kind: 'library', stem })} />
{/if}
<MenuItem label={app.t.exportLibrary} onclick={() => app.files.exportLibrary(stem)} />
<MenuSeparator />
<MenuItem label={app.t.deleteLibrary} onclick={() => app.library.askToDeleteLibrary(stem)} />
