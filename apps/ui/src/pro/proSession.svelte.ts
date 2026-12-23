import type { AppSession } from '../app/appSession.svelte';
import { loadWasm } from '../app/engine.svelte';
import type { App as WasmApp } from '../wasm/fidorust_wasm.js';
import { DEFAULT_ROUTE_OPTIONS } from './autoroute';
import { clearCachedModule, readCachedModule, writeCachedModule } from './cache';
import { downloadModule } from './download';
import type { ProPack } from './host';
import { instantiateEngine, instantiatePack } from './instantiate';
import { activateLicense, deactivateLicense, readLicense } from './license';

const hasProCommands = (wasm: WasmApp) => JSON.parse(wasm.capabilities_json()).pro === true;

/** The license, and the module it gives access to: an engine with more commands, and an overlay. */
export class ProSession {
	licensed = $state(readLicense() !== null);
	loading = $state(false);
	circuitOn = $state(false);
	/** Of the last autoroute, for the next one. */
	routeOptions = { ...DEFAULT_ROUTE_OPTIONS };
	#installed = $state(false);
	#overlayOpen = $state(false);
	#pack = $state.raw<ProPack | null>(null);
	/** The app has been built with Pro in it. */
	#embedded = false;

	/** Whether the menus show the Pro commands. */
	available = $derived(this.licensed || this.#installed);
	overlay = $derived(this.#overlayOpen ? this.#pack : null);

	constructor(private readonly app: AppSession) {}

	async load() {
		const { register } = await import('virtual:fidorust-pro');
		this.#pack = await register();
		this.#embedded = this.#pack !== null;
		if (this.#embedded) this.#installed = this.app.engine?.query(hasProCommands) ?? false;
		else if (this.licensed) await this.#install();
	}

	/** Returns whether the engine has the Pro commands. */
	async #install(): Promise<boolean> {
		if (this.#installed) return true;
		if (this.#embedded) {
			console.error('The engine is not the Pro one: build it with FIDORUST_PRO=1');
			return false;
		}
		const license = readLicense();
		if (!license || this.loading) return false;
		this.loading = true;
		try {
			let payload = await readCachedModule();
			if (!payload) {
				payload = await downloadModule(license);
				await writeCachedModule(payload);
			}
			const wasm = await instantiateEngine(payload);
			if (!hasProCommands(wasm)) throw new Error('the module has no Pro commands');
			this.#pack = await instantiatePack(payload);
			await this.app.replaceEngine(wasm);
			this.#installed = true;
			return true;
		} catch (error) {
			console.error(error);
			this.app.dialogs.showError(this.app.t.proLoadFailed);
			return false;
		} finally {
			this.loading = false;
		}
	}

	/** Returns whether `key` is valid. */
	activate(key: string): boolean {
		this.licensed = activateLicense(key);
		return this.licensed;
	}

	deactivate = async () => {
		this.#pack?.setCircuitChrome(false);
		this.circuitOn = false;
		this.#overlayOpen = false;
		deactivateLicense();
		this.licensed = false;
		await clearCachedModule();
		if (!this.#installed) return;
		await this.app.replaceEngine(await loadWasm());
		this.#installed = this.#embedded;
		if (!this.#embedded) this.#pack = null;
	};

	openOverlay = async () => {
		if (!this.licensed) this.#askForLicense(this.openOverlay);
		else if (await this.#install()) this.#overlayOpen = true;
	};

	mountOverlay = (target: HTMLElement) => {
		const { proActive, proActiveBody, proDeactivate, close } = this.app.t;
		return this.#pack?.mount(target, {
			t: { proActive, proActiveBody, proDeactivate, close },
			deactivate: this.deactivate,
			exit: () => (this.#overlayOpen = false)
		});
	};

	#askForLicense(onActivated: () => void) {
		this.app.dialogs.open({ kind: 'license', onActivated });
	}

	// Circuit view

	toggleCircuit = async () => {
		if (!this.licensed) {
			this.#askForLicense(async () => {
				await this.openOverlay();
				await this.toggleCircuit();
			});
			return;
		}
		if (!this.circuitOn && !(await this.#install())) return;
		const payload = JSON.stringify({ on: !this.circuitOn });
		const result = this.app.engine?.draw((wasm) => wasm.ext_command('circuit.set', payload));
		this.circuitOn = JSON.parse(result ?? '{}').on === true;
		this.#pack?.setCircuitChrome(this.circuitOn);
	};

	/** Keep the circuit view up to date with the project. */
	syncCircuit() {
		if (this.circuitOn) this.app.engine?.query((wasm) => wasm.ext_command('circuit.sync', '{}'));
	}
}
