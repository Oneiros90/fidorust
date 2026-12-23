<!-- The square of a colour picker, in place of that of the library. -->
<script lang="ts">
	let {
		labelElement = $bindable(),
		hex,
		label,
		name,
		dir
	}: {
		labelElement: HTMLLabelElement | undefined;
		hex: string | null;
		label: string;
		name?: string;
		dir: 'ltr' | 'rtl';
	} = $props();

	/** The browser does not open its own picker. */
	const preventDefault = (e: MouseEvent) => e.preventDefault();
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<label bind:this={labelElement} onclick={preventDefault} onmousedown={preventDefault} {dir}>
	<input type="color" {name} value={hex ?? '#000000'} aria-haspopup="dialog" aria-label={label} />
	<span class="alpha"></span>
	<span class="color" style:background={hex}></span>
</label>

<style>
	label {
		position: relative;
		width: var(--input-size);
		height: var(--input-size);
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 6px;
		cursor: pointer;
		user-select: none;
	}
	input {
		position: absolute;
		inset: 0;
		margin: 0;
		padding: 0;
		border: none;
		width: 100%;
		height: 100%;
		opacity: 0;
		appearance: none;
		cursor: pointer;
	}
	span {
		position: absolute;
		inset: 0;
		border-radius: 6px;
		pointer-events: none;
	}
	.alpha {
		background: var(--alpha-grid-bg);
	}
	.color {
		border: 1px solid var(--border);
	}
	input:focus-visible ~ .color {
		outline: 2px solid var(--accent);
		outline-offset: -2px;
	}
</style>
