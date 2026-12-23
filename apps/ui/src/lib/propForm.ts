/** Properties of what is selected, as `selection_props_form_json` gives them. */

import type { Dict } from '../i18n';
import { clampInt } from './num';

/** Label of each property. */
export const PROP_LABELS = {
	name: 'propName',
	useComponentLayers: 'propUseComponentLayers',
	filled: 'propFilled',
	layer: 'layer',
	thickness: 'propThickness',
	sizeX: 'propSizeX',
	sizeY: 'propSizeY',
	intDiam: 'propIntDiam',
	padStyle: 'propPadStyle',
	padReach: 'propPadReach',
	text: 'propText',
	fontFace: 'propFontFace',
	fontHeight: 'propFontHeight',
	fontWidth: 'propFontWidth',
	rotationAngle: 'propRotationAngle',
	bold: 'propBold',
	italic: 'propItalic',
	mirrored: 'propMirrored',
	underlined: 'propUnderlined'
} as const satisfies Record<string, keyof Dict>;

export type PropId = keyof typeof PROP_LABELS;

export type PropKind =
	| { kind: 'bool' | 'string' | 'layer' | 'padStyle' | 'padReach' }
	| { kind: 'int'; min: number; max: number }
	| { kind: 'choice'; options: string[] };

/** `null` when it is not the same in all the objects selected. */
export type PropValue = boolean | number | string | null;

export type PropFormField = {
	id: PropId;
	kind: PropKind;
	value: PropValue;
	readOnly?: boolean;
};

export type PropValues = Partial<Record<PropId, PropValue>>;

/** Properties to change. */
export type PropPatch = Partial<Record<PropId, boolean | number | string>>;

type JsonField = Omit<PropFormField, 'value'> & {
	value: { state: string; value?: boolean | number | string };
};

export function parsePropForm(json: string): PropFormField[] {
	const fields: JsonField[] = JSON.parse(json);
	return fields.map((field) => ({ ...field, value: field.value.value ?? null }));
}

/** Value of a property from the text of its field: an empty one leaves it as it is. */
export function parsePropValue({ kind }: PropKind, text: string): PropValue {
	if (text === '') return null;
	if (kind === 'bool') return text === 'true';
	return kind === 'int' || kind === 'layer' ? Number(text) : text;
}

export function toPatch(fields: PropFormField[], values: PropValues): PropPatch {
	const patch: PropPatch = {};
	for (const { id, kind } of fields) {
		const value = values[id] ?? null;
		// The name is that of the label, and is changed there.
		if (value === null || id === 'name') continue;
		if (id === 'layer' && values.useComponentLayers) continue;
		patch[id] = kind.kind === 'int' ? clampInt(Number(value), kind.min, kind.max) : value;
	}
	return patch;
}
