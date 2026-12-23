<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import { DEFAULT_FONT } from '../app/engineTypes';
	import { TOOL_LABELS, TOOLS_WITH_DEFAULTS, type SettingsSection } from '../app/tools';
	import { clampInt } from '../lib/num';
	import { STYLE_BOLD, STYLE_ITALIC, STYLE_MIRRORED, STYLE_UNDERLINE } from '../lib/textStyle';
	import CheckField from './CheckField.svelte';
	import NumberField from './NumberField.svelte';
	import SettingsDialog from './SettingsDialog.svelte';

	let { section: firstSection }: { section: SettingsSection } = $props();

	const app = getAppSession();
	let section = $state(untrack(() => firstSection));

	const { hide_component_origin, defaults } = app.status;
	let hideOrigin = $state(hide_component_origin);
	const text = $state({ ...defaults.text });
	const pad = $state({ ...defaults.pad });
	let trackWidth = $state(defaults.track_width);
	/** LU. */
	const strokes = $state({
		line: defaults.line_stroke_hundredths / 100,
		bezier: defaults.bezier_stroke_hundredths / 100,
		rect: defaults.rect.stroke_hundredths / 100,
		ellipse: defaults.ellipse.stroke_hundredths / 100,
		poly: defaults.poly.stroke_hundredths / 100,
		'pcb-board': defaults.board.stroke_hundredths / 100
	});
	const filled = $state({
		rect: defaults.rect.filled,
		ellipse: defaults.ellipse.filled,
		poly: defaults.poly.filled,
		'pcb-board': defaults.board.filled
	});

	type Shape = keyof typeof filled;
	const isShape = (id: string): id is Shape => id in filled;

	const sections = $derived([
		{ id: 'general' as SettingsSection, label: app.t.sectionGeneral },
		...TOOLS_WITH_DEFAULTS.map((id, i) => ({
			id,
			label: app.t[TOOL_LABELS[id]],
			heading: i === 0 ? app.t.sectionDefaults : undefined
		}))
	]);

	const textStyles = $derived([
		{ bit: STYLE_BOLD, label: app.t.propBold },
		{ bit: STYLE_ITALIC, label: app.t.propItalic },
		{ bit: STYLE_MIRRORED, label: app.t.propMirrored },
		{ bit: STYLE_UNDERLINE, label: app.t.propUnderlined }
	]);

	function apply() {
		const size = (value: number, min = 1) => clampInt(value, min, 100);
		const stroke = (id: keyof typeof strokes) => clampInt(strokes[id] * 100, 1, 2000);
		const shape = (id: Shape) => ({ stroke_hundredths: stroke(id), filled: filled[id] });
		app.sheets.applyDrawingDefaults({
			hide_component_origin: hideOrigin,
			defaults: {
				line_stroke_hundredths: stroke('line'),
				bezier_stroke_hundredths: stroke('bezier'),
				rect: shape('rect'),
				ellipse: shape('ellipse'),
				poly: shape('poly'),
				board: shape('pcb-board'),
				text: {
					style: text.style,
					sy: size(text.sy),
					sx: size(text.sx),
					font: text.font.trim() || DEFAULT_FONT
				},
				track_width: size(trackWidth),
				pad: { style: pad.style, dx: size(pad.dx), dy: size(pad.dy), hole: size(pad.hole, 0) }
			}
		});
	}
</script>

<SettingsDialog title={app.t.projectSettings} {sections} bind:section onApply={apply}>
	{#if section === 'general'}
		<CheckField label={app.t.hideComponentOrigin} bind:checked={hideOrigin} />
	{:else if section === 'text'}
		<NumberField label={app.t.propFontHeight} min={1} max={100} bind:value={text.sy} />
		<NumberField label={app.t.propFontWidth} min={1} max={100} bind:value={text.sx} />
		<label>
			{app.t.propFontFace}
			<input type="text" bind:value={text.font} />
		</label>
		{#each textStyles as { bit, label } (bit)}
			<CheckField
				{label}
				bind:checked={
					() => (text.style & bit) !== 0,
					(on) => (text.style = on ? text.style | bit : text.style & ~bit)
				}
			/>
		{/each}
	{:else if section === 'pcb-track'}
		<NumberField label={app.t.propThickness} min={1} max={100} bind:value={trackWidth} />
	{:else if section === 'pcb-pad'}
		<NumberField label={app.t.propSizeX} min={1} max={100} bind:value={pad.dx} />
		<NumberField label={app.t.propSizeY} min={1} max={100} bind:value={pad.dy} />
		<NumberField label={app.t.propIntDiam} min={0} max={100} bind:value={pad.hole} />
		<label>
			{app.t.propPadStyle}
			<select bind:value={pad.style}>
				<option value="Oval">{app.t.padRound}</option>
				<option value="Rectangular">{app.t.padSquare}</option>
				<option value="RoundedRect">{app.t.padSquareRounded}</option>
			</select>
		</label>
	{:else}
		<NumberField
			label={app.t.propThickness}
			min={0.01}
			max={20}
			step={0.05}
			bind:value={strokes[section]}
		/>
		{#if isShape(section)}
			<CheckField label={app.t.propFilled} bind:checked={filled[section]} />
		{/if}
	{/if}
</SettingsDialog>

<style>
	label {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 13px;
		max-width: 280px;
	}
</style>
