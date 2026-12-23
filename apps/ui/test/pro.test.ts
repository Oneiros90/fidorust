import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { gcm } from '@noble/ciphers/aes.js';
import { getPublicKeyAsync, signAsync } from '@noble/ed25519';
import { zipSync } from 'fflate';
import { en } from '../src/i18n';
import { obstacle, warnings } from '../src/pro/autoroute';
import { decodeModule, PAYLOAD_FILES, toPayload } from '../src/pro/crypto';
import { isValidLicense, unwrapModuleKey } from '../src/pro/keys';
import { activateLicense, deactivateLicense, readLicense } from '../src/pro/license';
import { fakeStorage } from './storage';

/** `vite.test.config.ts` builds the tests with its hash. */
const LICENSE = 'test license';

let stored: Map<string, string>;
beforeEach(() => (stored = fakeStorage()));

test('only the license of the build is valid', () => {
	assert.ok(isValidLicense(LICENSE));
	for (const bad of [null, '', 'other', `${LICENSE} `]) assert.equal(isValidLicense(bad), false);
	assert.equal(unwrapModuleKey(LICENSE).length, 32);
	assert.throws(() => unwrapModuleKey('other'), /invalid license/);
});

test('a license is kept until it is given up', () => {
	assert.equal(readLicense(), null);
	assert.equal(activateLicense('other'), false);
	assert.equal(stored.size, 0);
	assert.equal(activateLicense(`  ${LICENSE}\n`), true);
	assert.equal(readLicense(), LICENSE);
	deactivateLicense();
	assert.equal(readLicense(), null);
	stored.set('fidorust.license', LICENSE);
	assert.equal(readLicense(), LICENSE, 'as the first versions wrote it');
});

const SECRET = new Uint8Array(32).fill(7);
const KEY = new Uint8Array(32).fill(9);
const FILES = Object.fromEntries(PAYLOAD_FILES.map((name, i) => [name, Uint8Array.of(i, i)]));

async function makeModule({ files = FILES, version = '1.2.3', magic = 'FIDOPRO1', algorithm = 1 }) {
	const nonce = new Uint8Array(12).fill(3);
	const text = (s: string) => new TextEncoder().encode(s);
	const signed = Uint8Array.from([
		...text(magic),
		algorithm,
		version.length,
		...text(version),
		...nonce,
		...gcm(KEY, nonce).encrypt(zipSync(files))
	]);
	return Uint8Array.from([...signed, ...(await signAsync(signed, SECRET))]);
}

const decode = async (module: Uint8Array, key = KEY) =>
	decodeModule(module, await getPublicKeyAsync(SECRET), key, '1.2.3');

test('a module is opened', async () => {
	assert.deepEqual({ ...(await decode(await makeModule({}))) }, FILES);
});

test('modules that are not what they should be are refused', async () => {
	const { 'overlay.js': _, ...incomplete } = FILES;
	const cases: [RegExp, Uint8Array][] = [
		[/not a module/, await makeModule({ magic: 'FIDOPRO2' })],
		[/unknown algorithm/, await makeModule({ algorithm: 2 })],
		[/module version 1.2.4/, await makeModule({ version: '1.2.4' })],
		[/without some files/, await makeModule({ files: incomplete })],
		[/invalid module signature/, new Uint8Array(10)]
	];
	for (const [error, module] of cases) await assert.rejects(decode(module), error);

	const changed = await makeModule({});
	changed[30] ^= 1;
	await assert.rejects(decode(changed), /invalid module signature/);
	await assert.rejects(decode(await makeModule({}), new Uint8Array(32)));
	assert.equal(toPayload(incomplete), null);
});

test('what the router says before starting', () => {
	assert.equal(obstacle({ can: true }, en), '');
	assert.equal(obstacle({ can: false, reason: 'no_nets' }, en), en.autorouteNoNets);
	assert.equal(obstacle({ can: false, reason: 'no_match' }, en), en.autorouteNoMatch);
	assert.equal(obstacle({ can: false }, en), en.autorouteNone);

	assert.deepEqual(warnings({ can: true, unmatched: [] }, en), []);
	const many = Array.from({ length: 13 }, (_, i) => `R${i}`);
	const [padless, anonymous] = warnings({ can: true, padless: many, anonymous: 2 }, en);
	assert.ok(padless.includes('R11…') && !padless.includes('R12'));
	assert.ok(anonymous.includes('2'));
	const [odd] = warnings({ can: true, unmatched: ['$&'] }, en);
	assert.ok(odd.includes('$&'));
});
