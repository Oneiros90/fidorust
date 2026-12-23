/** The private repository of the Pro module, when it is next to this one. */

import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import type { Plugin } from 'vite';

export const proRoot = path.resolve(import.meta.dirname, '../../../../fidorust-pro');

/** Whether to build Pro in the app, instead of loading it as a module. */
export const proEnabled = process.env.FIDORUST_PRO === '1';

const ID = 'virtual:fidorust-pro';
const RESOLVED_ID = `\0${ID}`;

/** Makes `virtual:fidorust-pro` give the interface of Pro, or `null` in the public app. */
export function proInterface(): Plugin {
	const register = path.resolve(proRoot, 'ui/src/register.ts').replaceAll('\\', '/');
	return {
		name: 'fidorust-pro',
		resolveId: (id) => (id === ID ? RESOLVED_ID : undefined),
		load(id) {
			if (id !== RESOLVED_ID) return;
			return proEnabled
				? `export { register } from ${JSON.stringify(register)};`
				: 'export const register = async () => null;';
		}
	};
}

/**
 * SHA-256 of the license: from the environment or, on the computer that has it, from the license
 * itself. It is empty when there is none.
 */
export function licenseHash(): string {
	const given = process.env.VITE_PRO_LICENSE_HASH?.trim().toLowerCase() ?? '';
	if (/^[0-9a-f]{64}$/.test(given)) return given;
	const file = path.join(proRoot, '.keys/license.passphrase');
	const license = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split(/\r?\n/)[0].trim() : '';
	return license && createHash('sha256').update(license).digest('hex');
}
