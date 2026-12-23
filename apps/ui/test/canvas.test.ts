import assert from 'node:assert/strict';
import { beforeEach, mock, test } from 'node:test';
import { canvasPoint, paneAt, pixelRatio } from '../src/canvas/coords';
import { textBox } from '../src/canvas/textEdit';
import { makeWheelReader } from '../src/canvas/trackpad';

Object.assign(globalThis, {
	WheelEvent: { DOM_DELTA_PIXEL: 0 },
	window: { devicePixelRatio: 2 }
});

const canvas = (left: number, top: number, width: number, height: number) => {
	const box = { left, top, right: left + width, bottom: top + height };
	return { getBoundingClientRect: () => box } as HTMLCanvasElement;
};

test('positions on the canvases', () => {
	const panes = [canvas(10, 20, 100, 100), canvas(120, 20, 100, 100)];
	assert.deepEqual(canvasPoint(panes[0], { clientX: 15, clientY: 30 }), { x: 10, y: 20 });
	assert.deepEqual(paneAt(panes, { clientX: 130, clientY: 25 }), { pane: 1, x: 20, y: 10 });
	assert.equal(paneAt(panes, { clientX: 115, clientY: 25 }), null);
	assert.equal(paneAt([null, null], { clientX: 0, clientY: 0 }), null);
	Object.assign(window, { devicePixelRatio: 3 });
	assert.equal(pixelRatio(), 2);
});

test('the field over a text', () => {
	const edit = { text: 'R1', wx: 10, wy: 20, sx: 3, sy: 4, angle: 90, style: 0 };
	const view = { zoom: 8, panX: 4, panY: -4 };
	const box = textBox(edit, view, 2);
	const transform = 'scaleX(1) rotate(-90deg)';
	assert.deepEqual(box, { x: 42, y: 78, cellWidth: 12, cellHeight: 16, transform });
	const small = textBox({ ...edit, sx: 1, sy: 1, style: 4 }, view, 2);
	assert.deepEqual([small.cellWidth, small.cellHeight], [6, 8]);
	assert.equal(small.transform, 'scaleX(-1) rotate(-90deg)', 'turned, then mirrored');
});

let now = 0;
mock.method(performance, 'now', () => now);
beforeEach(() => (now += 1000));

const wheel = (deltaX: number, deltaY: number, more: Partial<WheelEvent> = {}) =>
	({ deltaX, deltaY, deltaMode: 0, ctrlKey: false, ...more }) as WheelEvent;
/** The way browsers report the same movement to old pages. */
const notches = (n: number) => ({ wheelDeltaY: -120 * n }) as Partial<WheelEvent>;

test('a mouse wheel turns by steps', () => {
	const read = makeWheelReader();
	assert.deepEqual(read(wheel(0, 100, notches(1))), { kind: 'step', delta: 100 });
	assert.deepEqual(read(wheel(0, 3, { deltaMode: 1 })), { kind: 'step', delta: 3 });
	assert.deepEqual(read(wheel(0, 100, { ...notches(1), ctrlKey: true })), {
		kind: 'step',
		delta: 100
	});
	assert.equal(read(wheel(0, 0)), null);
});

test('a trackpad pans, also when it goes as fast as a wheel', () => {
	const read = makeWheelReader();
	assert.deepEqual(read(wheel(2, 3)), { kind: 'pan', dx: -2, dy: -3 });
	now += 10;
	assert.deepEqual(read(wheel(0, 120, notches(3))), { kind: 'pan', dx: -0, dy: -120 });
	now += 1000;
	assert.deepEqual(read(wheel(0, 120, notches(3))), { kind: 'step', delta: 120 });
});

test('a pinch zooms', () => {
	const action = makeWheelReader()(wheel(0, -100 * Math.log(1.2), { ctrlKey: true }));
	assert.ok(action?.kind === 'zoom');
	assert.ok(Math.abs(action.factor - 1.2) < 1e-9);
});
