import assert from 'node:assert/strict';
import { test } from 'node:test';
import { embedFonts } from '../src/export/fonts';
import {
	applyLayout,
	isFlippedH,
	isFlippedV,
	orientationMatrix,
	rotateClockwise,
	toggleFlipH
} from '../src/export/layout';
import { defaultExportOptions, exportBackground } from '../src/export/options';
import { svgBox, withContent, withRootAttributes } from '../src/export/svgDocument';
import {
	boundingBox,
	IDENTITY,
	multiply,
	transformBox,
	transformPoint,
	transformRadii,
	type Matrix
} from '../src/export/svgMatrix';
import { firstFontFamily, parseSvgPrims } from '../src/export/svgPrims';
import { CURVE, DISC, LINE, svg, TEXT, TRIANGLE } from './drawings';

const QUARTER_TURN: Matrix = [0, 1, -1, 0, 0, 0];

test('matrices apply from right to left', () => {
	const move: Matrix = [1, 0, 0, 1, 5, 0];
	assert.deepEqual(multiply(IDENTITY, move), move);
	assert.deepEqual(transformPoint(multiply(QUARTER_TURN, move), [1, 0]), [0, 6]);
	assert.deepEqual(transformPoint(multiply(move, QUARTER_TURN), [1, 0]), [5, 1]);
});

test('boxes and radii of what is turned', () => {
	assert.deepEqual(boundingBox([[3, 1], [-2, 5], [0, 0]]), { x: -2, y: 0, w: 5, h: 5 }); // prettier-ignore
	const turned = transformBox(QUARTER_TURN, { x: 1, y: 2, w: 10, h: 4 });
	assert.deepEqual(turned, { x: -6, y: 1, w: 4, h: 10 });
	assert.deepEqual(transformRadii(QUARTER_TURN, 3, 7), [7, 3]);
});

test('the box of a drawing', () => {
	assert.deepEqual(svgBox(svg('', '-1.5 2 30 40')), { x: -1.5, y: 2, w: 30, h: 40 });
	for (const bad of ['<svg></svg>', svg('', '0 0 0 10'), svg('', '0 0 x 10')]) {
		assert.throws(() => svgBox(bad), /Invalid SVG/);
	}
});

test('attributes of the root are replaced, not repeated', () => {
	const sized = withRootAttributes(svg(LINE), { width: 5, class: 'a' });
	const [root] = sized.match(/<svg[^>]*>/)!;
	assert.equal(root.match(/ width=/g)!.length, 1);
	assert.match(root, / width="5" class="a">$/);
	assert.match(root, / height="100"/);
	assert.ok(sized.includes(LINE), 'the width of the strokes stays');
});

test('content is only changed inside the root', () => {
	assert.equal(
		withContent('<svg a="1">b</svg>', (b) => `(${b})`),
		'<svg a="1">(b)</svg>'
	);
	assert.equal(
		withContent('nothing', () => 'x'),
		'nothing'
	);
});

test('shapes are read back', () => {
	const [line, curve, triangle, disc] = parseSvgPrims(svg(LINE + CURVE + TRIANGLE + DISC));
	assert.deepEqual(line, {
		kind: 'line',
		points: [
			[10, 20],
			[110, 70]
		],
		stroke: [0, 0, 0, 255],
		strokeWidth: 0.5
	});
	assert.equal(curve.kind, 'bezier');
	assert.equal(curve.kind === 'bezier' && curve.points.length, 4);
	assert.ok(triangle.kind === 'polygon' && triangle.fill === null && triangle.points.length === 3);
	assert.ok(disc.kind === 'ellipse');
	assert.deepEqual(disc.radii, [20, 10]);
	assert.deepEqual(disc.fill, [0, 192, 0, 128]);
	assert.equal(disc.stroke, null);
});

test('pad holes are white, and what is not of the drawing is left out', () => {
	const prims = parseSvgPrims(
		svg(
			'<defs><rect x="0" y="0" width="1" height="1" fill="rgb(9,9,9)"/></defs>' +
				'<rect class="export-bg" x="0" y="0" width="9" height="9" fill="rgb(1,1,1)"/>' +
				'<circle class="pad-hole" cx="1" cy="2" r="3" fill="url(#x)"/>'
		)
	);
	assert.equal(prims.length, 1);
	assert.ok(prims[0].kind === 'ellipse');
	assert.deepEqual(prims[0].fill, [255, 255, 255, 255]);
	assert.deepEqual(prims[0].radii, [3, 3]);
});

test('texts are read back', () => {
	const [text] = parseSvgPrims(svg(TEXT));
	assert.deepEqual(text, {
		kind: 'text',
		at: [30, 40],
		content: 'R&D',
		fontSize: 8,
		fontFamily: 'Courier Prime',
		fill: [0, 0, 0, 255],
		bold: true,
		italic: false,
		mirrored: true,
		angle: -90,
		textLength: 12
	});
	assert.equal(firstFontFamily(''), 'Courier Prime');
	assert.equal(firstFontFamily('Arial, sans-serif'), 'Arial');
});

test('the drawing is laid out turned, on its background', () => {
	const opts = { ...defaultExportOptions('png', []), bgEnabled: true, rotate: 90 as const };
	const laid = applyLayout(svg(LINE), opts);
	// The center of the drawing does not move.
	assert.deepEqual(svgBox(laid), { x: 60, y: -30, w: 100, h: 200 });
	assert.match(laid, /<rect class="export-bg" x="60.00" y="-30.00" width="100.00" height="200.00"/);
	const [line] = parseSvgPrims(laid);
	assert.ok(line.kind === 'line');
	assert.deepEqual(line.points, [
		[160, -30],
		[110, 70]
	]);
});

test('a drawing that is not turned nor on a background stays the same', () => {
	const opts = { ...defaultExportOptions('svg', []), bgEnabled: false };
	const laid = applyLayout(svg(LINE), opts);
	assert.ok(laid.endsWith(`>${LINE}</svg>`));
	assert.equal(exportBackground({ ...opts, bgEnabled: true, bgColor: [1, 2, 3, 0] }), null);
});

test('flips are those that are seen, whatever the rotation', () => {
	const opts = defaultExportOptions('svg', []);
	toggleFlipH(opts);
	assert.deepEqual([opts.flipH, opts.flipV], [true, false]);
	rotateClockwise(opts);
	assert.deepEqual([isFlippedH(opts), isFlippedV(opts)], [false, true]);
	toggleFlipH(opts);
	assert.deepEqual([opts.flipH, opts.flipV], [true, true]);
	for (let i = 0; i < 3; i++) rotateClockwise(opts);
	assert.equal(opts.rotate, 0);
});

test('four quarter turns go back to the start', () => {
	const box = { x: 3, y: 4, w: 10, h: 6 };
	const none = { flipH: false, flipV: false };
	const quarter = orientationMatrix(box, { ...none, rotate: 90 });
	const square = { x: 0, y: 0, w: 8, h: 8 };
	const turn = orientationMatrix(square, { ...none, rotate: 90 });
	const full = [turn, turn, turn].reduce(multiply, turn);
	assert.deepEqual(
		full.map((v) => v + 0),
		IDENTITY
	);
	assert.deepEqual(transformPoint(quarter, [8, 7]), [8, 7], 'the center is still');
});

test('fonts are embedded once, those that are known', () => {
	const drawing = svg(TEXT + TEXT + TEXT.replace('Courier Prime', 'Other'));
	const asked: string[] = [];
	const embedded = embedFonts(drawing, (name) => {
		asked.push(name);
		return Uint8Array.from(name === 'Other' ? [] : [1, 2, 3]);
	});
	assert.deepEqual(asked, ['Courier Prime', 'Other']);
	assert.equal(embedded.match(/@font-face/g)!.length, 1);
	assert.match(embedded, /font-family:"Courier Prime";src:url\(data:font\/ttf;base64,AQID\)/);
	assert.equal(
		embedFonts(drawing, () => new Uint8Array()),
		drawing
	);
});
