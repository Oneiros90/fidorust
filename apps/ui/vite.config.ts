import path from 'node:path';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';
import { licenseHash, proEnabled, proInterface, proRoot } from './vite/pro';
import { wasmPack } from './vite/wasmPack';

const repo = path.resolve(import.meta.dirname, '../..');
const crates = path.resolve(repo, 'crates');
const proCrates = path.resolve(proRoot, 'crates');

/** Set by Tauri to test on another device. */
const host = process.env.TAURI_DEV_HOST;

process.env.VITE_PRO_LICENSE_HASH = licenseHash();

export default defineConfig({
	plugins: [
		svelte(),
		proInterface(),
		wasmPack({
			crate: proEnabled
				? path.resolve(proCrates, 'fidorust-pro-wasm')
				: path.resolve(crates, 'fidorust-wasm'),
			outDir: path.resolve(import.meta.dirname, 'src/wasm'),
			sources: proEnabled ? [crates, proCrates] : [crates]
		})
	],
	clearScreen: false,
	envPrefix: ['VITE_', 'TAURI_ENV_*'],
	server: {
		port: 5173,
		strictPort: true,
		host: host || false,
		fs: { allow: proEnabled ? [repo, proRoot] : [repo] },
		hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
		watch: { ignored: ['**/src-tauri/**', '**/target/**'] }
	},
	build: { target: 'esnext' }
});
