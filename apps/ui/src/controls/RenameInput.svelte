<!-- Field in place of a name: Enter or leaving it confirms, Escape does not. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { focusAndSelectSoon } from '../lib/focus';

	let { name, onRename }: { name: string; onRename: (name: string) => void } = $props();

	const { ui } = getAppSession();
	let closed = false;

	function close(newName?: string) {
		// The field also loses the focus when it is removed.
		if (closed) return;
		closed = true;
		// Read it now: the property may go away with the field.
		const rename = onRename;
		ui.renaming = null;
		if (newName !== undefined) rename(newName);
	}

	function onkeydown(e: KeyboardEvent & { currentTarget: HTMLInputElement }) {
		e.stopPropagation();
		if (e.key !== 'Enter' && e.key !== 'Escape') return;
		e.preventDefault();
		close(e.key === 'Enter' ? e.currentTarget.value : undefined);
	}

	/** What the name is on can be clicked and dragged. */
	const stop = (e: Event) => e.stopPropagation();
</script>

<input
	value={name}
	{@attach focusAndSelectSoon}
	{onkeydown}
	onblur={(e) => close(e.currentTarget.value)}
	onpointerdown={stop}
	onclick={stop}
	ondblclick={stop}
/>

<style>
	input {
		flex: 1;
		width: 100%;
		min-width: 0;
		padding: 1px 4px;
		font: inherit;
	}
</style>
