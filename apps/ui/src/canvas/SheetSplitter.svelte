<!-- Between the two panes: dragging it changes their width. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';

	const app = getAppSession();

	function onpointerdown(e: PointerEvent & { currentTarget: HTMLElement }) {
		e.preventDefault();
		e.currentTarget.setPointerCapture(e.pointerId);
	}

	function onpointermove(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
		const { left, width } = e.currentTarget.parentElement!.getBoundingClientRect();
		app.sheets.resizePanes((e.clientX - left) / width);
	}
</script>

<div
	role="separator"
	aria-orientation="vertical"
	aria-label={app.t.dualSheet}
	{onpointerdown}
	{onpointermove}
></div>

<style>
	div {
		flex: 0 0 6px;
		cursor: col-resize;
		background: var(--border);
	}
	div:hover {
		background: var(--accent);
	}
</style>
