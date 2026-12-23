import type { Dict } from '../i18n';
import type { Rgba } from '../lib/color';
import type { AppSession } from './appSession.svelte';

/** The first layers have a standard use, and these names in the languages of FidoCAD programs. */
const STANDARD_LAYERS = [
	{ label: 'layerSchematic', names: ['', 'Schematic', 'Schema', 'Circuit', 'Circuito'] },
	{ label: 'layerPcbCopper', names: ['', 'PCB copper side', 'PCB lato rame', 'Bottom copper'] },
	{
		label: 'layerPcbComponent',
		names: ['', 'PCB component side', 'PCB lato componenti', 'Top copper']
	},
	{ label: 'layerSilkscreen', names: ['', 'Silkscreen', 'Serigrafie'] }
] as const satisfies { label: keyof Dict; names: string[] }[];

/** Name to show for a layer: the standard ones are translated. */
export function layerName(stored: string, index: number, t: Dict): string {
	if (index < STANDARD_LAYERS.length) {
		const { label, names } = STANDARD_LAYERS[index];
		return (names as readonly string[]).includes(stored) ? t[label] : stored;
	}
	const generic = stored === '' || stored === `Layer ${index + 1}`;
	return generic ? t.layerGeneric.replace('{n}', String(index + 1)) : stored;
}

export class Layers {
	constructor(private readonly app: AppSession) {}

	get list() {
		return this.app.engine?.layers ?? [];
	}

	nameOf(index: number): string {
		return layerName(this.list[index]?.name ?? '', index, this.app.t);
	}

	/** Where the objects of a layer can be moved. */
	others(index: number): { index: number; name: string }[] {
		const layers = this.list.map((_, i) => ({ index: i, name: this.nameOf(i) }));
		return layers.filter((layer) => layer.index !== index);
	}

	select(index: number) {
		this.app.engine?.mutate((wasm) => wasm.set_layer(index));
	}

	add = () => {
		this.app.engine?.mutate((wasm) => wasm.add_layer());
	};

	rename(index: number, name: string) {
		// The translation of a name does not replace it.
		if (name.trim() === this.nameOf(index)) return;
		this.app.engine?.mutate((wasm) => wasm.set_layer_name(index, name.trim()));
	}

	setColor(index: number, [r, g, b, a]: Rgba) {
		this.app.engine?.mutate((wasm) => wasm.set_layer_color(index, r, g, b, a));
	}

	setShow(index: number, show: boolean) {
		this.app.engine?.mutate((wasm) => wasm.set_layer_show(index, show));
	}

	move(from: number, to: number) {
		this.app.engine?.mutate((wasm) => wasm.reorder_layer(from, to));
	}

	/** Delete a layer, and what is on it when there is no layer to move it to. */
	delete(index: number, moveTo?: number) {
		this.app.ui.renaming = null;
		this.app.engine?.mutate((wasm) => wasm.delete_layer(index, moveTo));
	}

	askToDelete(index: number) {
		const objects = this.app.engine?.query((wasm) => wasm.layer_object_count(index));
		if (objects) this.app.dialogs.open({ kind: 'deleteLayer', index });
		else this.delete(index);
	}
}
