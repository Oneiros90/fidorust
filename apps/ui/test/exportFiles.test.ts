import assert from 'node:assert/strict';
import { test } from 'node:test';
import { svgToEmf } from '../src/export/emf';
import { defaultExportOptions } from '../src/export/options';
import { paperSize } from '../src/export/paper';
import { pdfLayout, svgToPdf } from '../src/export/pdf';
import { pngSize } from '../src/export/raster';
import {
	drawingLabel,
	paperLabel,
	pdfPageLabel,
	pixelsLabel,
	scaledLabel
} from '../src/export/sizes';
import { CURVE, DISC, LINE, svg, TEXT, TRIANGLE } from './drawings';

const WHITE: [number, number, number, number] = [255, 255, 255, 255];
const pdf = defaultExportOptions('pdf', []);

test('a page as large as the drawing', () => {
	assert.deepEqual(pdfLayout(svg(''), pdf), {
		page: { w: 72, h: 36 },
		scale: 0.36,
		origin: [0, 0]
	});
	const doubled = pdfLayout(svg(''), { ...pdf, pdfScale: 2 });
	assert.deepEqual(doubled.page, { w: 144, h: 72 });
	const large = pdfLayout(svg('', '0 0 20000 10000'), pdf);
	assert.deepEqual(large.page, { w: 720, h: 360 });
});

test('a drawing fitted in a sheet of paper is centered', () => {
	const { page, scale, origin } = pdfLayout(svg(''), { ...pdf, pdfPage: 'a4' });
	assert.deepEqual(page, paperSize('a4', false));
	assert.ok(Math.abs(scale * 200 - (page.w - 36)) < 1e-9);
	assert.ok(Math.abs(2 * origin[1] + scale * 100 - page.h) < 1e-9);
	assert.deepEqual(paperSize('letter', true), { w: 792, h: 612 });
});

test('the offsets in a PDF file are right', async () => {
	const file = svgToPdf(svg(LINE + CURVE + TRIANGLE + DISC + TEXT), pdf, WHITE);
	assert.equal(file.type, 'application/pdf');
	const text = await file.text();
	assert.equal(text.length, file.size, 'only ASCII');
	const xref = Number(text.match(/startxref\n(\d+)/)![1]);
	assert.ok(text.slice(xref).startsWith('xref\n0 5\n'));
	const offsets = [...text.slice(xref).matchAll(/^(\d{10}) 00000 n/gm)].map((m) => Number(m[1]));
	offsets.forEach((offset, i) => assert.ok(text.slice(offset).startsWith(`${i + 1} 0 obj\n`)));
	const [, length, stream] = text.match(/\/Length (\d+) >>\nstream\n([\s\S]*?)\nendstream/)!;
	assert.equal(stream.length, Number(length));
});

test('drawing instructions of a PDF', async () => {
	const text = await svgToPdf(svg(LINE + DISC + TEXT), pdf, null).text();
	// The vertical axis goes up.
	assert.match(text, /0\.000 36\.000 m\n36\.000 18\.000 l\nS/);
	assert.match(text, /\/A128 gs/);
	assert.match(text, /\/A128 << \/Type \/ExtGState \/ca 0\.502/);
	assert.match(text, /\(R&D\) Tj/);
	assert.doesNotMatch(text, / re\n/, 'no background');
});

test('characters that are not in the PDF fonts', async () => {
	const text = await svgToPdf(svg(TEXT.replace('R&amp;D', '(\\é€😀')), pdf, null).text();
	assert.ok(text.includes('(\\(\\\\\\351??) Tj'));
});

type EmfRecord = { type: number; fields: Uint32Array };

function emfRecords(file: Uint8Array<ArrayBuffer>): EmfRecord[] {
	const values = new Uint32Array(file.buffer);
	const records: EmfRecord[] = [];
	for (let at = 0; at < values.length; at += values[at + 1] / 4) {
		records.push({ type: values[at], fields: values.slice(at + 2, at + values[at + 1] / 4) });
	}
	return records;
}

test('the header of an EMF file describes it', () => {
	const file = svgToEmf(svg(LINE + TRIANGLE + DISC + TEXT), 2, WHITE);
	const [header, ...records] = emfRecords(file);
	assert.equal(header.type, 1);
	const fields = [...header.fields];
	assert.deepEqual(fields.slice(0, 4), [0, 0, 399, 199]);
	assert.equal(String.fromCharCode(...new Uint8Array(file.buffer, 40, 4)), ' EMF');
	assert.equal(fields[10], file.length);
	assert.equal(fields[11], records.length + 1);
	assert.equal(records.at(-1)!.type, 14);
});

test('what an EMF file creates it also deletes', () => {
	const records = emfRecords(svgToEmf(svg(LINE + TRIANGLE + DISC + TEXT), 1, WHITE));
	const created = records.filter(({ type }) => [38, 39, 82].includes(type));
	const deleted = records.filter(({ type }) => type === 40);
	assert.ok(created.length >= 5);
	assert.deepEqual(
		created.map(({ fields }) => fields[0]),
		deleted.map(({ fields }) => fields[0])
	);
});

test('the shapes of an EMF file', () => {
	const filled = TRIANGLE.replace('fill="none"', 'fill="rgb(9,9,9)"');
	const records = emfRecords(svgToEmf(svg(LINE + CURVE + TRIANGLE + filled), 1, null));
	const shapes = records.slice(1).filter(({ type }) => type < 14);
	assert.deepEqual(
		// The box, then how many points there are.
		shapes.map(({ type, fields }) => [type, fields[4], fields.length - 5]),
		[
			[4, 2, 4],
			[2, 4, 8],
			[3, 3, 6],
			[3, 3, 6]
		]
	);
});

test('the text of an EMF file', () => {
	const upright = TEXT.replace(' scale(-1,1)', '');
	const records = emfRecords(svgToEmf(svg(upright), 1, null));
	assert.ok(!records.some(({ type }) => type === 36), 'nothing to mirror');
	const font = records.find(({ type }) => type === 82)!;
	assert.equal(font.fields[3], 900, 'tenths of a degree, counterclockwise');
	const { fields } = records.find(({ type }) => type === 84)!;
	// Graphics mode, position on the page, then how many characters.
	assert.deepEqual([fields[4], ...fields.slice(7, 10)], [1, 20, 20, 3]);
	const chars = new Uint16Array(fields.slice(-2).buffer);
	assert.equal(String.fromCharCode(...chars.slice(0, 3)), 'R&D');
});

test('a mirrored text of an EMF file', () => {
	const records = emfRecords(svgToEmf(svg(TEXT), 1, null));
	const at = records.findIndex(({ type }) => type === 36);
	const around = records.slice(at - 1, at + 3).map(({ type }) => type);
	assert.deepEqual(around, [33, 36, 84, 34], 'the transform is only for the text');
	const matrix = [...new Float32Array(records[at].fields.slice(0, 6).buffer)];
	// It is written downwards, with the feet of the characters on the right.
	assert.deepEqual(
		matrix.map(Math.round).map((n) => n + 0),
		[0, 1, 1, 0, 20, 20]
	);
	const text = records[at + 1].fields;
	assert.deepEqual([text[4], text[7], text[8]], [2, 0, 0], 'advanced mode, at the origin');
	const font = records.find(({ type }) => type === 82)!;
	assert.equal(font.fields[3], 0, 'the transform turns it');
});

test('pixels of a PNG', () => {
	assert.deepEqual(pngSize(svg(''), 200), { w: 200, h: 100 });
	assert.deepEqual(pngSize(svg(''), 1), { w: 36, h: 18 }, 'at least 36 to the inch');
	assert.deepEqual(pngSize(svg(''), NaN), { w: 300, h: 150 });
	assert.deepEqual(pngSize(svg('', '0 0 0.1 0.1'), 72), { w: 1, h: 1 });
});

test('sizes that are shown', () => {
	assert.equal(paperLabel('a4'), '21.00 × 29.70 cm');
	assert.equal(paperLabel('letter', true), '27.94 × 21.59 cm');
	assert.equal(paperLabel('drawing'), null);
	assert.equal(drawingLabel(svg('')), '2.54 × 1.27 cm');
	assert.equal(pdfPageLabel(svg(''), pdf), '2.54 × 1.27 cm');
	const png = { ...defaultExportOptions('png', []), ppi: 400, scale: 2 };
	assert.equal(pixelsLabel(svg(''), png), '400 × 200 px');
	assert.equal(scaledLabel(svg(''), png), null);
	assert.equal(pdfPageLabel(svg(''), png), null);
	const scaled = { ...defaultExportOptions('emf', []), scale: 2 };
	assert.equal(scaledLabel(svg(''), scaled), '5.08 × 2.54 cm');
	assert.equal(scaledLabel(svg(''), { ...scaled, scale: 1 }), null);
	assert.equal(pixelsLabel(svg(''), scaled), null);
});
