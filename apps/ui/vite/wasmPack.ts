import { spawn } from 'node:child_process';
import path from 'node:path';
import type { Plugin, ViteDevServer } from 'vite';

type Options = {
	crate: string;
	outDir: string;
	/** Folders with the sources of the crate and of those it depends on. */
	sources: string[];
};

function isInside(dir: string, file: string): boolean {
	const relative = path.relative(dir, file);
	return relative !== '' && !relative.startsWith('..') && !path.isAbsolute(relative);
}

/** While developing, build the engine and reload the page when its sources change. */
export function wasmPack({ crate, outDir, sources }: Options): Plugin {
	const args = ['build', crate, '--target', 'web', '--out-dir', outDir];
	args.push('--out-name', 'fidorust_wasm', '--dev');

	const build = () =>
		new Promise<void>((resolve, reject) => {
			const child = spawn('wasm-pack', args, { stdio: 'inherit', shell: true });
			child.on('exit', (code) => {
				if (code === 0) resolve();
				else reject(new Error(`wasm-pack exited with ${code}`));
			});
		});

	let building = false;
	/** Something has changed since the build in progress has started. */
	let stale = false;
	const rebuild = async (server: ViteDevServer) => {
		stale = true;
		if (building) return;
		building = true;
		while (stale) {
			stale = false;
			try {
				await build();
				server.ws.send({ type: 'full-reload' });
			} catch (error) {
				console.error(error);
			}
		}
		building = false;
	};

	const isSource = (file: string) =>
		/(\.rs|Cargo\.toml)$/.test(file) &&
		!file.split(path.sep).includes('target') &&
		sources.some((dir) => isInside(dir, file));

	return {
		name: 'wasm-pack',
		apply: 'serve',
		async configureServer(server) {
			await build();
			server.watcher.add(sources);
			server.watcher.on('change', (file) => {
				if (isSource(file)) void rebuild(server);
			});
		}
	};
}
