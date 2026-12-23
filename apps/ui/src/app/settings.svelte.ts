import { dict, type Locale } from '../i18n';

export const LOCALES = ['it', 'en'] as const satisfies Locale[];
export const THEMES = ['light', 'dark', 'white'] as const;

export type Theme = (typeof THEMES)[number];

/** How the interface looks. */
export class Settings {
	locale = $state<Locale>(navigator.language.startsWith('en') ? 'en' : 'it');
	theme = $state<Theme>('light');
	t = $derived(dict(this.locale));

	constructor(saved: { locale: Locale; theme: Theme } | null) {
		if (saved) {
			this.locale = saved.locale;
			this.theme = saved.theme;
		}
		$effect(() => {
			document.documentElement.lang = this.locale;
			document.documentElement.dataset.theme = this.theme;
		});
	}
}
