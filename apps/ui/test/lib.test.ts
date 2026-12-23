import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fromBase64, fromHex, toBase64, toHex } from '../src/lib/bytes';
import { rgbaCss } from '../src/lib/color';
import { isDrag } from '../src/lib/drag';
import { clamp, clampInt } from '../src/lib/num';
import { decodeProject, encodeProject, looksLikeFcd, shareUrl } from '../src/lib/shareCodec';
import { formatCm, formatLuAsMm, luToCm, ptToCm } from '../src/lib/units';

test('numbers are kept in their range', () => {
	assert.deepEqual(
		[-1, 5, 11].map((n) => clamp(n, 0, 10)),
		[0, 5, 10]
	);
	assert.equal(clampInt(2.5, 0, 10), 3);
	assert.equal(clampInt(NaN, 4, 10), 4);
	assert.equal(clampInt(Infinity, 4, 10), 4);
});

test('colors in CSS', () => {
	assert.equal(rgbaCss([1, 2, 3, 255]), 'rgb(1,2,3)');
	assert.equal(rgbaCss([1, 2, 3, 128]), 'rgba(1,2,3,0.502)');
	assert.equal(rgbaCss([1, 2, 3, 0]), 'rgba(1,2,3,0)');
});

test('bytes as text', () => {
	const bytes = Uint8Array.from({ length: 70_000 }, (_, i) => i % 251);
	assert.deepEqual(fromBase64(toBase64(bytes)), bytes);
	assert.equal(toBase64(Uint8Array.of(1, 2, 3)), 'AQID');
	assert.equal(toHex(Uint8Array.of(0, 10, 255)), '000aff');
	assert.deepEqual(fromHex('000aff'), Uint8Array.of(0, 10, 255));
	assert.deepEqual(fromHex(''), new Uint8Array());
});

test('lengths', () => {
	assert.equal(luToCm(200).toFixed(2), '2.54');
	assert.equal(ptToCm(72), 2.54);
	assert.equal(formatLuAsMm(10), '1.27 mm');
	assert.equal(formatLuAsMm(NaN), '— mm');
	assert.equal(formatCm(1, 2.345), '1.00 × 2.35 cm');
});

test('a press that moves is a drag', () => {
	const start = { clientX: 10, clientY: 10 };
	assert.equal(isDrag(start, { clientX: 13, clientY: 13 }), false);
	assert.equal(isDrag(start, { clientX: 13, clientY: 14 }), true);
});

test('a project in a link', async () => {
	const fcd = '[FIDOCAD]\nTY 10 10 4 3 0 0 0 * perché €\n' + 'LI 0 0 10 10\n'.repeat(500);
	const encoded = await encodeProject(fcd);
	assert.ok(encoded.length < 300);
	assert.equal(await decodeProject(encoded), fcd);
	await assert.rejects(decodeProject('AAAA'));

	const location = { origin: 'https://example.org', pathname: '/app/' };
	Object.assign(globalThis, { window: { location } });
	const url = new URL(shareUrl('a+b/c='));
	assert.equal(url.pathname, '/app/');
	assert.equal(url.searchParams.get('project'), 'a+b/c=');
});

test('text that can be pasted on a sheet', () => {
	for (const fcd of ['[FIDOCAD]', 'LI 0 0 1 1', 'MC 0 0 0 0 080']) assert.ok(looksLikeFcd(fcd));
	assert.equal(looksLikeFcd('Hello'), false);
});
