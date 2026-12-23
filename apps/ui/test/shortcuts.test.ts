import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { AppSession } from '../src/app/appSession.svelte';
import { pressesButton, runShortcut } from '../src/app/shortcuts';
import { INITIAL_STATUS, type Status } from '../src/app/engineTypes';

class Element {
	constructor(private readonly tag: string) {}
	closest(selector: string) {
		return selector.split(', ').includes(this.tag) ? this : null;
	}
}
Object.assign(globalThis, { Element });

/** Presses a key, like `mod+shift+a`. Returns the commands it has run, `null` without a shortcut. */
function press(keys: string, status: Partial<Status> = {}, more: object = {}): string[] | null {
	const run: string[] = [];
	const commands = (name: string) =>
		new Proxy({}, { get: (_, command) => () => run.push(`${name}.${String(command)}`) });
	const app = {
		status: { ...INITIAL_STATUS, ...status },
		edit: commands('edit'),
		files: commands('files'),
		library: { focused: null, selection: [], editSelectedOnSheet: () => run.push('library.edit') },
		pro: { available: false },
		ui: { menuOpen: false },
		releaseComponent: () => run.push('release'),
		...more
	};
	const parts = keys.split('+');
	const event = {
		key: parts.at(-1)!,
		ctrlKey: parts.includes('mod'),
		metaKey: false,
		altKey: parts.includes('alt'),
		shiftKey: parts.includes('shift'),
		target: null,
		...more
	};
	const found = runShortcut(app as unknown as AppSession, event as unknown as KeyboardEvent);
	return found ? run : null;
}

test('files and clipboard', () => {
	assert.deepEqual(press('mod+s'), ['files.save']);
	assert.deepEqual(press('mod+shift+S'), ['files.save']);
	assert.deepEqual(press('mod+c'), ['edit.copy']);
	assert.equal(press('s'), null, 'of the engine');
	assert.equal(press('mod+alt+s'), null);
});

test('commands that need a selection leave the key when there is none', () => {
	assert.equal(press('mod+d'), null);
	assert.deepEqual(press('mod+d', { selected: 1 }), ['edit.duplicate']);
	assert.equal(press('alt+Enter'), null);
	assert.deepEqual(press('alt+Enter', { selected: 1, can_rename: true }), ['edit.openProperties']);
	assert.equal(press('f10', { selected: 1 }), null, 'only with Pro');
});

test('some keys are taken even when they do nothing', () => {
	assert.deepEqual(press('mod+shift+a'), []);
	assert.deepEqual(press('mod+shift+a', { select_same_kind: 'line' }), ['edit.selectSame']);
	assert.deepEqual(press('mod+shift+m'), []);
	assert.deepEqual(press('mod+shift+m', { can_edit_component: true }), ['library.edit']);
});

test('Enter names what is selected, unless it presses a button or is held', () => {
	const status = { can_rename: true };
	assert.deepEqual(press('Enter', status), ['edit.renameSelected']);
	assert.deepEqual(press('Enter', status, { repeat: true }), []);
	assert.equal(press('Enter', status, { target: new Element('button') }), null);
	assert.equal(press('Enter', status, { ui: { menuOpen: true } }), null);
	const event = { target: new Element('input') } as unknown as KeyboardEvent;
	assert.equal(pressesButton(event), false);
});

test('Escape puts down the component being placed', () => {
	assert.equal(press('Escape'), null);
	assert.deepEqual(press('Escape', { tool: 'component' }), ['release']);
});
