<!-- All the libraries, in folders. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { LibraryComponent } from '../app/engineTypes';
	import { PROJECT_LIBRARY, sortComponents } from './catalog';
	import ComponentItem from './ComponentItem.svelte';
	import Folder from './Folder.svelte';
	import FolderButton from './FolderButton.svelte';
	import { folderId } from './library.svelte';

	const app = getAppSession();
	const { files, library, ui } = app;

	const ofKind = (kind: string) => library.list.filter((entry) => entry.kind === kind);
	const project = $derived(ofKind('project').flatMap(({ categories }) => categories));
	const sections = $derived(project.filter(({ name }) => name));
	const outsideSections = $derived(project.find(({ name }) => !name)?.components ?? []);
	const renamedLibrary = $derived(ui.renaming?.kind === 'library' ? ui.renaming.stem : null);
	const renamedSection = $derived(ui.renaming?.kind === 'section' ? ui.renaming.name : null);
</script>

{#snippet items(stem: string, components: LibraryComponent[], writable: boolean)}
	{#each sortComponents(components) as component (component.key)}
		<ComponentItem {stem} {...component} {writable} />
	{/each}
{/snippet}

{#snippet exportButton(stem: string)}
	<FolderButton
		icon="export"
		label={app.t.exportLibrary}
		onclick={() => files.exportLibrary(stem)}
	/>
{/snippet}

{#snippet deleteButton(stem: string)}
	<FolderButton
		icon="delete"
		label={app.t.deleteLibrary}
		onclick={() => library.askToDeleteLibrary(stem)}
	/>
{/snippet}

<Folder
	id={folderId.group('project')}
	title={app.t.projectLibrary}
	hint={app.t.projectLibraryHint}
	group
	drop={{ stem: PROJECT_LIBRARY, section: '' }}
	oncontextmenu={(e) => ui.openContextMenu(e, { kind: 'library', stem: PROJECT_LIBRARY })}
>
	{#snippet actions()}
		<FolderButton icon="add" label={app.t.createSection} onclick={() => library.createSection()} />
		{@render exportButton(PROJECT_LIBRARY)}
		{@render deleteButton(PROJECT_LIBRARY)}
	{/snippet}
	{#each sections as { name, components } (name)}
		<Folder
			id={folderId.category(PROJECT_LIBRARY, name)}
			title={name}
			drop={{ stem: PROJECT_LIBRARY, section: name }}
			onRename={renamedSection === name
				? (newName) => library.renameSection(name, newName)
				: undefined}
			oncontextmenu={(e) => ui.openContextMenu(e, { kind: 'section', name })}
		>
			{#snippet actions()}
				<FolderButton
					icon="delete"
					label={app.t.deleteSectionHint}
					onclick={() => library.deleteSection(name)}
				/>
			{/snippet}
			{@render items(PROJECT_LIBRARY, components, true)}
			{#if components.length === 0}
				<p>{app.t.emptySection}</p>
			{/if}
		</Folder>
	{/each}
	{@render items(PROJECT_LIBRARY, outsideSections, true)}
</Folder>

<Folder
	id={folderId.group('local')}
	title={app.t.userLibraries}
	hint={app.t.userLibrariesHint}
	group
>
	{#snippet actions()}
		<FolderButton icon="add" label={app.t.createLibrary} onclick={() => library.createLibrary()} />
		<FolderButton icon="import" label={app.t.importLibrary} onclick={files.pickLibraries} />
	{/snippet}
	{#each ofKind('local') as { stem, title, categories } (stem)}
		<Folder
			id={folderId.library(stem)}
			{title}
			drop={{ stem, section: '' }}
			onRename={renamedLibrary === stem
				? (newTitle) => library.renameLibrary(stem, newTitle)
				: undefined}
			oncontextmenu={(e) => ui.openContextMenu(e, { kind: 'library', stem })}
		>
			{#snippet actions()}
				{@render exportButton(stem)}
				{@render deleteButton(stem)}
			{/snippet}
			{@render items(
				stem,
				categories.flatMap(({ components }) => components),
				true
			)}
		</Folder>
	{/each}
</Folder>

<Folder
	id={folderId.group('builtin')}
	title={app.t.builtinLibraries}
	hint={app.t.builtinLibrariesHint}
	group
>
	{#each ofKind('builtin') as { stem, title, categories } (stem)}
		<Folder id={folderId.library(stem)} {title}>
			{#each categories as { name, components } (name)}
				<Folder id={folderId.category(stem, name)} title={name}>
					{@render items(stem, components, false)}
				</Folder>
			{/each}
		</Folder>
	{/each}
</Folder>

<style>
	p {
		margin: 4px 6px;
		color: var(--fg-muted);
	}
</style>
