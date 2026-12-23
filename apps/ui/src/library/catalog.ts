import type { LibraryComponent, LibraryEntry, LibraryRef } from '../app/engineTypes';

export const PROJECT_LIBRARY = 'project';

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

export function sameComponent(a: LibraryRef, b: LibraryRef): boolean {
	return a.stem === b.stem && a.key === b.key;
}

/** Name that drawings use for a component: those of the standard library have no prefix. */
export function fullName({ stem, key }: LibraryRef): string {
	return stem === 'stdlib' ? key : `${stem}.${key}`;
}

export function sortComponents<T extends LibraryComponent>(components: T[]): T[] {
	return [...components].sort(
		(a, b) => collator.compare(a.name, b.name) || collator.compare(a.key, b.key)
	);
}

export type SearchHit = LibraryComponent & {
	stem: string;
	writable: boolean;
	/** Library and category it is in. */
	origin: string;
};

export function searchComponents(
	libraries: LibraryEntry[],
	text: string,
	titleOf: (library: LibraryEntry) => string
): SearchHit[] {
	const query = text.trim().toLowerCase();
	const hits: SearchHit[] = [];
	for (const library of libraries) {
		const { stem, writable } = library;
		const title = titleOf(library);
		for (const { name: category, components } of library.categories) {
			const redundant = ['', library.title, title].includes(category);
			const origin = redundant ? title : `${title} / ${category}`;
			for (const { key, name } of components) {
				const fields = [key, name, origin, category];
				if (fields.some((field) => field.toLowerCase().includes(query))) {
					hits.push({ stem, writable, key, name, origin });
				}
			}
		}
	}
	return sortComponents(hits);
}
