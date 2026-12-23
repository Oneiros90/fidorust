<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import { LATEST_RELEASE_URL, NEW_ISSUE_URL, openPage } from '../desktop/updates';
	import MenuItem from './MenuItem.svelte';
	import MenuSeparator from './MenuSeparator.svelte';

	const app = getAppSession();
</script>

<MenuItem label={app.t.about} onclick={() => app.dialogs.open({ kind: 'about' })} />
<MenuItem label={app.t.technologies} onclick={() => app.dialogs.open({ kind: 'technologies' })} />
<MenuSeparator />
<MenuItem label={app.t.proEnter} onclick={app.pro.openOverlay} />
<MenuSeparator />
<MenuItem label={app.t.reportIssue} onclick={() => openPage(NEW_ISSUE_URL)} />
<MenuItem label={app.t.downloadDesktop} onclick={() => openPage(LATEST_RELEASE_URL)} />
