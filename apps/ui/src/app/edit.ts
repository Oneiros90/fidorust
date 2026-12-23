import { looksLikeFcd } from '../lib/shareCodec';
import { parsePropForm, type PropPatch } from '../lib/propForm';
import type { TextEdit } from '../canvas/textEdit';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import type { AppSession } from './appSession.svelte';
import type { ToolId } from './tools';

/** Tools and commands for the sheet in focus. */
export class Edit {
	constructor(private readonly app: AppSession) {}

	readonly #command = (run: (wasm: WasmApp) => void) => () => this.app.engine?.mutate(run);

	undo = this.#command((wasm) => wasm.undo());
	redo = this.#command((wasm) => wasm.redo());
	rotate = this.#command((wasm) => wasm.rotate());
	mirror = this.#command((wasm) => wasm.mirror());
	duplicate = this.#command((wasm) => wasm.duplicate_selection());
	delete = this.#command((wasm) => wasm.key('Delete', false));
	selectAll = this.#command((wasm) => wasm.key('a', true));
	selectSame = this.#command((wasm) => wasm.select_same());
	invertSelection = this.#command((wasm) => wasm.invert_selection());
	splitComponents = this.#command((wasm) => wasm.split_selected_components());
	toggleCommonNode = this.#command((wasm) => wasm.toggle_common_nodes());
	fit = this.#command((wasm) => wasm.fit());

	setTool = (tool: ToolId) => {
		const { engine, library, t } = this.app;
		engine?.query((wasm) => wasm.set_tool(tool));
		library.release();
		const text = tool === 'text' && prompt(t.textPrompt, 'TEXT');
		if (text) engine?.query((wasm) => wasm.set_pending_text(text));
		engine?.update();
	};

	copy = async () => {
		const fcd = this.app.engine?.query((wasm) => wasm.clipboard_fcd());
		if (fcd !== undefined) await navigator.clipboard.writeText(fcd);
	};

	cut = async () => {
		await this.copy();
		this.delete();
	};

	paste = async () => {
		const text = await navigator.clipboard.readText();
		if (!looksLikeFcd(text)) return;
		const pasted = this.app.engine?.mutate((wasm) => wasm.paste_selection(text));
		if (pasted === false) this.app.library.warnAboutNesting();
	};

	/** Edit the label of what is selected, creating it when there is none. */
	renameSelected = () => {
		const { engine, ui, status } = this.app;
		if (!engine || ui.textEdit) return;
		const edit: TextEdit | null = JSON.parse(engine.mutate((wasm) => wasm.begin_label_edit()));
		if (edit) ui.textEdit = { ...edit, pane: status.active_pane };
	};

	openProperties = () => {
		const { engine, dialogs, status } = this.app;
		if (!engine || status.selected === 0) return;
		const fields = parsePropForm(engine.query((wasm) => wasm.selection_props_form_json()));
		dialogs.open({ kind: 'properties', fields });
	};

	applyProperties(patch: PropPatch) {
		this.app.engine?.mutate((wasm) => wasm.apply_selection_props(JSON.stringify(patch)));
	}

	openAutoroute = () => {
		if (this.app.status.selected > 0) this.app.dialogs.open({ kind: 'autoroute' });
	};
}
