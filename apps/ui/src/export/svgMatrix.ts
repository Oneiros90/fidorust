export type Point = [x: number, y: number];

export type Box = { x: number; y: number; w: number; h: number };

/** `matrix(a b c d e f)` of SVG. */
export type Matrix = [number, number, number, number, number, number];

export const IDENTITY: Matrix = [1, 0, 0, 1, 0, 0];

/** `a` after `b`. */
export function multiply(a: Matrix, b: Matrix): Matrix {
	return [
		a[0] * b[0] + a[2] * b[1],
		a[1] * b[0] + a[3] * b[1],
		a[0] * b[2] + a[2] * b[3],
		a[1] * b[2] + a[3] * b[3],
		a[0] * b[4] + a[2] * b[5] + a[4],
		a[1] * b[4] + a[3] * b[5] + a[5]
	];
}

export function transformPoint(m: Matrix, [x, y]: Point): Point {
	const [dx, dy] = transformVector(m, x, y);
	return [dx + m[4], dy + m[5]];
}

export function transformVector(m: Matrix, x: number, y: number): Point {
	return [m[0] * x + m[2] * y, m[1] * x + m[3] * y];
}

/** Half sizes of the box around an ellipse with these radii along the axes. */
export function transformRadii(m: Matrix, rx: number, ry: number): Point {
	return [Math.hypot(m[0] * rx, m[2] * ry), Math.hypot(m[1] * rx, m[3] * ry)];
}

/** Smallest box around the transformed one. */
export function transformBox(m: Matrix, { x, y, w, h }: Box): Box {
	const corners: Point[] = [
		[x, y],
		[x + w, y],
		[x + w, y + h],
		[x, y + h]
	];
	return boundingBox(corners.map((corner) => transformPoint(m, corner)));
}

export function boundingBox(points: Point[]): Box {
	let [minX, minY] = points[0];
	let [maxX, maxY] = points[0];
	for (const [x, y] of points) {
		minX = Math.min(minX, x);
		minY = Math.min(minY, y);
		maxX = Math.max(maxX, x);
		maxY = Math.max(maxY, y);
	}
	return { x: minX, y: minY, w: maxX - minX, h: maxY - minY };
}
