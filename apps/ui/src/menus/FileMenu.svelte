<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { EXAMPLES } from '../lib/examples';
	import MenuItem from './MenuItem.svelte';
	import MenuSeparator from './MenuSeparator.svelte';
	import MenuSubmenu from './MenuSubmenu.svelte';

	const app = getAppSession();
	const { files } = app;
</script>

<MenuItem label={app.t.new} onclick={files.askForNew} />
<MenuSeparator />
<MenuSubmenu label={app.t.open}>
	<MenuItem label={app.t.openFromFile} shortcut="Ctrl+O" onclick={files.pickProject} />
	<MenuItem label={app.t.openFromClipboard} onclick={files.openFromClipboard} />
	<MenuSubmenu label={app.t.recent}>
		{#each files.recent as project (project.name)}
			<MenuItem label={project.name} onclick={() => files.openRecent(project)} />
		{:else}
			<MenuItem label={app.t.noRecent} disabled />
		{/each}
	</MenuSubmenu>
	<MenuSubmenu label={app.t.examples}>
		{#each EXAMPLES as example (example.file)}
			<MenuItem label={example.label} onclick={() => files.openExample(example)} />
		{/each}
	</MenuSubmenu>
</MenuSubmenu>
<MenuItem
	label={app.status.editing_component ? app.t.saveComponent : app.t.save}
	shortcut="Ctrl+S"
	onclick={files.save}
/>
<MenuItem label={app.t.importLibrary} onclick={files.pickLibraries} />
<MenuItem label={app.t.export} onclick={() => files.openExport('svg')} />
<MenuSubmenu label={app.t.share}>
	<MenuItem label={app.t.shareLink} onclick={files.shareLink} />
	<MenuItem label={app.t.shareFcd} onclick={files.shareFcd} />
</MenuSubmenu>
<MenuSeparator />
<MenuItem label={app.t.print} onclick={() => files.openExport('print')} />
