import { APP_VERSION } from '../desktop/updates';
import { tauri } from '../desktop/tauri';
import { fromBase64 } from '../lib/bytes';
import { decodeModule, type Payload } from './crypto';
import { SIGNING_PUBLIC_KEY, unwrapModuleKey } from './keys';

const DEFAULT_BASE = 'https://oneiros90.github.io/fidorust';

/** The module for this version of the app. */
function moduleUrl(): string {
	const base = import.meta.env.VITE_PRO_MODULE_BASE || DEFAULT_BASE;
	return `${base.replace(/\/$/, '')}/pro/${APP_VERSION}/fidorust-pro.dat`;
}

async function download(url: string): Promise<Uint8Array> {
	const api = await tauri();
	// The desktop app may not fetch from other sites.
	if (api) return fromBase64(await api.invoke<string>('fetch_pro_module', { url }));
	const response = await fetch(url);
	if (!response.ok) throw new Error(`HTTP ${response.status}`);
	return new Uint8Array(await response.arrayBuffer());
}

export async function downloadModule(license: string): Promise<Payload> {
	const key = unwrapModuleKey(license);
	return decodeModule(await download(moduleUrl()), SIGNING_PUBLIC_KEY, key, APP_VERSION);
}
