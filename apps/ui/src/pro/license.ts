import { readStored, writeStored } from '../lib/storage';
import { isValidLicense } from './keys';

const KEY = 'fidorust.license';
/** Before the license in the storage. The first ones did not have it. */
const PREFIX = 'key:';

export const PURCHASE_URL = 'https://github.com/Oneiros90/fidorust';

/** The license activated, `null` without a valid one. */
export function readLicense(): string | null {
	const license = readStored(KEY)?.replace(/^key:/, '').trim() ?? null;
	return isValidLicense(license) ? license : null;
}

/** Returns whether it is valid. */
export function activateLicense(text: string): boolean {
	const license = text.trim();
	if (!isValidLicense(license)) return false;
	writeStored(KEY, PREFIX + license);
	return true;
}

export function deactivateLicense() {
	writeStored(KEY, null);
}
