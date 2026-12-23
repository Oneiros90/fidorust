import type { LibraryComponent, LibraryEntry, LibraryRef } from '../app/engineTypes';

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

export type FlatComponent = {
	stem: string;
	writable: boolean;
	key: string;
	name: string;
	origin: string;
};

export function sortComponents<T extends Pick<LibraryComponent, 'key' | 'name'>>(
	items: readonly T[]
): T[] {
	return [...items].sort(
		(a, b) => collator.compare(a.name, b.name) || collator.compare(a.key, b.key)
	);
}

export function libraryCatKey(stem: string, category: string) {
	return `${stem}\0${category}`;
}

export function categoryForComponent(
	libs: readonly LibraryEntry[],
	stem: string,
	key: string
): string | null {
	const lib = libs.find((l) => l.stem === stem);
	if (!lib) return null;
	for (const cat of lib.categories) {
		if (cat.components.some((c) => c.key === key)) return cat.name;
	}
	return null;
}

export function libraryItemSelector(stem: string, key: string) {
	return `[data-lib-stem="${CSS.escape(stem)}"][data-lib-key="${CSS.escape(key)}"]`;
}

/** Library items on screen or a scroll away, top to bottom: those in closed folders are left out. */
export function visibleLibraryItems(): LibraryRef[] {
	const items = document.querySelectorAll<HTMLElement>('#library-tree [data-lib-key]');
	return Array.from(items)
		.filter((el) => !el.closest('details:not([open])'))
		.map((el) => ({ stem: el.dataset.libStem ?? '', key: el.dataset.libKey ?? '' }));
}

export function flattenLibrary(lib: LibraryEntry): LibraryComponent[] {
	return sortComponents(lib.categories.flatMap((c) => c.components));
}

export function searchComponents(
	libs: LibraryEntry[],
	rawQuery: string,
	titleFor: (lib: LibraryEntry) => string
): FlatComponent[] {
	const query = rawQuery.trim().toLowerCase();
	if (!query) return [];
	const hits: FlatComponent[] = [];
	for (const lib of libs) {
		const title = titleFor(lib);
		for (const cat of lib.categories) {
			const origin =
				!cat.name || cat.name === lib.title || cat.name === title
					? title
					: `${title} / ${cat.name}`;
			for (const item of cat.components) {
				const hay = [item.key, item.name, title, cat.name, origin];
				if (hay.some((s) => s.toLowerCase().includes(query))) {
					hits.push({
						stem: lib.stem,
						writable: lib.writable,
						key: item.key,
						name: item.name,
						origin
					});
				}
			}
		}
	}
	hits.sort((a, b) => collator.compare(a.name, b.name) || collator.compare(a.key, b.key));
	return hits;
}
