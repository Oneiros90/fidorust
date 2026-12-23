/** JSON of the wasm module. */

import type { Rgba } from '../lib/color';

export const DEFAULT_FONT = 'Courier Prime';

export type ShapeDefaults = {
	/** Hundredths of LU. */
	stroke_hundredths: number;
	filled: boolean;
};

export type PadStyle = 'Oval' | 'Rectangular' | 'RoundedRect';

/** What new primitives look like. */
export type PrimitiveDefaults = {
	line_stroke_hundredths: number;
	bezier_stroke_hundredths: number;
	rect: ShapeDefaults;
	board: ShapeDefaults;
	ellipse: ShapeDefaults;
	poly: ShapeDefaults;
	text: { sy: number; sx: number; style: number; font: string };
	track_width: number;
	pad: { dx: number; dy: number; hole: number; style: PadStyle };
};

/** One value for each pane. */
type Panes<T> = [T, T];

export type Status = {
	tool: string;
	layer: number;
	/** Pointer. */
	x: number;
	y: number;
	xmm: number;
	ymm: number;
	zoom: number;
	pan_x: number;
	pan_y: number;
	/** Primitives on the sheet, and how many are selected. */
	n: number;
	selected: number;
	can_undo: boolean;
	can_redo: boolean;
	title: string;
	snap: number;
	snap_y: number;
	grid: number;
	grid_y: number;
	snap_enable: boolean;
	show_grid: boolean;
	hide_component_origin: boolean;
	defaults: PrimitiveDefaults;
	/** Component about to be placed. */
	pending_component: string | null;
	duplicate_drag: boolean;
	hover_op: string | null;
	can_rename: boolean;
	can_split_component: boolean;
	can_edit_component: boolean;
	selected_library_stem: string | null;
	selected_library_key: string | null;
	selected_library_name: string | null;
	select_same_kind: string | null;
	select_same_name: string | null;
	can_common_node: boolean;
	common_node_on: boolean;
	common_node_names: string[];
	common_node_count: number;
	editing_component: string | null;
	editing_component_name: string | null;
	editing_component_dirty: boolean;
	/** Changes when the libraries do. */
	libs_rev: number;
	split: boolean;
	active_pane: number;
	pane_sheets: Panes<number>;
	pane_zoom: Panes<number>;
	pane_pan_x: Panes<number>;
	pane_pan_y: Panes<number>;
	/** Whether there is something under the pointer. */
	pane_hover_hit: Panes<boolean>;
	/** Names. */
	sheets: string[];
};

export type Layer = {
	name: string;
	color: Rgba;
	show: boolean;
};

export type LibraryComponent = {
	key: string;
	name: string;
};

/** A component definition: the library it is in, and its key there. */
export type LibraryRef = { stem: string; key: string };

export type LibraryEntry = {
	stem: string;
	title: string;
	kind: 'builtin' | 'project' | 'local';
	writable: boolean;
	/** In the project library these are its sections, and components outside them have no name. */
	categories: { name: string; components: LibraryComponent[] }[];
};

/** Component drawn under the pointer while it is dragged, in LU. The pointer is at `(ox, oy)`. */
export type ComponentCursor = {
	svg: string;
	ox: number;
	oy: number;
	w: number;
	h: number;
};

const SHAPE_DEFAULTS: ShapeDefaults = { stroke_hundredths: 25, filled: false };

/** Until the engine is ready. */
export const INITIAL_STATUS: Status = {
	tool: 'select',
	layer: 0,
	x: 0,
	y: 0,
	xmm: 0,
	ymm: 0,
	zoom: 4,
	pan_x: 40,
	pan_y: 40,
	n: 0,
	selected: 0,
	can_undo: false,
	can_redo: false,
	title: '',
	snap: 5,
	snap_y: 5,
	grid: 5,
	grid_y: 5,
	snap_enable: true,
	show_grid: true,
	hide_component_origin: true,
	defaults: {
		line_stroke_hundredths: 25,
		bezier_stroke_hundredths: 25,
		rect: SHAPE_DEFAULTS,
		board: SHAPE_DEFAULTS,
		ellipse: SHAPE_DEFAULTS,
		poly: SHAPE_DEFAULTS,
		text: { sy: 4, sx: 3, style: 0, font: DEFAULT_FONT },
		track_width: 4,
		pad: { dx: 18, dy: 18, hole: 8, style: 'Oval' }
	},
	pending_component: null,
	duplicate_drag: false,
	hover_op: null,
	can_rename: false,
	can_split_component: false,
	can_edit_component: false,
	selected_library_stem: null,
	selected_library_key: null,
	selected_library_name: null,
	select_same_kind: null,
	select_same_name: null,
	can_common_node: false,
	common_node_on: false,
	common_node_names: [],
	common_node_count: 0,
	editing_component: null,
	editing_component_name: null,
	editing_component_dirty: false,
	libs_rev: -1,
	split: false,
	active_pane: 0,
	pane_sheets: [0, 0],
	pane_zoom: [4, 4],
	pane_pan_x: [40, 40],
	pane_pan_y: [40, 40],
	pane_hover_hit: [false, false],
	sheets: ['Foglio 1']
};
