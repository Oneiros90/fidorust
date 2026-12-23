/** A logical unit (LU) of FidoCAD is 127 µm: 200 to the inch. */
export const MM_PER_LU = 0.127;
export const LU_PER_INCH = 200;
export const PT_PER_INCH = 72;
export const PT_PER_LU = PT_PER_INCH / LU_PER_INCH;
const CM_PER_INCH = 2.54;

export const luToCm = (lu: number) => (lu * MM_PER_LU) / 10;
export const ptToCm = (pt: number) => (pt / PT_PER_INCH) * CM_PER_INCH;

/** `lu` comes from a number field, which may be empty. */
export function formatLuAsMm(lu: number): string {
	return Number.isFinite(lu) ? `${(lu * MM_PER_LU).toFixed(2)} mm` : '— mm';
}

export function formatCm(width: number, height: number): string {
	return `${width.toFixed(2)} × ${height.toFixed(2)} cm`;
}
