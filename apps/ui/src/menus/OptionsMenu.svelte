<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { LOCALES, THEMES } from '../app/settings.svelte';
	import MenuItem from './MenuItem.svelte';
	import MenuSubmenu from './MenuSubmenu.svelte';

	const app = getAppSession();
	const { settings } = app;

	const LOCALE_LABELS = { it: 'localeItalian', en: 'localeEnglish' } as const;
</script>

<MenuItem
	label={app.t.projectSettings}
	onclick={() => app.dialogs.open({ kind: 'projectSettings', section: 'general' })}
/>
<MenuSubmenu label={app.t.language}>
	{#each LOCALES as locale (locale)}
		<MenuItem
			label={app.t[LOCALE_LABELS[locale]]}
			checked={settings.locale === locale}
			onclick={() => app.setLocale(locale)}
		/>
	{/each}
</MenuSubmenu>
<MenuSubmenu label={app.t.theme}>
	{#each THEMES as theme (theme)}
		<MenuItem
			label={app.t[theme]}
			checked={settings.theme === theme}
			onclick={() => app.setTheme(theme)}
		/>
	{/each}
</MenuSubmenu>
