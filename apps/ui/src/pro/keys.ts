/**
 * What the public app needs to check a license and open the Pro module.
 *
 * The key that signs modules is not here. The one that encrypts them is, until licenses carry
 * their own: `unwrapModuleKey` is where it will come from.
 */

import { sha256 } from '@noble/hashes/sha2.js';
import { fromHex, toHex } from '../lib/bytes';

/** Ed25519. */
export const SIGNING_PUBLIC_KEY = fromHex(
	'67ca627b7d0dba81ed1c89cf0fee0182ebbaf808891aa06c4075b73f365df878'
);

/** AES-256. */
const MODULE_KEY = fromHex('a48d628971c6139e50d850a8cbb518cb31c2b61d0c0fbc1fdf47eb69b67f7c3d');

/** Whether `license` has the hash the app was built with. No license is valid without one. */
export function isValidLicense(license: string | null): license is string {
	const expected = import.meta.env.VITE_PRO_LICENSE_HASH?.trim().toLowerCase();
	return !!license && !!expected && toHex(sha256(new TextEncoder().encode(license))) === expected;
}

/** Key to decrypt the module with. */
export function unwrapModuleKey(license: string): Uint8Array {
	if (!isValidLicense(license)) throw new Error('invalid license');
	return MODULE_KEY;
}
