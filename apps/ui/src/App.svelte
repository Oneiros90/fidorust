<script lang="ts">
	import { onMount } from 'svelte';
	import { setAppSession } from './app/appContext';
	import { AppSession } from './app/appSession.svelte';
	import SheetPane from './canvas/SheetPane.svelte';
	import SheetSplitter from './canvas/SheetSplitter.svelte';
	import ComponentEditBar from './chrome/ComponentEditBar.svelte';
	import FilePickers from './chrome/FilePickers.svelte';
	import MenuBar from './chrome/MenuBar.svelte';
	import RightSidebar from './chrome/RightSidebar.svelte';
	import StatusBar from './chrome/StatusBar.svelte';
	import ToolSidebar from './chrome/ToolSidebar.svelte';
	import { setWindowTitle } from './desktop/files';
	import CurrentDialog from './dialogs/CurrentDialog.svelte';
	import ComponentGhost from './library/ComponentGhost.svelte';
	import ContextMenu from './menus/ContextMenu.svelte';
	import Scrim from './menus/Scrim.svelte';

	const app = new AppSession();
	setAppSession(app);
	const { files, library, pro, sheets, ui } = app;

	onMount(() => {
		app.start();
		return app.heldKeys.listen();
	});

	$effect(() => {
		document.title = files.title;
		setWindowTitle(files.title);
	});
</script>

<svelte:window onkeydown={app.onKeyDown} />
<svelte:document
	ondragover={files.onDragOver}
	ondrop={files.onDrop}
	oncontextmenu={(e) => e.preventDefault()}
/>

<div class="app">
	<MenuBar />
	{#if app.status.editing_component}
		<ComponentEditBar />
	{/if}
	<div class="body">
		<ToolSidebar />
		<main>
			<div class="panes">
				{#if app.status.split}
					<SheetPane pane={0} share={sheets.splitRatio} />
					<SheetSplitter />
					<SheetPane pane={1} share={1 - sheets.splitRatio} />
				{:else}
					<SheetPane pane={0} />
				{/if}
			</div>
			<StatusBar />
		</main>
		<RightSidebar />
	</div>
</div>

<FilePickers />
{#if library.drag.ghost}
	<ComponentGhost {...library.drag.ghost} />
{/if}
{#if ui.contextMenu}
	<ContextMenu menu={ui.contextMenu} />
{:else if ui.menu}
	<Scrim z="var(--z-scrim)" />
{/if}
<CurrentDialog />
{#if pro.overlay}
	<div {@attach pro.mountOverlay}></div>
{/if}

<style>
	.app {
		display: flex;
		flex-direction: column;
		height: 100%;
	}
	.body {
		flex: 1;
		display: flex;
		min-height: 0;
	}
	main {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}
	.panes {
		flex: 1;
		display: flex;
		min-height: 0;
	}
</style>
