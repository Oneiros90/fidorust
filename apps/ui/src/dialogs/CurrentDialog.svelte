<script lang="ts">
	import { getAppSession } from '../app/appContext';
	import ExportDialog from '../export/ExportDialog.svelte';
	import AutorouteDialog from '../pro/AutorouteDialog.svelte';
	import LicenseDialog from '../pro/LicenseDialog.svelte';
	import AboutDialog from './AboutDialog.svelte';
	import ConfirmDialog from './ConfirmDialog.svelte';
	import DeleteLayerDialog from './DeleteLayerDialog.svelte';
	import MessageDialog from './MessageDialog.svelte';
	import OpenProjectDialog from './OpenProjectDialog.svelte';
	import ProjectSettingsDialog from './ProjectSettingsDialog.svelte';
	import PropertiesDialog from './PropertiesDialog.svelte';
	import ShareFcdDialog from './ShareFcdDialog.svelte';
	import ShareLinkDialog from './ShareLinkDialog.svelte';
	import SheetSettingsDialog from './SheetSettingsDialog.svelte';
	import TechnologiesDialog from './TechnologiesDialog.svelte';
	import UnresolvedComponentsDialog from './UnresolvedComponentsDialog.svelte';

	const app = getAppSession();
	const dialog = $derived(app.dialogs.current);
</script>

{#if dialog?.kind === 'confirm'}
	<ConfirmDialog {...dialog} />
{:else if dialog?.kind === 'message'}
	<MessageDialog title={dialog.title} body={dialog.body} />
{:else if dialog?.kind === 'openProject'}
	<OpenProjectDialog onOpen={dialog.onOpen} onInclude={dialog.onInclude} />
{:else if dialog?.kind === 'unresolvedComponents'}
	<UnresolvedComponentsDialog items={dialog.items} />
{:else if dialog?.kind === 'deleteLayer'}
	<DeleteLayerDialog index={dialog.index} />
{:else if dialog?.kind === 'properties'}
	<PropertiesDialog fields={dialog.fields} />
{:else if dialog?.kind === 'projectSettings'}
	<ProjectSettingsDialog section={dialog.section} />
{:else if dialog?.kind === 'sheetSettings'}
	<SheetSettingsDialog />
{:else if dialog?.kind === 'export' && app.engine}
	<ExportDialog engine={app.engine} format={dialog.format} />
{:else if dialog?.kind === 'shareLink'}
	<ShareLinkDialog url={dialog.url} />
{:else if dialog?.kind === 'shareFcd'}
	<ShareFcdDialog text={dialog.text} />
{:else if dialog?.kind === 'license'}
	<LicenseDialog onActivated={dialog.onActivated} />
{:else if dialog?.kind === 'autoroute' && app.engine}
	<AutorouteDialog engine={app.engine} />
{:else if dialog?.kind === 'about'}
	<AboutDialog />
{:else if dialog?.kind === 'technologies'}
	<TechnologiesDialog />
{/if}
