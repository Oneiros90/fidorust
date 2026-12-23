<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import EditMenu from '../menus/EditMenu.svelte';
	import FileMenu from '../menus/FileMenu.svelte';
	import HelpMenu from '../menus/HelpMenu.svelte';
	import MenuDropdown from '../menus/MenuDropdown.svelte';
	import OptionsMenu from '../menus/OptionsMenu.svelte';
	import ViewMenu from '../menus/ViewMenu.svelte';
	import CircuitButton from './CircuitButton.svelte';

	const app = getAppSession();
</script>

<header>
	<img src="{import.meta.env.BASE_URL}favicon.svg" width="22" height="22" alt="" />
	<strong>{app.t.app}</strong>
	<MenuDropdown id="file" label={app.t.file}><FileMenu /></MenuDropdown>
	<MenuDropdown id="edit" label={app.t.edit}><EditMenu /></MenuDropdown>
	<MenuDropdown id="view" label={app.t.view}><ViewMenu /></MenuDropdown>
	<MenuDropdown id="options" label={app.t.options}><OptionsMenu /></MenuDropdown>
	<MenuDropdown id="help" label={app.t.help}><HelpMenu /></MenuDropdown>
	<CircuitButton />
</header>

<style>
	header {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 6px 10px;
		background: var(--bg-menu);
		border-bottom: 1px solid var(--border);
		z-index: var(--z-menubar);
	}
	img {
		flex-shrink: 0;
		margin-right: 2px;
	}
	strong {
		margin-right: 12px;
		letter-spacing: 0.04em;
		color: var(--accent);
	}
</style>
