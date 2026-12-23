import { rgbaCss } from '../lib/color';
import { exportBackground, type ExportOptions, type Rotation } from './options';
import { svgBox, withContent, withRootAttributes } from './svgDocument';
import { IDENTITY, multiply, transformBox, type Box, type Matrix } from './svgMatrix';

type Orientation = Pick<ExportOptions, 'flipH' | 'flipV' | 'rotate'>;

/** Turned on its side, the drawing shows its left-right flip as a top-bottom one. */
const onItsSide = ({ rotate }: Orientation) => rotate === 90 || rotate === 270;

const flipOf = (o: Orientation, shown: 'flipH' | 'flipV') => {
	if (!onItsSide(o)) return shown;
	return shown === 'flipH' ? 'flipV' : 'flipH';
};

export const isFlippedH = (o: Orientation) => o[flipOf(o, 'flipH')];
export const isFlippedV = (o: Orientation) => o[flipOf(o, 'flipV')];

/** Flip the drawing left-right, as it is shown. */
export function toggleFlipH(o: Orientation) {
	const flip = flipOf(o, 'flipH');
	o[flip] = !o[flip];
}

/** Flip the drawing top-bottom, as it is shown. */
export function toggleFlipV(o: Orientation) {
	const flip = flipOf(o, 'flipV');
	o[flip] = !o[flip];
}

export function rotateClockwise(o: Orientation) {
	o.rotate = ((o.rotate + 90) % 360) as Rotation;
}

/** Flips and turns around the center of `box`. */
export function orientationMatrix(box: Box, { flipH, flipV, rotate }: Orientation): Matrix {
	const cx = box.x + box.w / 2;
	const cy = box.y + box.h / 2;
	let m = IDENTITY;
	if (flipH) m = multiply([-1, 0, 0, 1, 2 * cx, 0], m);
	if (flipV) m = multiply([1, 0, 0, -1, 0, 2 * cy], m);
	for (let turned = 0; turned < rotate; turned += 90) {
		m = multiply([0, 1, -1, 0, cx + cy, cy - cx], m);
	}
	return m;
}

const fixed = (n: number) => n.toFixed(2);

/** Flip, turn and lay on its background the drawing of the engine. */
export function applyLayout(svg: string, opts: ExportOptions): string {
	const source = svgBox(svg);
	const matrix = orientationMatrix(source, opts);
	const box = transformBox(matrix, source);
	const [x, y, width, height] = [box.x, box.y, box.w, box.h].map(fixed);

	const color = exportBackground(opts);
	const background = color
		? `<rect class="export-bg" x="${x}" y="${y}" width="${width}" height="${height}" fill="${rgbaCss(color)}"/>`
		: '';
	const turned = opts.flipH || opts.flipV || opts.rotate !== 0;
	const values = matrix.map((v) => Number(v.toFixed(6))).join(' ');

	const placed = withContent(svg, (drawing) =>
		turned
			? `${background}<g data-export-xform="1" transform="matrix(${values})">${drawing}</g>`
			: background + drawing
	);
	return withRootAttributes(placed, {
		width,
		height,
		viewBox: `${x} ${y} ${width} ${height}`
	});
}
