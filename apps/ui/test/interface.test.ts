import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { layerName } from '../src/app/layers';
import { hasDefaults, TOOL_GROUPS, TOOL_LABELS, TOOLS_WITH_DEFAULTS } from '../src/app/tools';
import type { LibraryEntry } from '../src/app/engineTypes';
import {
	isNewerVersion,
	LATEST_RELEASE_URL,
	NEW_ISSUE_URL,
	parseRelease
} from '../src/desktop/updates';
import { commonNodeActionLabel, en, it, joinList, selectSameLabel } from '../src/i18n';
import { parsePropForm, parsePropValue, toPatch, type PropFormField } from '../src/lib/propForm';
import { fullName, sameComponent, searchComponents, sortComponents } from '../src/library/catalog';
import { besideButton, keepInside } from '../src/menus/placement';
import { safeTriangle } from '../src/menus/safeTriangle';
import { PURCHASE_URL } from '../src/pro/license';
import capabilities from '../src-tauri/capabilities/default.json';

test('translations have the same placeholders', () => {
	assert.deepEqual(Object.keys(it).sort(), Object.keys(en).sort());
	const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
	for (const key of Object.keys(en) as (keyof typeof en)[]) {
		assert.deepEqual(placeholders(it[key]), placeholders(en[key]), key);
	}
});

test('lists of names', () => {
	assert.equal(joinList([], 'and', true), '');
	assert.equal(joinList(['A'], 'and', true), 'A');
	assert.equal(joinList(['A', 'B'], 'and', true), 'A and B');
	assert.equal(joinList(['A', 'B', 'C'], 'and', true), 'A, B, and C');
	assert.equal(joinList(['A', 'B', 'C'], 'e', false), 'A, B e C');
});

test('menu items that say what they act on', () => {
	assert.equal(commonNodeActionLabel(en, [], 0, false), en.commonNode);
	assert.equal(commonNodeActionLabel(en, [], 0, true), en.separateNode);
	assert.ok(commonNodeActionLabel(en, ['VCC', 'GND'], 2, false).includes('VCC and GND'));
	assert.ok(commonNodeActionLabel(en, ['A', 'B', 'C', 'D'], 7, true).includes('7'));
	assert.equal(selectSameLabel(it, 'line', null), it.selectSameLine);
	assert.ok(selectSameLabel(it, 'component', 'Resistor').includes('Resistor'));
	assert.equal(selectSameLabel(it, null, null), it.selectSameNone);
});

test('the names of the standard layers are translated', () => {
	assert.equal(layerName('Schematic', 0, it), it.layerSchematic);
	assert.equal(layerName('', 1, en), en.layerPcbCopper);
	assert.equal(layerName('Mine', 1, en), 'Mine');
	assert.equal(layerName('Layer 6', 5, it), it.layerGeneric.replace('{n}', '6'));
	assert.equal(layerName('Layer 5', 5, it), 'Layer 5');
});

test('every tool is in a group', () => {
	assert.deepEqual(TOOL_GROUPS.flat().sort(), Object.keys(TOOL_LABELS).sort());
	assert.ok(TOOLS_WITH_DEFAULTS.every((tool) => tool in TOOL_LABELS && hasDefaults(tool)));
	assert.equal(hasDefaults('pan'), false);
});

const VIEW = { width: 1000, height: 800 };
const MENU = { width: 200, height: 300 };

test('menus stay inside the window', () => {
	assert.deepEqual(keepInside({ left: 50, top: 60 }, MENU, VIEW), { left: 50, top: 60 });
	assert.deepEqual(keepInside({ left: 990, top: -5 }, MENU, VIEW), { left: 792, top: 8 });
	const large = keepInside({ left: 50, top: 60 }, { width: 2000, height: 2000 }, VIEW);
	assert.deepEqual(large, { left: 8, top: 8 });
});

test('menus open on the other side when only there they fit', () => {
	const button = (left: number, top: number) => ({ left, top, right: left + 50, bottom: top + 20 });
	const open = (left: number, top: number, side: 'left' | 'right' | 'below') =>
		besideButton(button(left, top), MENU, VIEW, side);
	assert.deepEqual(open(100, 100, 'below'), { left: 100, top: 120 });
	assert.deepEqual(open(100, 700, 'below'), { left: 100, top: 400 });
	assert.deepEqual(open(300, 100, 'right'), { left: 350, top: 100 });
	assert.deepEqual(open(900, 100, 'right'), { left: 700, top: 100 });
	assert.deepEqual(open(300, 100, 'left'), { left: 100, top: 100 });
	assert.deepEqual(open(100, 100, 'left'), { left: 150, top: 100 });
});

test('the way to a submenu is safe on the side where it is', () => {
	const menu = { left: 300, top: 100, right: 500, bottom: 400 };
	const from = (x: number, y: number) => safeTriangle({ x, y }, menu);
	assert.equal(from(200, 110), 'polygon(200px 110px, 300px 100px, 300px 400px)');
	assert.equal(from(600, 110), 'polygon(600px 110px, 500px 100px, 500px 400px)');
	assert.equal(from(400, 50), null, 'it is right below');
});

test('only later versions are updates', () => {
	const newer = ['0.5.1', 'v0.6.0', '1.0.0', '0.10.0'];
	assert.ok(newer.every((version) => isNewerVersion(version, '0.5.0')));
	const older = ['0.5.0', '0.4.9', 'v0.5', 'nightly', ''];
	assert.ok(older.every((version) => !isNewerVersion(version, '0.5.0')));
});

test('releases are only those of the project', () => {
	const url = 'https://github.com/Oneiros90/fidorust/releases/tag/v1.0.0';
	assert.deepEqual(parseRelease({ tag_name: '1.0.0', html_url: url }), { tag: 'v1.0.0', url });
	const other = url.replace('Oneiros90', 'someone');
	assert.equal(parseRelease({ tag_name: 'v1.0.0', html_url: other }), null);
	assert.equal(parseRelease({ tag_name: 'v1.0.0' }), null);
});

test('the desktop app may open every page that the interface links to', () => {
	const files = readdirSync('src', { recursive: true, encoding: 'utf8' });
	const sources = files.filter((name) => /\.(ts|svelte)$/.test(name));
	const links = sources.flatMap((name) =>
		Array.from(
			readFileSync(`src/${name}`, 'utf8').matchAll(/(?:href="|\burl: ')(https:[^"']+)/g),
			([, url]) => url
		)
	);
	assert.ok(links.length > 5);
	const allowed = capabilities.permissions.flatMap((permission) =>
		typeof permission === 'object' ? permission.allow.map(({ url }) => url) : []
	);
	const release = 'https://github.com/Oneiros90/fidorust/releases/tag/v1.0.0';
	for (const link of [...links, LATEST_RELEASE_URL, NEW_ISSUE_URL, PURCHASE_URL, release]) {
		const { href } = new URL(link);
		const accepts = (url: string) =>
			url.endsWith('*') ? href.startsWith(url.slice(0, -1)) : href === url;
		assert.ok(allowed.some(accepts), href);
	}
});

const LIBRARIES: LibraryEntry[] = [
	{
		stem: 'stdlib',
		title: 'Standard',
		kind: 'builtin',
		writable: false,
		categories: [
			{
				name: 'Passive',
				components: [
					{ key: '080', name: 'Resistor 10' },
					{ key: '081', name: 'resistor 2' }
				]
			}
		]
	},
	{
		stem: 'project',
		title: 'project',
		kind: 'project',
		writable: true,
		categories: [{ name: '', components: [{ key: 'C1', name: 'Relay' }] }]
	}
];

test('names of components', () => {
	assert.equal(fullName({ stem: 'stdlib', key: '080' }), '080');
	assert.equal(fullName({ stem: 'pcb', key: 'T1' }), 'pcb.T1');
	assert.ok(sameComponent({ stem: 'a', key: 'b' }, { stem: 'a', key: 'b' }));
	assert.ok(!sameComponent({ stem: 'a', key: 'b' }, { stem: 'a', key: 'c' }));
	const names = sortComponents(LIBRARIES[0].categories[0].components).map(({ name }) => name);
	assert.deepEqual(names, ['resistor 2', 'Resistor 10']);
});

test('components are searched by name, key, category and library', () => {
	const titleOf = ({ stem }: LibraryEntry) => (stem === 'project' ? 'Progetto' : 'Standard');
	const search = (text: string) =>
		searchComponents(LIBRARIES, text, titleOf).map(({ key, origin }) => `${key} ${origin}`);
	const resistors = ['081 Standard / Passive', '080 Standard / Passive'];
	assert.deepEqual(search(' RESIST '), resistors);
	assert.deepEqual(search('passive'), resistors);
	assert.deepEqual(search('c1'), ['C1 Progetto']);
	assert.deepEqual(search('progetto'), ['C1 Progetto']);
	assert.deepEqual(search('nothing'), []);
});

const FIELDS: PropFormField[] = [
	{ id: 'name', kind: { kind: 'string' }, value: 'R1' },
	{ id: 'useComponentLayers', kind: { kind: 'bool' }, value: null },
	{ id: 'layer', kind: { kind: 'layer' }, value: 2 },
	{ id: 'sizeX', kind: { kind: 'int', min: 1, max: 100 }, value: 5 },
	{ id: 'filled', kind: { kind: 'bool' }, value: false }
];

test('the form of the properties is read', () => {
	const json = JSON.stringify([
		{ id: 'filled', kind: { kind: 'bool' }, value: { state: 'same', value: false } },
		{ id: 'layer', kind: { kind: 'layer' }, value: { state: 'mixed' } }
	]);
	assert.deepEqual(
		parsePropForm(json).map(({ value }) => value),
		[false, null]
	);
	assert.equal(parsePropValue({ kind: 'bool' }, 'true'), true);
	assert.equal(parsePropValue({ kind: 'layer' }, '3'), 3);
	assert.equal(parsePropValue({ kind: 'string' }, '3'), '3');
	assert.equal(parsePropValue({ kind: 'string' }, ''), null);
});

test('only properties with a value are changed', () => {
	const values = { name: 'X', layer: 2, sizeX: 1000, filled: false };
	assert.deepEqual(toPatch(FIELDS, values), { layer: 2, sizeX: 100, filled: false });
	const own = toPatch(FIELDS, { ...values, useComponentLayers: true });
	assert.deepEqual(own, { useComponentLayers: true, sizeX: 100, filled: false });
	assert.deepEqual(toPatch(FIELDS, {}), {});
});
