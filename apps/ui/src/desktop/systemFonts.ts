import { fromBase64 } from '../lib/bytes';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { tauri } from './tauri';

/** From the Local Font Access API, which only some browsers have. */
type LocalFont = { family: string; style: string; blob: () => Promise<Blob> };

const isRegular = ({ style }: LocalFont) => /^(regular|normal|book)$/i.test(style.trim());

/** Give the engine the monospace fonts of the system, which it only takes if they are. */
export async function registerSystemFonts(app: WasmApp) {
	try {
		if (!(await registerFromDesktop(app))) await registerFromBrowser(app);
	} catch (error) {
		// Refused by the user, for one. Texts are drawn with the bundled font.
		console.warn(error);
	}
}

/** Returns whether there were any. */
async function registerFromDesktop(app: WasmApp): Promise<boolean> {
	const api = await tauri();
	if (!api) return false;
	const fonts = await api.invoke<{ family: string; data: string }[]>('system_mono_fonts');
	// All of them, not just up to the first one taken.
	const taken = fonts.filter(({ family, data }) => app.register_font(family, fromBase64(data)));
	return taken.length > 0;
}

async function registerFromBrowser(app: WasmApp) {
	if (!('queryLocalFonts' in window)) return;
	const fonts = await (window.queryLocalFonts as () => Promise<LocalFont[]>)();
	const families = new Map<string, LocalFont>();
	for (const font of fonts) {
		const family = font.family.toLowerCase();
		const found = families.get(family);
		if (!found || (isRegular(font) && !isRegular(found))) families.set(family, font);
	}
	for (const font of families.values()) {
		try {
			const file = await font.blob();
			app.register_font(font.family, new Uint8Array(await file.arrayBuffer()));
		} catch {
			// The others may be readable.
		}
	}
}
