/// <reference types="svelte" />
/// <reference types="vite/client" />

interface ImportMetaEnv {
	/** SHA-256 of the license key, in hexadecimal. */
	readonly VITE_PRO_LICENSE_HASH?: string;
	/** Where the module of FidoRust Pro is downloaded from. */
	readonly VITE_PRO_MODULE_BASE?: string;
}

/** The interface of FidoRust Pro when the app is built with it, see `vite.config.ts`. */
declare module 'virtual:fidorust-pro' {
	export function register(): Promise<import('./pro/host').ProPack | null>;
}
