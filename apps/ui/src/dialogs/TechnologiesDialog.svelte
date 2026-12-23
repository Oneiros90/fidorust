<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import Modal from './Modal.svelte';

	const app = getAppSession();

	const technologies = $derived([
		{ name: 'Rust', url: 'https://www.rust-lang.org/', role: app.t.techRust },
		{ name: 'Tauri', url: 'https://v2.tauri.app/', role: app.t.techTauri },
		{ name: 'Svelte', url: 'https://svelte.dev/', role: app.t.techSvelte },
		{
			name: 'svelte-awesome-color-picker',
			url: 'https://github.com/Ennoriel/svelte-awesome-color-picker',
			role: app.t.techColorPicker
		}
	]);
</script>

<Modal title={app.t.technologies} maxWidth="480px">
	<ul>
		{#each technologies as { name, url, role } (url)}
			<li>
				<a href={url} target="_blank" rel="noopener noreferrer">{name}</a>
				<span>{role}</span>
			</li>
		{/each}
	</ul>
	<button type="button" onclick={app.dialogs.close}>{app.t.close}</button>
</Modal>

<style>
	ul {
		margin: 0 0 16px;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 10px;
		line-height: 1.4;
	}
	li {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	a {
		color: var(--accent);
		font-weight: 650;
	}
	span {
		color: var(--fg-muted);
		font-size: 12px;
	}
</style>
