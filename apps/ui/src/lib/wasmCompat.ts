import type { Status } from '../app/engineTypes';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';

/** `ZOOM_MIN` / `ZOOM_MAX_WHEEL` of the core, for modules without `zoom_on`. */
const ZOOM_MIN = 0.4;
const ZOOM_MAX = 40;

function paneView(app: WasmApp, pane: number) {
	const s = JSON.parse(app.status_json()) as Partial<Status>;
	return {
		zoom: s.pane_zoom?.[pane] ?? s.zoom ?? 4,
		panX: s.pane_pan_x?.[pane] ?? s.pan_x ?? 0,
		panY: s.pane_pan_y?.[pane] ?? s.pan_y ?? 0
	};
}

/** Packed Pro WASM can lag the UI. Map dual-pane calls onto the last single-canvas API. */
export function ensureLegacyPaneApi(app: WasmApp): WasmApp {
	const a = app as WasmApp & Record<string, unknown>;
	const fill = <K extends keyof WasmApp>(name: K, fn: WasmApp[K]) => {
		if (typeof a[name] !== 'function') a[name] = fn as never;
	};

	fill('pointer_down_on', (_pane, x, y, shift, pan) => a.pointer_down(x, y, shift, pan));
	fill('pointer_move_on', (_pane, x, y) => a.pointer_move(x, y));
	fill('pointer_up_on', (_pane, x, y) => a.pointer_up(x, y));
	fill('pointer_right_on', (_pane, x, y) => a.pointer_right(x, y));
	fill('resize_pane', (_pane, w, h) => a.resize(w, h));
	fill('attach_pane_canvas', (_pane, canvas) => a.attach_canvas(canvas));
	fill('detach_pane_canvas', () => {});
	fill('focus_pane', (pane) => (a['hover_pane'] as ((pane: number) => void) | undefined)?.(pane));
	fill('fit_pane', () => a.fit());
	fill('fit_pane_keeping_active', (pane) => a.fit_pane(pane));
	fill('wheel_on', (_pane, x, y, delta) => a.wheel(x, y, delta));
	fill('zoom_on', (pane, x, y, factor) => {
		const v = paneView(a, pane);
		const zoom = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, v.zoom * factor));
		const k = zoom / v.zoom;
		a.set_pane_view(pane, zoom, x - (x - v.panX) * k, y - (y - v.panY) * k);
	});
	fill('pan_on', (pane, _x, _y, dx, dy) => {
		const v = paneView(a, pane);
		a.set_pane_view(pane, v.zoom, v.panX + dx, v.panY + dy);
	});
	fill('dblclick_on', (_pane, x, y) => a.dblclick(x, y));
	fill('world_to_screen_json_on', (_pane, wx, wy) => a.world_to_screen_json(wx, wy));
	fill('begin_marquee_on', (_pane, x, y, shift) => a.begin_marquee(x, y, shift));
	fill('prepare_context_menu_on', (_pane, x, y) => a.prepare_context_menu(x, y));
	fill('set_pane_view', (_pane, zoom, panX, panY) => a.set_view(zoom, panX, panY));
	fill('set_pane_sheet', () => {});
	fill('set_split', () => {});
	fill('begin_label_edit', () => 'null');
	fill('set_typed_text', () => false);
	fill('set_show_label_lines', () => false);
	fill('set_snap_bypass', () => false);
	fill('create_section', () => '');
	fill('rename_section', () => false);
	fill('delete_section', () => false);
	fill('move_components', () => '[]');
	fill('apply_sheet_settings', (json) => a.apply_project_settings(json));
	fill('add_sheet_on', () => (typeof a.add_sheet === 'function' ? a.add_sheet() : 0));
	if (typeof a['toggle_common_nodes'] !== 'function') {
		a['toggle_common_nodes'] = () => {};
	}
	return app;
}
