<script lang="ts">
	import { getAppSession } from '../app/appContext';

	let { text }: { text: string | null } = $props();

	const app = getAppSession();
	let copied = $state(false);

	async function copy() {
		await navigator.clipboard.writeText(text ?? '');
		copied = true;
	}
</script>

<button type="button" class="primary" disabled={!text} onclick={copy}>
	{copied ? app.t.copied : app.t.copyLink}
</button>
