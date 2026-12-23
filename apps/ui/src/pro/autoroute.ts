import type { Engine } from '../app/engine.svelte';
import type { Dict } from '../i18n';

/** Longer lists of names end with an ellipsis. */
const MAX_NAMES = 12;

export type RouteOptions = {
	/** `null` for the default of the project. */
	width: number | null;
	clearance: number | null;
	vias: boolean;
	diagonal: boolean;
	replace: boolean;
};

export const DEFAULT_ROUTE_OPTIONS: RouteOptions = {
	width: null,
	clearance: null,
	vias: true,
	diagonal: false,
	replace: false
};

/** What the router would connect, and why it cannot when `can` is false. */
export type RoutePreview = {
	can: boolean;
	reason?: string;
	/** Index of the sheet the pins are read from. */
	sheet?: number;
	components?: number;
	pads?: number;
	nets?: number;
	/** Names of components that cannot be connected, for different reasons. */
	unmatched?: string[];
	padless?: string[];
	ambiguous?: string[];
	/** Components without a name. */
	anonymous?: number;
	widthDefault?: number;
	clearanceDefault?: number;
};

export type RouteResult = RoutePreview & { routed?: number; vias?: number; failed?: number };

/** Without a sheet, the engine picks the first one that is not being routed. */
export function previewRoutes(engine: Engine, sheet?: number): RoutePreview {
	const payload = JSON.stringify({ sheet });
	return JSON.parse(engine.query((wasm) => wasm.ext_command('router.preview', payload)));
}

export function applyRoutes(engine: Engine, sheet: number | undefined, options: RouteOptions) {
	const payload = JSON.stringify({ sheet, ...options });
	const result = engine.mutate((wasm) => wasm.ext_command('router.apply', payload));
	return JSON.parse(result) as RouteResult;
}

/** Why there is nothing to route, `''` when there is. */
export function obstacle(preview: RoutePreview, t: Dict): string {
	if (preview.can) return '';
	if (preview.reason === 'no_match') return t.autorouteNoMatch;
	if (preview.reason === 'no_nets') return t.autorouteNoNets;
	return t.autorouteNone;
}

export function warnings(preview: RoutePreview, t: Dict): string[] {
	const about = (text: string, names: string[] = []) => {
		const shown = names.slice(0, MAX_NAMES).join(', ');
		const list = names.length > MAX_NAMES ? `${shown}…` : shown;
		return names.length > 0 ? [text.replace('{names}', () => list)] : [];
	};
	const { unmatched, padless, ambiguous, anonymous } = preview;
	return [
		...about(t.autorouteUnmatched, unmatched),
		...about(t.autoroutePadless, padless),
		...about(t.autorouteAmbiguous, ambiguous),
		...(anonymous ? [t.autorouteAnonymous.replace('{count}', String(anonymous))] : [])
	];
}
