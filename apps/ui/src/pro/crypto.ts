import { gcm } from '@noble/ciphers/aes.js';
import { verifyAsync } from '@noble/ed25519';
import { unzipSync } from 'fflate';

const MAGIC = 'FIDOPRO1';
const AES_GCM = 1;
const NONCE_BYTES = 12;
const SIGNATURE_BYTES = 64;

export const PAYLOAD_FILES = [
	'fidorust_wasm.js',
	'fidorust_wasm_bg.wasm',
	'overlay.js',
	'manifest.json'
] as const;

/** Files of the Pro module. */
export type Payload = Record<(typeof PAYLOAD_FILES)[number], Uint8Array<ArrayBuffer>>;

/** The files of a payload, `null` when some are missing. */
export function toPayload(files: Partial<Record<string, Uint8Array>>): Payload | null {
	if (!PAYLOAD_FILES.every((name) => files[name])) return null;
	return Object.fromEntries(PAYLOAD_FILES.map((name) => [name, files[name]])) as Payload;
}

/**
 * Open a module: `magic, algorithm, version length, version, nonce, encrypted zip, signature`.
 * The signature is of all that precedes it.
 */
export async function decodeModule(
	module: Uint8Array,
	publicKey: Uint8Array,
	key: Uint8Array,
	expectedVersion: string
): Promise<Payload> {
	const signed = module.subarray(0, -SIGNATURE_BYTES);
	const signature = module.subarray(-SIGNATURE_BYTES);
	if (signature.length < SIGNATURE_BYTES || !(await verifyAsync(signature, signed, publicKey))) {
		throw new Error('invalid module signature');
	}

	let at = 0;
	const take = (count: number) => {
		if (at + count > signed.length) throw new Error('module truncated');
		return signed.subarray(at, (at += count));
	};
	const takeText = (count: number) => new TextDecoder().decode(take(count));

	if (takeText(MAGIC.length) !== MAGIC) throw new Error('not a module');
	const [algorithm, versionBytes] = take(2);
	if (algorithm !== AES_GCM) throw new Error(`unknown algorithm ${algorithm}`);
	const version = takeText(versionBytes);
	if (version !== expectedVersion) {
		throw new Error(`module version ${version}, not ${expectedVersion}`);
	}
	const nonce = take(NONCE_BYTES);
	const payload = toPayload(unzipSync(gcm(key, nonce).decrypt(signed.subarray(at))));
	if (!payload) throw new Error('module without some files');
	return payload;
}
