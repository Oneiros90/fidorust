<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { commonNodeActionLabel, selectSameLabel } from '../i18n';
	import { PROJECT_LIBRARY } from '../library/catalog';
	import MenuItem from './MenuItem.svelte';
	import MenuSeparator from './MenuSeparator.svelte';
	import MenuSubmenu from './MenuSubmenu.svelte';

	const app = getAppSession();
	const { edit, files, library } = app;
	const status = $derived(app.status);
	const hasSelection = $derived(status.selected > 0);

	/** The component selected on the sheet goes in place of `{name}`. */
	function withComponent(label: string, none: string): string {
		const name = status.selected_library_name;
		return name ? label.replace('{name}', () => name) : none;
	}
</script>

<MenuItem label={app.t.cut} shortcut="Ctrl+X" disabled={!hasSelection} onclick={edit.cut} />
<MenuItem label={app.t.copy} shortcut="Ctrl+C" disabled={!hasSelection} onclick={edit.copy} />
<MenuItem label={app.t.paste} shortcut="Ctrl+V" onclick={edit.paste} />
<MenuItem label={app.t.pasteNewDoc} onclick={files.openFromClipboard} />
<MenuItem
	label={app.t.duplicate}
	shortcut="Ctrl+D"
	disabled={!hasSelection}
	onclick={edit.duplicate}
/>
<MenuItem label={app.t.delete} shortcut="Del" disabled={!hasSelection} onclick={edit.delete} />
<MenuSeparator />
<MenuItem label={app.t.undo} shortcut="Ctrl+Z" disabled={!status.can_undo} onclick={edit.undo} />
<MenuItem label={app.t.redo} shortcut="Ctrl+Y" disabled={!status.can_redo} onclick={edit.redo} />
<MenuSeparator />
<MenuItem label={app.t.rotate} shortcut="R" disabled={!hasSelection} onclick={edit.rotate} />
<MenuItem label={app.t.mirror} shortcut="S" disabled={!hasSelection} onclick={edit.mirror} />
<MenuSubmenu label={app.t.component}>
	<MenuSubmenu label={app.t.createFromSelection} disabled={!hasSelection}>
		{#each library.list.filter(({ writable }) => writable) as { stem, title } (stem)}
			{@const inProject = stem === PROJECT_LIBRARY}
			<MenuItem
				label={inProject ? app.t.createInProject : title}
				shortcut={inProject ? 'Ctrl+M' : undefined}
				onclick={() => library.createFromSelection(stem)}
			/>
		{/each}
	</MenuSubmenu>
	<MenuItem
		label={app.t.splitComponent}
		disabled={!status.can_split_component}
		onclick={edit.splitComponents}
	/>
	<MenuItem
		label={withComponent(app.t.editComponent, app.t.editComponentNone)}
		shortcut="Ctrl+Shift+M"
		disabled={!status.can_edit_component || status.editing_component !== null}
		onclick={library.editSelectedOnSheet}
	/>
	<MenuItem
		label={withComponent(app.t.selectInLibrary, app.t.selectInLibraryNone)}
		disabled={!status.selected_library_stem}
		onclick={library.revealSelectedOnSheet}
	/>
</MenuSubmenu>
{#if app.pro.available}
	<MenuSubmenu label={app.t.circuitMode} pro>
		<MenuItem
			label={commonNodeActionLabel(
				app.t,
				status.common_node_names,
				status.common_node_count,
				status.common_node_on
			)}
			title={status.common_node_on ? app.t.separateNodeHint : app.t.commonNodeHint}
			disabled={!status.can_common_node}
			onclick={edit.toggleCommonNode}
		/>
		<MenuItem
			label={app.t.autoroute}
			shortcut="F10"
			disabled={!hasSelection}
			onclick={edit.openAutoroute}
		/>
	</MenuSubmenu>
{/if}
<MenuSeparator />
<MenuItem label={app.t.selectAll} shortcut="Ctrl+A" onclick={edit.selectAll} />
<MenuItem
	label={selectSameLabel(app.t, status.select_same_kind, status.select_same_name)}
	shortcut="Ctrl+Shift+A"
	disabled={!status.select_same_kind}
	onclick={edit.selectSame}
/>
<MenuItem label={app.t.invertSelection} onclick={edit.invertSelection} />
<MenuSeparator />
<MenuItem
	label={app.t.rename}
	shortcut="Enter"
	disabled={!status.can_rename}
	onclick={edit.renameSelected}
/>
<MenuItem
	label={app.t.properties}
	shortcut="Alt+Enter"
	disabled={!hasSelection}
	onclick={edit.openProperties}
/>
