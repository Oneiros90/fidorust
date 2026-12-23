<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { hasDefaults, type ToolId } from '../app/tools';
	import MenuItem from '../menus/MenuItem.svelte';

	let { tool }: { tool: ToolId } = $props();

	const app = getAppSession();
</script>

<MenuItem label={app.t.selectTool} onclick={() => app.edit.setTool(tool)} />
{#if hasDefaults(tool)}
	<MenuItem
		label={app.t.editDefaultProperties}
		onclick={() => app.dialogs.open({ kind: 'projectSettings', section: tool })}
	/>
{/if}
