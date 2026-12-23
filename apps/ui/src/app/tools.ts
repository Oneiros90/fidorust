import type { Dict } from '../i18n';

export const TOOL_LABELS = {
	select: 'select',
	pan: 'pan',
	ruler: 'ruler',
	pin: 'pin',
	connection: 'connection',
	line: 'line',
	rect: 'rect',
	ellipse: 'ellipse',
	poly: 'poly',
	bezier: 'bezier',
	text: 'text',
	'pcb-track': 'pcbTrack',
	'pcb-pad': 'pcbPad',
	'pcb-board': 'pcbBoard'
} as const satisfies Record<string, keyof Dict>;

export type ToolId = keyof typeof TOOL_LABELS;

export const TOOL_GROUPS: ToolId[][] = [
	['select', 'pan', 'ruler'],
	['pin', 'connection', 'line', 'rect', 'ellipse', 'poly', 'bezier', 'text'],
	['pcb-track', 'pcb-pad', 'pcb-board']
];

/** Tools whose primitives have default values, in the project settings. */
export const TOOLS_WITH_DEFAULTS = [
	'line',
	'rect',
	'ellipse',
	'poly',
	'bezier',
	'text',
	'pcb-track',
	'pcb-pad',
	'pcb-board'
] as const satisfies ToolId[];

export type ToolWithDefaults = (typeof TOOLS_WITH_DEFAULTS)[number];

export type SettingsSection = 'general' | ToolWithDefaults;

export function hasDefaults(tool: string): tool is ToolWithDefaults {
	return (TOOLS_WITH_DEFAULTS as readonly string[]).includes(tool);
}
