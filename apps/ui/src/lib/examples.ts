import alimentatore from './sample.fcd?raw';

export type Example = { label: string; file: string; fcd: string };

export const EXAMPLES: Example[] = [
	{ label: 'Alimentatore per CB', file: 'sample.fcd', fcd: alimentatore }
];
