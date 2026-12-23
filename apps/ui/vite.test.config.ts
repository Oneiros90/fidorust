import { createHash } from 'node:crypto';
import { readdirSync } from 'node:fs';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

const sha256 = (text: string) => createHash('sha256').update(text).digest('hex');
const tests = readdirSync('test').filter((name) => name.endsWith('.test.ts'));

/** The tests are built like the app, then run by Node. */
export default defineConfig({
	plugins: [svelte()],
	publicDir: false,
	envDir: false,
	define: { 'import.meta.env.VITE_PRO_LICENSE_HASH': JSON.stringify(sha256('test license')) },
	build: {
		ssr: true,
		outDir: 'dist-test',
		emptyOutDir: true,
		sourcemap: 'inline',
		rollupOptions: { input: tests.map((name) => `test/${name}`) }
	}
});
