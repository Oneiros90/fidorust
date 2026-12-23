<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { APP_VERSION } from '../desktop/updates';
	import Modal from './Modal.svelte';

	const app = getAppSession();
</script>

<Modal>
	<div class="about">
		<img src="{import.meta.env.BASE_URL}favicon.svg" width="56" height="56" alt="" />
		<h2>FidoRust v{APP_VERSION}</h2>
		{@html app.t.aboutContent}
		<button type="button" onclick={app.dialogs.close}>{app.t.close}</button>
	</div>
</Modal>

<style>
	.about {
		text-align: center;
	}
	.about :global(p) {
		margin: 0 0 0.75rem;
		line-height: 1.45;
	}
	.about :global(a) {
		color: var(--accent);
	}
	img {
		display: block;
		margin: 0 auto 8px;
	}
</style>
