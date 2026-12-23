<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { TOOL_GROUPS, TOOL_LABELS } from '../app/tools';
	import ToolIcon from './ToolIcon.svelte';

	const app = getAppSession();
</script>

<nav aria-label={app.t.tools}>
	{#each TOOL_GROUPS as tools, i (i)}
		{#if i > 0}
			<hr />
		{/if}
		{#each tools as tool (tool)}
			{@const label = app.t[TOOL_LABELS[tool]]}
			<button
				type="button"
				title={label}
				aria-label={label}
				aria-pressed={app.status.tool === tool}
				onclick={() => app.edit.setTool(tool)}
				oncontextmenu={(e) => app.ui.openContextMenu(e, { kind: 'tool', tool })}
			>
				<ToolIcon name={tool} />
			</button>
		{/each}
	{/each}
</nav>

<style>
	nav {
		width: 56px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 8px 6px;
		background: var(--bg-panel);
		border-right: 1px solid var(--border);
		overflow: auto;
	}
	hr {
		width: 28px;
		border: none;
		border-top: 1px solid var(--border);
		margin: 6px 0;
	}
	button {
		width: 34px;
		height: 34px;
		padding: 0;
		display: grid;
		place-items: center;
	}
</style>
