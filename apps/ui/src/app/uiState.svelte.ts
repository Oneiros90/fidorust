import type { TextEdit } from '../canvas/textEdit';
import type { ToolId } from './tools';

/** Below this width the right panel starts closed. */
const NARROW_SCREEN = '(max-width: 768px)';

export type ContextMenuTarget =
	| { kind: 'edit' }
	| { kind: 'layer'; index: number }
	| { kind: 'component'; stem: string; key: string }
	| { kind: 'library'; stem: string }
	| { kind: 'section'; name: string }
	| { kind: 'sheet'; pane: number; index: number }
	| { kind: 'tool'; tool: ToolId };

export type ContextMenuState = ContextMenuTarget & { x: number; y: number };

export type RenameTarget =
	| { kind: 'layer'; index: number }
	| { kind: 'sheet'; pane: number; index: number }
	| { kind: 'library'; stem: string }
	| { kind: 'section'; name: string }
	| { kind: 'component'; stem: string; key: string; field: 'name' | 'key' };

/** What is open, and where. */
export class UiState {
	/** Id of the open menu of the menu bar. */
	menu = $state<string | null>(null);
	contextMenu = $state.raw<ContextMenuState | null>(null);
	/** What has a text field in place of its name. */
	renaming = $state.raw<RenameTarget | null>(null);
	/** Text of the drawing being edited in place, and the pane it is on. */
	textEdit = $state.raw<(TextEdit & { pane: number }) | null>(null);
	rightTab = $state<'layers' | 'library'>('layers');
	rightCollapsed = $state(matchMedia(NARROW_SCREEN).matches);

	/** Whether a menu of any kind is open. */
	menuOpen = $derived(this.menu !== null || this.contextMenu !== null);

	closeMenus = () => {
		this.menu = null;
		this.contextMenu = null;
	};

	openContextMenu(at: { clientX: number; clientY: number }, target: ContextMenuTarget) {
		this.menu = null;
		this.renaming = null;
		this.contextMenu = { ...target, x: at.clientX, y: at.clientY };
	}

	rename(target: RenameTarget) {
		this.contextMenu = null;
		this.renaming = target;
	}

	showLibrary() {
		this.rightCollapsed = false;
		this.rightTab = 'library';
	}
}
