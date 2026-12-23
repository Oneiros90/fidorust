<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { APP_VERSION } from '../desktop/updates';
	import Modal from './Modal.svelte';

	const app = getAppSession();
</script>

<Modal maxWidth="460px">
	<!-- The logo is a component on a sheet, with its wires. -->
	<div class="sheet">
		<svg viewBox="0 0 460 140" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
			<path d="M-20 50H190M80 50V-20M-20 90H120V70H190" />
			<path d="M270 50H360V160M360 90H480M270 90H320V160" />
			<circle cx="80" cy="50" r="3.5" />
			<circle cx="360" cy="90" r="3.5" />
		</svg>
		<img src="{import.meta.env.BASE_URL}favicon.svg" width="80" height="80" alt="" />
	</div>
	<h2>FidoRust <span>v{APP_VERSION}</span></h2>
	<div class="text">{@html app.t.aboutContent}</div>
	<button type="button" class="primary" onclick={app.dialogs.close}>{app.t.close}</button>
</Modal>

<style>
	/* As wide as the dialog, over its padding. */
	.sheet {
		position: relative;
		display: grid;
		place-items: center;
		height: 140px;
		margin: -20px -20px 0;
		overflow: hidden;
		border-bottom: 1px solid var(--border);
		background: var(--canvas-bg);
	}
	.sheet::before {
		content: '';
		position: absolute;
		inset: 0;
		opacity: 0.5;
		background:
			linear-gradient(var(--border) 1px, transparent 1px) 0 10px / 20px 20px,
			linear-gradient(90deg, var(--border) 1px, transparent 1px) 50% 0 / 20px 20px;
	}
	svg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		fill: none;
		stroke: var(--accent);
		stroke-width: 2;
	}
	circle {
		fill: var(--accent);
		stroke: none;
	}
	img {
		position: relative;
	}
	h2 {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin: 20px 0 16px;
		font-size: 22px;
		font-weight: 650;
	}
	h2 span {
		padding: 2px 8px;
		border: 1px solid var(--border);
		border-radius: 999px;
		color: var(--fg-muted);
		font: 12px var(--mono);
	}
	.text {
		display: flex;
		flex-wrap: wrap;
		margin-bottom: 16px;
		line-height: 1.55;
		font-size: 13px;
		color: var(--fg-muted);
	}
	.text :global(p) {
		width: 100%;
		margin: 0 0 12px;
	}
	/* What it is, the thanks, then who made it and where on a line of their own. */
	.text :global(p:first-child) {
		margin-bottom: 16px;
		font-size: 14px;
		color: var(--fg);
	}
	.text :global(p:nth-last-child(-n + 2)) {
		width: auto;
		margin: 4px 0 0;
		padding-top: 12px;
		border-top: 1px solid var(--border);
	}
	.text :global(p:nth-last-child(2)) {
		flex: 1;
	}
	.text :global(b) {
		color: var(--fg);
	}
	.text :global(a) {
		color: var(--accent);
	}
	button {
		display: block;
		width: 100%;
		padding: 8px;
	}
</style>
