import { clamp } from '../lib/num';
import { releaseFocus } from '../lib/focus';
import type { AppSession } from './appSession.svelte';
import type { PrimitiveDefaults } from './engineTypes';

/** Largest pitches, in LU. */
export const GRID_MAX = 40;
export const SNAP_MAX = 20;

export type SheetSettings = {
	grid: number;
	grid_y: number;
	snap: number;
	snap_y: number;
	show_grid: boolean;
	snap_enable: boolean;
};

export type DrawingDefaults = {
	hide_component_origin: boolean;
	defaults: PrimitiveDefaults;
};

/** The sheets of the project, and the one or two panes that show them. */
export class Sheets {
	/** Share of the width that the first pane takes. */
	splitRatio = $state(0.5);
	/** Pane to fit as soon as its canvas has a size. */
	paneToFit: number | null = null;

	constructor(
		private readonly app: AppSession,
		splitRatio = 0.5
	) {
		this.splitRatio = splitRatio;
	}

	resizePanes(ratio: number) {
		this.splitRatio = clamp(ratio, 0.2, 0.8);
		this.app.schedulePersist();
	}

	toggleSplit = () => {
		const { editing_component, split } = this.app.status;
		if (editing_component) return;
		this.paneToFit = split ? null : 1;
		this.app.engine?.mutate((wasm) => wasm.set_split(!split));
	};

	/** Menus, shortcuts and the status bar refer to the sheet of the pane in focus. */
	focusPane(pane: number) {
		if (this.app.status.active_pane === pane) return;
		// Leaving a field confirms its text, while the sheet it belongs to is still the active one.
		releaseFocus();
		this.app.engine?.mutate((wasm) => wasm.focus_pane(pane));
	}

	show(pane: number, index: number) {
		this.app.engine?.mutate((wasm) => {
			wasm.focus_pane(pane);
			wasm.set_pane_sheet(pane, index);
		});
	}

	add(pane: number) {
		this.app.engine?.mutate((wasm) => wasm.add_sheet_on(pane));
	}

	duplicate(pane: number, index: number) {
		this.app.engine?.mutate((wasm) => wasm.duplicate_sheet_on(pane, index));
	}

	rename(index: number, name: string) {
		this.app.engine?.mutate((wasm) => wasm.rename_sheet(index, name));
	}

	move(from: number, to: number) {
		this.app.engine?.mutate((wasm) => wasm.reorder_sheets(from, to));
	}

	askToDelete(index: number) {
		const { engine, dialogs, t } = this.app;
		const remove = () => engine?.mutate((wasm) => wasm.delete_sheet(index));
		if (engine?.query((wasm) => wasm.sheet_is_empty(index))) {
			remove();
			return;
		}
		dialogs.confirm({
			title: t.deleteSheetTitle,
			body: t.deleteSheetBody,
			action: t.delete,
			danger: true,
			onConfirm: remove
		});
	}

	openSettings(pane: number, index: number) {
		this.show(pane, index);
		this.app.dialogs.open({ kind: 'sheetSettings' });
	}

	applySettings(settings: SheetSettings) {
		this.app.engine?.mutate((wasm) => wasm.apply_sheet_settings(JSON.stringify(settings)));
	}

	applyDrawingDefaults(defaults: DrawingDefaults) {
		this.app.engine?.mutate((wasm) => wasm.apply_drawing_defaults(JSON.stringify(defaults)));
	}

	setGrid(x: number, y: number) {
		this.app.engine?.mutate((wasm) => wasm.set_grid(x, y));
	}

	setSnap(x: number, y: number) {
		this.app.engine?.mutate((wasm) => wasm.set_snap(x, y));
	}

	setShowGrid = (on: boolean) => {
		this.app.engine?.mutate((wasm) => wasm.set_show_grid(on));
	};

	setSnapEnable = (on: boolean) => {
		this.app.engine?.mutate((wasm) => wasm.set_snap_enable(on));
	};
}
