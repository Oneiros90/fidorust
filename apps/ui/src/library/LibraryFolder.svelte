<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import type { LibraryComponent } from '../app/engineTypes';
	import { flattenLibrary, libraryCatKey, sortComponents } from './libraryList';
	import { focusAndSelectDeferred } from '../lib/focus';
	import LibraryItem from './LibraryItem.svelte';

	const app = getAppSession();
	const project = $derived(app.libs.find((l) => l.kind === 'project') ?? null);
	const sections = $derived(project?.categories.filter((c) => c.name) ?? []);
	const loose = $derived(project?.categories.find((c) => !c.name)?.components ?? []);
	const user = $derived(app.libs.filter((l) => l.kind === 'local'));
	const builtin = $derived(app.libs.filter((l) => l.kind === 'builtin'));
	let skipRenameCommit = false;

	function endRename() {
		app.editingLibraryTitle = null;
		app.ui.editingSection = null;
	}

	function commitRename(name: string, rename: (name: string) => void) {
		if (skipRenameCommit) {
			skipRenameCommit = false;
			endRename();
			return;
		}
		rename(name);
	}

	function cancelRename() {
		skipRenameCommit = true;
		endRename();
	}

	function isDropTarget(stem: string, section: string) {
		const target = app.ui.libraryDropTarget;
		return target?.stem === stem && target.section === section;
	}

	function onFolderContextMenu(e: MouseEvent, stem: string) {
		e.preventDefault();
		e.stopPropagation();
		app.openLibraryContextMenu(e.clientX, e.clientY, stem);
	}

	function stopToggle(e: Event) {
		e.preventDefault();
		e.stopPropagation();
	}

	function stopBubble(e: Event) {
		e.stopPropagation();
	}

	function setGroupOpen(id: 'project' | 'user' | 'builtin', e: Event) {
		app.expandedLibGroups = {
			...app.expandedLibGroups,
			[id]: (e.currentTarget as HTMLDetailsElement).open
		};
	}
</script>

{#snippet items(stem: string, writable: boolean, components: LibraryComponent[])}
	{#each components as item (`${stem}:${item.key}`)}
		<LibraryItem
			engine={app.engine}
			{stem}
			componentKey={item.key}
			label={item.name}
			{writable}
			theme={app.theme}
		/>
	{/each}
{/snippet}

{#snippet folderTitle(title: string, editing: boolean, rename: (name: string) => void)}
	{#if editing}
		<input
			class="rename"
			value={title}
			{@attach focusAndSelectDeferred}
			onmousedown={stopBubble}
			onclick={stopBubble}
			onblur={(e) => commitRename(e.currentTarget.value, rename)}
			onkeydown={(e) => {
				if (e.key === 'Enter') {
					e.preventDefault();
					e.currentTarget.blur();
				} else if (e.key === 'Escape') {
					e.preventDefault();
					cancelRename();
				}
			}}
		/>
	{:else}
		<span class="title">{title}</span>
	{/if}
{/snippet}

{#snippet plusIcon()}
	<svg viewBox="0 0 16 16" aria-hidden="true">
		<path
			d="M8 3v10M3 8h10"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			stroke-linecap="round"
			stroke-linejoin="round"
		/>
	</svg>
{/snippet}

{#snippet exportBtn(stem: string, inSummary: boolean)}
	<button
		type="button"
		class="icon"
		title={app.t.exportLibrary}
		aria-label={app.t.exportLibrary}
		onmousedown={inSummary ? stopToggle : undefined}
		onclick={(e) => {
			if (inSummary) stopToggle(e);
			app.exportLibrary(stem);
		}}
	>
		<svg viewBox="0 0 16 16" aria-hidden="true">
			<path
				d="M8 2v8M5 8l3 3 3-3M3 13h10"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
			/>
		</svg>
	</button>
{/snippet}

{#snippet deleteBtn(label: string, onDelete: () => void)}
	<button
		type="button"
		class="icon danger"
		title={label}
		aria-label={label}
		onmousedown={stopToggle}
		onclick={(e) => {
			stopToggle(e);
			onDelete();
		}}
	>
		<svg viewBox="0 0 16 16" aria-hidden="true">
			<path
				d="M3 5h10M6 5V3.5h4V5M5.5 5v8h5V5"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
			/>
		</svg>
	</button>
{/snippet}

<div class="folders">
	<details
		class={['group', { drop: isDropTarget('project', '') }]}
		data-drop-stem="project"
		open={app.expandedLibGroups.project}
		ontoggle={(e) => setGroupOpen('project', e)}
	>
		<summary
			class="group-head"
			title={app.t.projectLibraryHint}
			oncontextmenu={(e) => onFolderContextMenu(e, 'project')}
		>
			<h2 class="group-title">{app.t.projectLibrary}</h2>
			<span class="group-actions">
				<button
					type="button"
					class="icon"
					title={app.t.createSection}
					aria-label={app.t.createSection}
					onmousedown={stopToggle}
					onclick={(e) => {
						stopToggle(e);
						app.createSection();
					}}
				>
					{@render plusIcon()}
				</button>
				{@render exportBtn('project', true)}
				{@render deleteBtn(app.t.deleteLibrary, () => app.requestDeleteLibrary('project'))}
			</span>
		</summary>
		<div class="group-body">
			{#each sections as section (section.name)}
				{@const catKey = libraryCatKey('project', section.name)}
				<details
					class={['node', { drop: isDropTarget('project', section.name) }]}
					data-drop-stem="project"
					data-drop-section={section.name}
					open={app.expandedLibCats[catKey] ?? false}
					ontoggle={(e) => {
						app.expandedLibCats = {
							...app.expandedLibCats,
							[catKey]: (e.currentTarget as HTMLDetailsElement).open
						};
					}}
				>
					<summary
						class="node-label folder"
						oncontextmenu={(e) => {
							e.preventDefault();
							e.stopPropagation();
							app.openSectionContextMenu(e.clientX, e.clientY, section.name);
						}}
					>
						{@render folderTitle(section.name, app.ui.editingSection === section.name, (name) =>
							app.renameSection(section.name, name)
						)}
						<span class="lib-actions">
							{@render deleteBtn(app.t.deleteSectionHint, () => app.deleteSection(section.name))}
						</span>
					</summary>
					<div class="kids">
						{@render items('project', true, sortComponents(section.components))}
						{#if section.components.length === 0}
							<p class="empty">{app.t.emptySection}</p>
						{/if}
					</div>
				</details>
			{/each}
			{@render items('project', true, sortComponents(loose))}
		</div>
	</details>
	<details
		class="group"
		open={app.expandedLibGroups.user}
		ontoggle={(e) => setGroupOpen('user', e)}
	>
		<summary class="group-head" title={app.t.userLibrariesHint}>
			<h2 class="group-title">{app.t.userLibraries}</h2>
			<span class="group-actions">
				<button
					type="button"
					class="icon"
					title={app.t.createLibrary}
					aria-label={app.t.createLibrary}
					onmousedown={stopToggle}
					onclick={(e) => {
						stopToggle(e);
						app.createUserLibrary();
					}}
				>
					{@render plusIcon()}
				</button>
				<button
					type="button"
					class="icon"
					title={app.t.importLibrary}
					aria-label={app.t.importLibrary}
					onmousedown={stopToggle}
					onclick={(e) => {
						stopToggle(e);
						app.importLibrary();
					}}
				>
					<svg viewBox="0 0 16 16" aria-hidden="true">
						<path
							d="M8 14V6M5 9l3-3 3 3M3 3h10"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							stroke-linecap="round"
							stroke-linejoin="round"
						/>
					</svg>
				</button>
			</span>
		</summary>
		<div class="group-body">
			{#each user as lib (lib.stem)}
				<details
					class={['node', { drop: isDropTarget(lib.stem, '') }]}
					data-drop-stem={lib.stem}
					open={app.expandedUserLibs[lib.stem] ?? false}
					ontoggle={(e) => {
						app.expandedUserLibs = {
							...app.expandedUserLibs,
							[lib.stem]: (e.currentTarget as HTMLDetailsElement).open
						};
					}}
				>
					<summary
						class="node-label folder"
						oncontextmenu={(e) => onFolderContextMenu(e, lib.stem)}
					>
						{@render folderTitle(lib.title, app.editingLibraryTitle === lib.stem, (name) =>
							app.renameLibrary(lib.stem, name)
						)}
						<span class="lib-actions">
							{@render exportBtn(lib.stem, true)}
							{@render deleteBtn(app.t.deleteLibrary, () => app.requestDeleteLibrary(lib.stem))}
						</span>
					</summary>
					<div class="kids">
						{@render items(lib.stem, true, flattenLibrary(lib))}
					</div>
				</details>
			{/each}
		</div>
	</details>
	<details
		class="group"
		open={app.expandedLibGroups.builtin}
		ontoggle={(e) => setGroupOpen('builtin', e)}
	>
		<summary class="group-head" title={app.t.builtinLibrariesHint}>
			<h2 class="group-title">{app.t.builtinLibraries}</h2>
		</summary>
		<div class="group-body">
			{#each builtin as lib (lib.stem)}
				<details
					class="node"
					open={app.expandedUserLibs[lib.stem] ?? false}
					ontoggle={(e) => {
						app.expandedUserLibs = {
							...app.expandedUserLibs,
							[lib.stem]: (e.currentTarget as HTMLDetailsElement).open
						};
					}}
				>
					<summary class="node-label">{lib.title}</summary>
					<div class="kids">
						{#each lib.categories as cat (`${lib.stem}:${cat.name}`)}
							<details
								class="node"
								open={app.expandedLibCats[libraryCatKey(lib.stem, cat.name)] ?? false}
								ontoggle={(e) => {
									app.expandedLibCats = {
										...app.expandedLibCats,
										[libraryCatKey(lib.stem, cat.name)]: (e.currentTarget as HTMLDetailsElement)
											.open
									};
								}}
							>
								<summary class="node-label">{cat.name}</summary>
								<div class="kids">
									{@render items(lib.stem, false, sortComponents(cat.components))}
								</div>
							</details>
						{/each}
					</div>
				</details>
			{/each}
		</div>
	</details>
</div>

<style>
	.folders {
		display: flex;
		flex-direction: column;
	}
	.group + .group {
		margin-top: 16px;
	}
	.group-head {
		display: flex;
		align-items: center;
		gap: 6px;
		margin: 0 6px 8px;
		padding: 0 0 6px;
		border-bottom: 1px solid var(--border);
		cursor: pointer;
		list-style: none;
	}
	.group:not(:open) > .group-head {
		margin-bottom: 0;
	}
	.group-head::-webkit-details-marker {
		display: none;
	}
	.group-head::marker {
		content: none;
	}
	.group-head::before {
		content: '';
		width: 0;
		height: 0;
		border-style: solid;
		border-width: 4px 0 4px 6px;
		border-color: transparent transparent transparent var(--fg-muted);
		flex-shrink: 0;
		transform: rotate(0deg);
		transition: transform 0.12s ease;
	}
	.group:open > .group-head::before {
		transform: rotate(90deg);
	}
	.group-head:hover::before {
		border-color: transparent transparent transparent var(--fg);
	}
	.group-title {
		margin: 0;
		padding: 0;
		border: none;
		font: inherit;
		font-size: 13px;
		font-weight: 700;
		line-height: 1.3;
		color: var(--fg);
		min-width: 0;
		flex: 1;
	}
	.group-actions {
		display: flex;
		align-items: center;
		margin-left: auto;
		flex-shrink: 0;
	}
	.group-body {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}
	.node {
		margin: 0;
	}
	.drop {
		border-radius: 4px;
		outline: 1px dashed var(--accent);
		background: color-mix(in srgb, var(--accent) 12%, transparent);
	}
	.node-label {
		display: flex;
		align-items: center;
		gap: 6px;
		position: relative;
		min-height: 24px;
		font: inherit;
		font-size: 12px;
		line-height: 1.35;
		color: inherit;
		cursor: pointer;
		padding: 4px 6px;
		border-radius: 4px;
		list-style: none;
		box-sizing: border-box;
	}
	.node-label.folder {
		padding-right: 52px;
	}
	.node-label::-webkit-details-marker {
		display: none;
	}
	.node-label::marker {
		content: none;
	}
	.node-label::before {
		content: '';
		width: 0;
		height: 0;
		border-style: solid;
		border-width: 4px 0 4px 6px;
		border-color: transparent transparent transparent var(--fg-muted);
		flex-shrink: 0;
		transform: rotate(0deg);
		transition: transform 0.12s ease;
	}
	.node:open > .node-label::before {
		transform: rotate(90deg);
	}
	.node-label:hover {
		background: var(--bg-menu);
	}
	.title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.rename {
		flex: 1;
		min-width: 0;
		padding: 1px 4px;
		font: inherit;
		font-size: 12px;
	}
	.lib-actions {
		display: flex;
		align-items: center;
		position: absolute;
		right: 4px;
		top: 50%;
		transform: translateY(-50%);
		flex-shrink: 0;
		opacity: 0.55;
	}
	.node-label:hover .lib-actions,
	.lib-actions:focus-within {
		opacity: 1;
	}
	.icon {
		width: 22px;
		height: 22px;
		padding: 0;
		display: grid;
		place-items: center;
		background: transparent;
		border-color: transparent;
		color: var(--fg-muted);
	}
	.icon svg {
		width: 14px;
		height: 14px;
		display: block;
	}
	.icon:hover:not(:disabled) {
		color: var(--fg);
	}
	.icon.danger:hover:not(:disabled) {
		color: var(--danger);
		border-color: var(--danger);
	}
	.kids {
		display: flex;
		flex-direction: column;
		gap: 1px;
		padding-inline-start: 14px;
		margin-inline-start: 7px;
		border-inline-start: 1px solid var(--border);
	}
	.empty {
		margin: 4px 6px;
		font-size: 12px;
		color: var(--fg-muted);
	}
</style>
