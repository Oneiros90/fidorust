import { RIGHT_PANEL_COLLAPSE_QUERY } from '../lib/constants';

export class UiState {
	menu = $state<string | null>(null);
	ctxMenu = $state<
		| { kind: 'edit'; x: number; y: number }
		| { kind: 'layer'; x: number; y: number; index: number }
		| { kind: 'libraryItem'; x: number; y: number; stem: string; key: string }
		| { kind: 'library'; x: number; y: number; stem: string }
		| { kind: 'sheet'; x: number; y: number; pane: number; index: number }
		| { kind: 'tool'; x: number; y: number; toolId: string }
		| null
	>(null);
	/** Name being edited in the tooltip. `wx`/`wy` is the world point the tooltip hangs from. */
	nameEdit = $state.raw<{ pane: number; name: string; wx: number; wy: number } | null>(null);
	/** Alt is held: every name on the sheets is shown. */
	showNames = $state(false);
	rightTab = $state<'layers' | 'library'>('layers');
	rightCollapsed = $state(
		typeof matchMedia === 'function' && matchMedia(RIGHT_PANEL_COLLAPSE_QUERY).matches
	);
	editingLayerName = $state<number | null>(null);
	editingSheetName = $state<{ pane: number; index: number } | null>(null);
	editingLibraryTitle = $state<string | null>(null);
	editingLibraryField = $state<{ stem: string; key: string; field: 'name' | 'key' } | null>(null);
	expandedUserLibs = $state<Record<string, boolean>>({ project: true });
	expandedLibGroups = $state<{ project: boolean; user: boolean; builtin: boolean }>({
		project: true,
		user: true,
		builtin: true
	});
	libraryFocus = $state<{ stem: string; key: string } | null>(null);
	expandedLibCats = $state<Record<string, boolean>>({});
	libraryReveal = $state(0);

	toggleMenu = (id: string) => {
		this.menu = this.menu === id ? null : id;
	};

	closeMenu = () => {
		this.menu = null;
	};
}
