<!-- For the components selected, or for a single one. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { LibraryRef } from '../app/engineTypes';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSeparator from '../menus/MenuSeparator.svelte';
	import MenuSubmenu from '../menus/MenuSubmenu.svelte';
	import { PROJECT_LIBRARY } from './catalog';

	let { item }: { item: LibraryRef } = $props();

	const app = getAppSession();
	const { library } = app;
	const single = $derived(library.selection.length === 0);
	const items = $derived(single ? [item] : library.selection);
	const name = $derived(
		library.list
			.find(({ stem }) => stem === item.stem)
			?.categories.flatMap(({ components }) => components)
			.find(({ key }) => key === item.key)?.name ?? item.key
	);

	/** Sections of the project library, first the place outside them, which has no name. */
	const sections = $derived.by(() => {
		const project = library.list.find(({ stem }) => stem === PROJECT_LIBRARY);
		const names = project?.categories.map((category) => category.name) ?? [];
		const all = project ? new Set(['', ...names]) : [];
		return [...all].filter((section) => library.canMove(items, PROJECT_LIBRARY, section));
	});
	const libraries = $derived(
		library.list.filter(({ kind, stem }) => kind === 'local' && library.canMove(items, stem, ''))
	);
</script>

{#if single}
	<MenuItem
		label={app.t.editComponent.replace('{name}', () => name)}
		disabled={app.status.editing_component !== null}
		onclick={() => library.editComponent(item)}
	/>
	<MenuItem label={app.t.editComponentName} onclick={() => library.beginRename(item, 'name')} />
	<MenuItem label={app.t.editComponentId} onclick={() => library.beginRename(item, 'key')} />
{/if}
<MenuSubmenu
	label={app.t.moveComponentTo}
	side="left"
	disabled={sections.length + libraries.length === 0}
>
	{#each sections as section (section)}
		<MenuItem
			label={section || app.t.projectLibrary}
			onclick={() => library.moveComponents(items, PROJECT_LIBRARY, section)}
		/>
	{/each}
	{#if sections.length > 0 && libraries.length > 0}
		<MenuSeparator />
	{/if}
	{#each libraries as { stem, title } (stem)}
		<MenuItem label={title} onclick={() => library.moveComponents(items, stem, '')} />
	{/each}
</MenuSubmenu>
{#if single}
	<MenuSeparator />
	<MenuItem label={app.t.deleteComponent} onclick={() => library.askToDeleteComponent(item)} />
{/if}
