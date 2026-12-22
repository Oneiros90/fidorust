import type { TextEdit } from './engineTypes';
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
	/** Text being edited in place, and the canvas it is on. */
	textEdit = $state.raw<(TextEdit & { pane: number }) | null>(null);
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
