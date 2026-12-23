import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { addRecentProject, loadRecentProjects } from '../src/app/recentProjects';
import {
	hasProjectSettings,
	loadSession,
	parseSession,
	saveSession
} from '../src/app/savedSession';
import { loadUserLibraries, saveUserLibraries } from '../src/app/userLibraries';
import { readStored, readStoredJson, writeStored } from '../src/lib/storage';
import { brokenStorage, fakeStorage } from './storage';

let stored: Map<string, string>;
beforeEach(() => (stored = fakeStorage()));

test('the app works without a storage', () => {
	brokenStorage();
	writeStored('a', '1');
	assert.equal(readStored('a'), null);
	assert.equal(readStoredJson('a'), null);
	assert.equal(loadSession(), null);
	assert.deepEqual(loadRecentProjects(), []);
	assert.equal(loadUserLibraries(), '[]');
});

test('entries of the storage', () => {
	writeStored('a', '{"b":1}');
	assert.deepEqual(readStoredJson('a'), { b: 1 });
	writeStored('a', 'not json');
	assert.equal(readStoredJson('a'), null);
	writeStored('a', null);
	assert.equal(stored.size, 0);
});

test('a session is read back', () => {
	const session = parseSession({
		fcd: '[FIDOCAD]\n',
		name: 'a.fcd',
		split: true,
		splitRatio: 0.3,
		theme: 'dark',
		locale: 'en',
		panes: [
			{ sheetIndex: 1, zoom: 2, panX: 3, panY: 4 },
			{ sheetIndex: 0, zoom: 5, panX: 6, panY: 7 }
		]
	})!;
	saveSession(session);
	assert.deepEqual(loadSession(), session);
	assert.equal(session.panes[1].zoom, 5);
	assert.equal(session.snapEnable, true);
});

test('fields that are missing or wrong get their default value', () => {
	const session = parseSession({
		fcd: '',
		theme: 'purple',
		locale: 3,
		layer: '2',
		splitRatio: 7,
		panes: [null, { zoom: 9, panX: 'x' }]
	})!;
	assert.equal(session.theme, 'light');
	assert.equal(session.locale, 'it');
	assert.equal(session.layer, 0);
	assert.equal(session.splitRatio, 0.8);
	assert.deepEqual(session.panes, [
		{ sheetIndex: 0, zoom: 4, panX: 40, panY: 40 },
		{ sheetIndex: 0, zoom: 9, panX: 40, panY: 40 }
	]);
	for (const bad of [null, 'text', [], { name: 'a' }]) assert.equal(parseSession(bad), null);
});

test('projects that say how they are shown', () => {
	assert.ok(hasProjectSettings('[FIDOCAD]\nPS 5 5 5 5 1 1 1\n'));
	assert.ok(hasProjectSettings('[FIDOCAD]\r\n  ps\r\n'));
	assert.equal(hasProjectSettings('[FIDOCAD]\nPSX 1\nTY 0 0 4 3 0 0 0 * PS 5\n'), false);
});

test('recent projects', () => {
	let list = loadRecentProjects();
	for (let i = 0; i < 12; i++) list = addRecentProject(list, `${i}.fcd`, `${i}`);
	assert.equal(list.length, 10);
	list = addRecentProject(list, '5.fcd', 'new');
	assert.equal(list.length, 10);
	assert.deepEqual([list[0].name, list[0].fcd], ['5.fcd', 'new']);
	assert.deepEqual(loadRecentProjects(), list);
	stored.set('fidorust.recent', '[{"name":1},null,{"name":"a","fcd":"b","at":3}]');
	assert.deepEqual(loadRecentProjects(), [{ name: 'a', fcd: 'b', at: 3 }]);
});

test('user libraries', () => {
	const library = { stem: 'a', title: 'A', fcl: '[A]' };
	saveUserLibraries(JSON.stringify([library, { stem: 'b' }, null]));
	assert.deepEqual(JSON.parse(loadUserLibraries()), [library]);
});

test('the single library of the first versions is moved', () => {
	stored.set('fidorust.localLibrary', '[X Y]');
	const libraries = loadUserLibraries();
	assert.deepEqual(JSON.parse(libraries), [
		{ stem: 'local', title: 'Local library', fcl: '[X Y]' }
	]);
	assert.deepEqual([...stored.keys()], ['fidorust.userLibraries']);
	assert.equal(loadUserLibraries(), libraries);
});
