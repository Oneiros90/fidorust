<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import MenuItem from '../menus/MenuItem.svelte';
	import MenuSeparator from '../menus/MenuSeparator.svelte';
	import MenuSubmenu from '../menus/MenuSubmenu.svelte';

	let { stem, componentKey }: { stem: string; componentKey: string } = $props();

	const app = getAppSession();
	const many = $derived(app.librarySelection.length > 0);
	const items = $derived(many ? app.librarySelection : [{ stem, key: componentKey }]);
	const name = $derived(
		app.libs
			.find((l) => l.stem === stem)
			?.categories.flatMap((c) => c.components)
			.find((c) => c.key === componentKey)?.name ?? componentKey
	);
	const editing = $derived(!!app.status.editing_component);

	const project = $derived(
		app.libs
			.filter((l) => l.kind === 'project')
			.flatMap((l) => ['', ...l.categories.map((c) => c.name).filter(Boolean)])
			.filter((section) => app.canMoveComponents(items, 'project', section))
	);
	const user = $derived(
		app.libs.filter((l) => l.kind === 'local' && app.canMoveComponents(items, l.stem, ''))
	);
</script>

{#if !many}
	<MenuItem
		label={app.t.editComponent.replace('{name}', () => name)}
		disabled={editing}
		onclick={() => app.enterComponentEdit(stem, componentKey)}
	/>
	<MenuItem
		label={app.t.editComponentName}
		onclick={() => app.beginRenameComponent(stem, componentKey)}
	/>
	<MenuItem
		label={app.t.editComponentId}
		onclick={() => app.beginEditComponentKey(stem, componentKey)}
	/>
{/if}
<MenuSubmenu
	label={app.t.moveComponentTo}
	side="left"
	disabled={project.length + user.length === 0}
>
	{#each project as section (section)}
		<MenuItem
			label={section || app.t.projectLibrary}
			onclick={() => app.moveComponents(items, 'project', section)}
		/>
	{/each}
	{#if project.length > 0 && user.length > 0}
		<MenuSeparator />
	{/if}
	{#each user as lib (lib.stem)}
		<MenuItem label={lib.title} onclick={() => app.moveComponents(items, lib.stem, '')} />
	{/each}
</MenuSubmenu>
{#if !many}
	<MenuSeparator />
	<MenuItem
		label={app.t.deleteComponent}
		onclick={() => app.requestDeleteComponent(stem, componentKey)}
	/>
{/if}
